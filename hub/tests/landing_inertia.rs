mod common;

use hub::actions::applications::{
    IssueCredentialInput, RegisterApplicationInput, issue_credential, register_application,
};
use hub::models::integration::{self, NewIntegration};
use hub::models::integration_endpoint::{self, NewIntegrationEndpoint};
use laravel::Application;
use laravel::testing::prelude::*;
use serde_json::json;
use uuid::Uuid;

async fn seed_sample_hub_data(app: &Application) -> laravel::Result<String> {
    app.seed(hub::seeders::adapters).await;

    let corpu = register_application(RegisterApplicationInput {
        code: "corpu".to_owned(),
        name: "Karawang Corpu".to_owned(),
        owner_unit: "BKPSDM Bidang Pengembangan".to_owned(),
        description: Some("Sistem pembelajaran ASN terintegrasi".to_owned()),
    })
    .await
    .expect("registrasi corpu harus sukses");

    let mutasi = register_application(RegisterApplicationInput {
        code: "mutasi-rotasi".to_owned(),
        name: "Mutasi & Rotasi ASN".to_owned(),
        owner_unit: "BKPSDM Bidang Mutasi".to_owned(),
        description: Some("Pengelolaan mutasi jabatan ASN".to_owned()),
    })
    .await
    .expect("registrasi mutasi-rotasi harus sukses");

    let issued = issue_credential(IssueCredentialInput {
        application_id: corpu.id,
        name: "corpu-gateway".to_owned(),
        scopes: vec!["sim-asn:read".to_owned(), "si-asn:read".to_owned()],
        expires_at: None,
    })
    .await
    .expect("penerbitan kredensial aplikasi harus sukses");

    let sim_asn = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "sim_asn".to_owned(),
        code: "sim-asn".to_owned(),
        name: "SIM-ASN Kabupaten Karawang".to_owned(),
        category: "kepegawaian".to_owned(),
        base_url: Some("https://secret-upstream-simasn.internal.local".to_owned()),
        auth_type: "oauth2_cc".to_owned(),
        status: "active".to_owned(),
        timeout_ms: 15000,
        retry_policy: json!({"max": 3, "backoff_ms": [1000, 5000, 30000]}),
        config: json!({"token_path": "/oauth/token", "internal_secret_tag": "rahasia-konfig"}),
    })
    .await?;

    let si_asn = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "si_asn".to_owned(),
        code: "si-asn".to_owned(),
        name: "SI-ASN BKN Pusat".to_owned(),
        category: "kepegawaian-nasional".to_owned(),
        base_url: Some("https://secret-upstream-siasn.internal.local".to_owned()),
        auth_type: "oauth2_cc".to_owned(),
        status: "active".to_owned(),
        timeout_ms: 15000,
        retry_policy: json!({"max": 3, "backoff_ms": [1000, 5000, 30000]}),
        config: json!({"token_path": "/oauth/token"}),
    })
    .await?;

    let tte = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: Some(mutasi.id),
        adapter_key: "tte".to_owned(),
        code: "tte-mutasi".to_owned(),
        name: "Layanan TTE SK Mutasi".to_owned(),
        category: "tanda-tangan-elektronik".to_owned(),
        base_url: Some("https://secret-upstream-tte.internal.local".to_owned()),
        auth_type: "bearer".to_owned(),
        status: "testing".to_owned(),
        timeout_ms: 15000,
        retry_policy: json!({"max": 2, "backoff_ms": [1000, 3000]}),
        config: json!({}),
    })
    .await?;

    for (integration_id, code, path, direction) in [
        (sim_asn.id, "pegawai-list", "/api/pegawai", "inbound"),
        (si_asn.id, "pns-data-utama", "/api/pns/data-utama", "inbound"),
        (tte.id, "sign-pdf", "/api/sign", "outbound"),
    ] {
        integration_endpoint::insert(&NewIntegrationEndpoint {
            id: Uuid::now_v7(),
            integration_id,
            code: code.to_owned(),
            method: if direction == "inbound" { "GET" } else { "POST" }.to_owned(),
            path: path.to_owned(),
            direction: direction.to_owned(),
            resource: Some("pegawai".to_owned()),
            pagination: None,
            request_schema: None,
            response_schema: None,
        })
        .await?;
    }

    Ok(format!("{}::{}", issued.credential.client_id, issued.client_secret))
}

#[laravel::test(app = common::app)]
async fn landing_renders_zero_counts_and_seeded_adapters_on_fresh_db(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;

    let page = app.get("/").await.assert_ok().assert_inertia();
    page.component("Landing")
        .equals("overview.applications.total", 0)
        .equals("overview.integrations.total", 0)
        .equals("overview.adapters.total", 4)
        .equals("overview.database_ok", true)
        .has_count("service_matrix", 4)
        .has_count("integrations", 0)
        .has_count("applications", 0)
        .equals("service_matrix.0.adapter_key", "sim_asn")
        .equals("service_matrix.1.adapter_key", "si_asn")
        .equals("service_matrix.2.adapter_key", "tte")
        .equals("service_matrix.3.adapter_key", "generic_rest");

    Ok(())
}

#[laravel::test(app = common::app)]
async fn landing_displays_live_application_and_integration_counts_without_leaking_secrets(
    app: Application,
) -> laravel::Result<()> {
    let creds = seed_sample_hub_data(&app).await?;
    let (client_id, client_secret) = creds.split_once("::").unwrap();

    let response = app.get("/").await;
    response.assert_ok();
    response
        .assert_dont_see("secret-upstream-simasn.internal.local")
        .assert_dont_see("secret-upstream-siasn.internal.local")
        .assert_dont_see("secret-upstream-tte.internal.local")
        .assert_dont_see("rahasia-konfig")
        .assert_dont_see(client_id)
        .assert_dont_see(client_secret);

    let page = response.assert_inertia();
    page.component("Landing")
        .equals("overview.applications.total", 2)
        .equals("overview.applications.active", 2)
        .equals("overview.integrations.total", 3)
        .equals("overview.integrations.active", 2)
        .equals("overview.integrations.testing", 1)
        .equals("overview.integrations.platform_owned", 2)
        .equals("overview.integrations.app_owned", 1)
        .equals("overview.endpoints.total", 3)
        .equals("service_matrix.0.adapter_key", "sim_asn")
        .equals("service_matrix.0.integration_count", 1)
        .equals("service_matrix.0.active_count", 1)
        .equals("service_matrix.1.adapter_key", "si_asn")
        .equals("service_matrix.1.integration_count", 1)
        .equals("service_matrix.1.active_count", 1)
        .equals("service_matrix.2.adapter_key", "tte")
        .equals("service_matrix.2.integration_count", 1)
        .equals("service_matrix.2.testing_count", 1)
        .equals("service_matrix.3.adapter_key", "generic_rest")
        .equals("service_matrix.3.integration_count", 0)
        .has_count("integrations", 3)
        .has_count("applications", 2);

    Ok(())
}

#[laravel::test(app = common::app)]
async fn landing_supports_partial_reload_and_filtering(app: Application) -> laravel::Result<()> {
    let _ = seed_sample_hub_data(&app).await?;

    let page = app
        .get("/?q=sim&status=active&adapter=sim_asn")
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Landing")
        .has_count("integrations", 1)
        .equals("integrations.0.code", "sim-asn")
        .equals("filters.q", "sim")
        .equals("filters.status", "active")
        .equals("filters.adapter", "sim_asn");

    page.reload_only(&["integrations", "applications", "filters"])
        .await
        .has_count("integrations", 1)
        .equals("integrations.0.adapter_key", "sim_asn");

    Ok(())
}

#[laravel::test(app = common::app)]
async fn status_check_returns_inline_validation_errors_and_lookup_result(
    app: Application,
) -> laravel::Result<()> {
    let _ = seed_sample_hub_data(&app).await?;

    let initial = app.get("/").await.assert_ok().assert_inertia();
    let version = initial.page().version.clone();

    // 1. Input kosong -> redirect (302/303) dengan validation error pada field `code`
    let empty_res = app
        .post("/cek-status")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .header("Referer", "/")
        .json(json!({ "kind": "integration", "code": "" }))
        .await;
    assert!(
        matches!(empty_res.status().as_u16(), 302 | 303),
        "expected redirect on validation error, got {}",
        empty_res.status()
    );

    let after_empty = app
        .get("/")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .with_cookies_from(&empty_res)
        .await
        .assert_ok()
        .assert_inertia();
    after_empty.equals("errors.code", "Kode registri wajib diisi.");

    // 2. Kode tidak ada di registri -> inline error pada field `code`
    let missing_res = app
        .post("/cek-status")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .header("Referer", "/")
        .json(json!({ "kind": "application", "code": "tidak-ada-app" }))
        .await;
    assert!(
        matches!(missing_res.status().as_u16(), 302 | 303),
        "expected redirect on unknown code, got {}",
        missing_res.status()
    );

    let after_missing = app
        .get("/")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .with_cookies_from(&missing_res)
        .await
        .assert_ok()
        .assert_inertia();
    after_missing.satisfies("errors.code", |msg: String| {
        msg.contains("tidak-ada-app") && msg.contains("tidak ditemukan")
    });

    // 3. Kode valid -> flash lookup_result pada kunjungan berikutnya
    let valid_res = app
        .post("/cek-status")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .header("Referer", "/")
        .json(json!({ "kind": "integration", "code": "sim-asn" }))
        .await;
    assert!(
        matches!(valid_res.status().as_u16(), 302 | 303),
        "expected redirect on valid lookup, got {}",
        valid_res.status()
    );

    let after_valid = app
        .get("/")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .with_cookies_from(&valid_res)
        .await
        .assert_ok()
        .assert_inertia();
    after_valid
        .has_flash("lookup_result")
        .flash("lookup_result.code", "sim-asn")
        .flash("lookup_result.kind", "integration");

    Ok(())
}

#[laravel::test(app = common::app)]
async fn companion_portal_routes_theme_cookie_and_404_work(
    app: Application,
) -> laravel::Result<()> {
    let _ = seed_sample_hub_data(&app).await?;

    app.get("/integrasi")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Integrations/Index")
        .has_count("integrations", 3);

    app.get("/aplikasi")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Applications/Index")
        .has_count("applications", 2);

    app.get("/masuk")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login")
        .equals("sso_ready", false);

    let theme_res = app.post("/theme/dark").await;
    theme_res.assert_status(204);
    assert_eq!(theme_res.cookie("theme").as_deref(), Some("dark"));

    app.get("/halaman-tidak-ada")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error");

    Ok(())
}
