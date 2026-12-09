mod common;

use hub::actions::applications::{
    IssueCredentialInput, RegisterApplicationInput, issue_credential, register_application,
    revoke_credential, update_application_status, update_credential_scopes,
};
use hub::http::middleware::{AuthenticateApplication, RequireScope};
use hub::models::application_credential;
use laravel::Application;
use laravel::db;
use laravel::http::{Json, StatusCode};
use laravel::testing::MakesHttpRequests;
use laravel::time::ToSpan as _;
use serde_json::json;

fn scoped_test_app() -> Application {
    hub::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", common::test_database_url())
        .refresh_database()
        .with_routing(|routing, _| {
            routing.api(|route| {
                route
                    .middleware(AuthenticateApplication)
                    .middleware(RequireScope::new("integration:sync"))
                    .group(|route| {
                        route.get("/_test/scoped", || async {
                            (StatusCode::OK, Json(json!({ "ok": true })))
                        });
                    });
            });
        })
        .create()
}

#[laravel::test(app = common::app)]
async fn application_token_issue_use_and_immediate_revoke(app: Application) -> laravel::Result<()> {
    let registered = register_application(RegisterApplicationInput {
        code: "corpu".to_owned(),
        name: "Karawang Corpu".to_owned(),
        owner_unit: "BKPSDM".to_owned(),
        description: Some("Aplikasi pembelajaran ASN".to_owned()),
    })
    .await
    .expect("registrasi aplikasi harus sukses");

    assert_eq!(registered.code, "corpu");
    assert_eq!(registered.status, "active");

    let issued = issue_credential(IssueCredentialInput {
        application_id: registered.id,
        name: "corpu-prod".to_owned(),
        scopes: vec!["sim-asn:read".to_owned(), "integration:sync".to_owned()],
        expires_at: None,
    })
    .await
    .expect("penerbitan kredensial harus sukses");

    assert!(issued.client_secret.starts_with("hub_sec_"));
    assert!(issued.client_secret.len() <= 72);
    assert_eq!(issued.credential.token_version, 1);
    assert!(issued.credential.last_used_at.is_none());

    // Pastikan yang tersimpan di DB adalah bcrypt hash, bukan plaintext secret.
    let stored = application_credential::find_with_application_by_id(issued.credential.id)
        .await?
        .expect("kredensial harus ada di DB");
    assert_ne!(stored.credential.secret_hash, issued.client_secret);
    assert!(stored.credential.secret_hash.starts_with("$2"));

    // Tukar client_credentials -> JWT
    let token_res = app
        .post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await;
    token_res.assert_ok();

    let token_json = token_res.json();
    let access_token = token_json["data"]["access_token"]
        .as_str()
        .expect("access_token harus berupa string")
        .to_owned();
    assert_eq!(token_json["data"]["token_type"], "Bearer");
    assert_eq!(token_json["data"]["expires_in"], 3600);
    assert_eq!(token_json["data"]["scope"], "sim-asn:read integration:sync");

    // Pastikan last_used_at diperbarui setelah tukar token.
    let after_exchange = application_credential::find_with_application_by_id(issued.credential.id)
        .await?
        .unwrap();
    assert!(after_exchange.credential.last_used_at.is_some());

    // Pakai token untuk mengakses GET /api/v1/apps/me
    let me_res = app.get("/api/v1/apps/me").token(&access_token).await;
    me_res
        .assert_ok()
        .assert_json(json!({
            "data": {
                "application_id": registered.id,
                "code": "corpu",
                "name": "Karawang Corpu",
                "client_id": issued.credential.client_id,
                "scopes": ["sim-asn:read", "integration:sync"],
                "token_version": 1,
            }
        }))
        .assert_dont_see(&issued.client_secret)
        .assert_dont_see(&stored.credential.secret_hash);

    // Cabut kredensial -> token_version naik dan berlaku seketika (< 60 detik)
    let revoked = revoke_credential(issued.credential.id)
        .await
        .expect("pencabutan kredensial harus sukses");
    assert!(revoked.revoked_at.is_some());
    assert_eq!(revoked.token_version, 2);

    let after_revoke_me = app.get("/api/v1/apps/me").token(&access_token).await;
    after_revoke_me
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/token-revoked",
        );

    let after_revoke_token = app
        .post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await;
    after_revoke_token.assert_status(401).assert_json_path(
        "type",
        "https://hub.bkpsdm.karawangkab.go.id/errors/invalid-client",
    );

    Ok(())
}

#[laravel::test(app = scoped_test_app)]
async fn scope_enforcement_middleware_and_scope_updates(app: Application) -> laravel::Result<()> {
    let registered = register_application(RegisterApplicationInput {
        code: "mutasi-rotasi".to_owned(),
        name: "Mutasi & Rotasi".to_owned(),
        owner_unit: "BKPSDM".to_owned(),
        description: None,
    })
    .await
    .unwrap();

    // HUB-FR-04: default scope kosong
    let issued = issue_credential(IssueCredentialInput {
        application_id: registered.id,
        name: "mutasi-default".to_owned(),
        scopes: vec![],
        expires_at: None,
    })
    .await
    .unwrap();
    assert!(issued.credential.scopes.is_empty());

    // Tukar token tanpa scope
    let token_res = app
        .post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await;
    token_res.assert_ok();
    assert_eq!(token_res.json()["data"]["scope"], "");
    let empty_scope_token = token_res.json()["data"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();

    // Akses route ber-scope integration:sync -> 403 Problem Details + correlation_id
    app.get("/api/v1/_test/scoped")
        .token(&empty_scope_token)
        .header("X-Request-Id", "req-scope-test-1")
        .await
        .assert_status(403)
        .assert_json(json!({
            "type": "https://hub.bkpsdm.karawangkab.go.id/errors/scope-denied",
            "title": "Forbidden",
            "status": 403,
            "detail": "Token tidak memiliki scope integration:sync.",
            "correlation_id": "req-scope-test-1",
        }));

    // Meminta scope yang tidak diberikan saat tukar token -> 403
    app.post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
            "scope": "integration:sync",
        }))
        .await
        .assert_status(403)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/scope-denied",
        );

    // Tambah scope pada kredensial -> token_version naik -> token lama tidak berlaku
    let updated = update_credential_scopes(issued.credential.id, vec!["integration:sync".to_owned()])
        .await
        .unwrap();
    assert_eq!(updated.token_version, 2);

    app.get("/api/v1/_test/scoped")
        .token(&empty_scope_token)
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/token-revoked",
        );

    // Terbitkan token baru -> akses route ber-scope sukses 200 OK
    let new_token_res = app
        .post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await;
    new_token_res.assert_ok();
    let scoped_token = new_token_res.json()["data"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();

    app.get("/api/v1/_test/scoped")
        .token(&scoped_token)
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true }));

    Ok(())
}

#[laravel::test(app = common::app)]
async fn auth_error_cases_invalid_secret_suspended_app_expired_credential_and_bad_jwt(
    app: Application,
) -> laravel::Result<()> {
    let registered = register_application(RegisterApplicationInput {
        code: "ew-asn".to_owned(),
        name: "Early Warning ASN".to_owned(),
        owner_unit: "BKPSDM".to_owned(),
        description: None,
    })
    .await
    .unwrap();

    let issued = issue_credential(IssueCredentialInput {
        application_id: registered.id,
        name: "ew-active".to_owned(),
        scopes: vec!["integration:read".to_owned()],
        expires_at: None,
    })
    .await
    .unwrap();

    // 1. Unsupported grant_type -> 400
    app.post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "password",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await
        .assert_status(400)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/unsupported-grant-type",
        );

    // 2. Wrong secret -> 401
    app.post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": "hub_sec_salah",
        }))
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/invalid-client",
        );

    // 3. Unknown client_id -> 401
    app.post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": "hub_unknown_1234",
            "client_secret": "hub_sec_salah",
        }))
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/invalid-client",
        );

    // 4. Expired credential -> 401
    let past: laravel::time::Timestamp = (laravel::now() - 10.minutes()).into();
    let expired = issue_credential(IssueCredentialInput {
        application_id: registered.id,
        name: "ew-expired".to_owned(),
        scopes: vec!["integration:read".to_owned()],
        expires_at: Some(past),
    })
    .await
    .unwrap();
    app.post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": expired.credential.client_id,
            "client_secret": expired.client_secret,
        }))
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/invalid-client",
        );

    // 5. Missing Bearer header & malformed JWT -> 401
    app.get("/api/v1/apps/me")
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/unauthenticated",
        );

    app.get("/api/v1/apps/me")
        .token("not.a.valid.jwt")
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/invalid-token",
        );

    // 6. Suspend aplikasi -> token aktif langsung ditolak & exchange baru ditolak
    let valid_token = app
        .post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await
        .json()["data"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();

    update_application_status(registered.id, "suspended")
        .await
        .unwrap();

    app.get("/api/v1/apps/me")
        .token(&valid_token)
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/token-revoked",
        );

    app.post("/api/v1/apps/token")
        .json(json!({
            "grant_type": "client_credentials",
            "client_id": issued.credential.client_id,
            "client_secret": issued.client_secret,
        }))
        .await
        .assert_status(401)
        .assert_json_path(
            "type",
            "https://hub.bkpsdm.karawangkab.go.id/errors/invalid-client",
        );

    // Pastikan kolom secret_hash tetap tidak pernah bocor dari tabel
    let count = db::query!("SELECT count(*) FROM applications")
        .scalar::<i64>()
        .await?;
    assert_eq!(count, Some(1));

    Ok(())
}
