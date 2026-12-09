mod common;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hub::integrations::{
    AdapterContext, AdapterError, AdapterRegistry, CanonicalRecord, ConnectionStage, Cursor,
    GenericRestAdapter, IntegrationAdapter, SecretBag,
};
use hub::models::integration::Integration;
use hub::models::integration_endpoint::IntegrationEndpoint;
use laravel::Application;
use laravel::http::client::{self, Client, Request};
use serde_json::{Value, json};
use uuid::Uuid;

fn make_integration(auth_type: &str, config: Value) -> Integration {
    let now = laravel::time::Timestamp::from(laravel::now());
    Integration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "generic_rest".to_owned(),
        code: format!("test-{auth_type}"),
        name: "Test Integration".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://api.example.go.id".to_owned()),
        auth_type: auth_type.to_owned(),
        status: "active".to_owned(),
        timeout_ms: 5000,
        retry_policy: json!({ "max": 3 }),
        config,
        created_at: now,
        updated_at: now,
    }
}

fn make_endpoint(
    integration_id: Uuid,
    method: &str,
    path: &str,
    pagination: Option<Value>,
) -> IntegrationEndpoint {
    IntegrationEndpoint {
        id: Uuid::now_v7(),
        integration_id,
        code: "items.list".to_owned(),
        method: method.to_owned(),
        path: path.to_owned(),
        direction: "inbound".to_owned(),
        resource: Some("items".to_owned()),
        pagination,
        request_schema: None,
        response_schema: None,
    }
}

#[laravel::test(app = common::app)]
async fn auth_none_api_key_bearer_and_basic(_app: Application) {
    let adapter = GenericRestAdapter::new();

    let fake = client::fake()
        .prevent_stray_requests()
        .with("https://api.example.go.id/none*", |req: &Request| {
            if req.header("authorization").is_none() && req.header("x-api-key").is_none() {
                client::response().json(json!({ "data": [{ "id": "n-1" }] }))
            } else {
                client::response().status(400)
            }
        })
        .with("https://api.example.go.id/apikey-hdr*", |req: &Request| {
            if req.has_header("x-custom-key", "secret-hdr-key") {
                client::response().json(json!({ "data": [{ "id": "kh-1" }] }))
            } else {
                client::response().status(401)
            }
        })
        .with("https://api.example.go.id/apikey-qry*", |req: &Request| {
            if req.url().contains("key=secret-qry-key") {
                client::response().json(json!({ "data": [{ "id": "kq-1" }] }))
            } else {
                client::response().status(401)
            }
        })
        .with("https://api.example.go.id/bearer*", |req: &Request| {
            if req.has_header("authorization", "Bearer secret-bearer-tok") {
                client::response().json(json!({ "data": [{ "id": "b-1" }] }))
            } else {
                client::response().status(401)
            }
        })
        .with("https://api.example.go.id/basic*", |req: &Request| {
            let expected = format!("Basic {}", STANDARD.encode("admin:pw-rahasia"));
            if req.has_header("authorization", &expected) {
                client::response().json(json!({ "data": [{ "id": "ba-1" }] }))
            } else {
                client::response().status(401)
            }
        });

    // 1. none
    let i_none = make_integration("none", json!({}));
    let out = adapter
        .fetch(AdapterContext {
            endpoint: make_endpoint(i_none.id, "GET", "/none", None),
            integration: i_none,
            secrets: SecretBag::new(),
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out.records[0].external_id.as_deref(), Some("n-1"));

    // 2a. api_key (header)
    let i_kh = make_integration(
        "api_key",
        json!({ "api_key_in": "header", "api_key_name": "X-Custom-Key" }),
    );
    let mut s_kh = SecretBag::new();
    s_kh.insert("api_key", "secret-hdr-key");
    let out = adapter
        .fetch(AdapterContext {
            endpoint: make_endpoint(i_kh.id, "GET", "/apikey-hdr", None),
            integration: i_kh,
            secrets: s_kh,
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out.records[0].external_id.as_deref(), Some("kh-1"));

    // 2b. api_key (query)
    let i_kq = make_integration(
        "api_key",
        json!({ "api_key_in": "query", "api_key_name": "key" }),
    );
    let mut s_kq = SecretBag::new();
    s_kq.insert("api_key", "secret-qry-key");
    let out = adapter
        .fetch(AdapterContext {
            endpoint: make_endpoint(i_kq.id, "GET", "/apikey-qry", None),
            integration: i_kq,
            secrets: s_kq,
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out.records[0].external_id.as_deref(), Some("kq-1"));

    // 3. bearer
    let i_bearer = make_integration("bearer", json!({}));
    let mut s_bearer = SecretBag::new();
    s_bearer.insert("token", "secret-bearer-tok");
    let out = adapter
        .fetch(AdapterContext {
            endpoint: make_endpoint(i_bearer.id, "GET", "/bearer", None),
            integration: i_bearer,
            secrets: s_bearer,
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out.records[0].external_id.as_deref(), Some("b-1"));

    // 4. basic
    let i_basic = make_integration("basic", json!({ "username": "admin" }));
    let mut s_basic = SecretBag::new();
    s_basic.insert("password", "pw-rahasia");
    let out = adapter
        .fetch(AdapterContext {
            endpoint: make_endpoint(i_basic.id, "GET", "/basic", None),
            integration: i_basic,
            secrets: s_basic,
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out.records[0].external_id.as_deref(), Some("ba-1"));

    fake.assert_sent_count(5);
}

#[laravel::test(app = common::app)]
async fn auth_oauth2_cc_fetches_and_caches_token(_app: Application) {
    let adapter = GenericRestAdapter::new();

    let fake = client::fake()
        .prevent_stray_requests()
        .with("https://api.example.go.id/oauth/token", |req: &Request| {
            let body = req.data();
            if body["grant_type"] == "client_credentials"
                && body["client_id"] == "hub-app"
                && body["client_secret"] == "sec-oauth"
            {
                client::response().json(json!({
                    "access_token": "tok-cached-1",
                    "token_type": "Bearer",
                    "expires_in": 3600,
                }))
            } else {
                client::response().status(401)
            }
        })
        .with("https://api.example.go.id/short/token", |_req: &Request| {
            // expires_in <= 60s -> tidak boleh di-cache (margin 60s)
            client::response().json(json!({
                "access_token": "tok-short",
                "token_type": "Bearer",
                "expires_in": 30,
            }))
        })
        .with("https://api.example.go.id/api/items*", |req: &Request| {
            if req.has_header("authorization", "Bearer tok-cached-1")
                || req.has_header("authorization", "Bearer tok-short")
            {
                client::response().json(json!({ "data": [{ "id": "oauth-1" }] }))
            } else {
                client::response().status(401)
            }
        });

    let integration = make_integration(
        "oauth2_cc",
        json!({
            "client_id": "hub-app",
            "token_url": "https://api.example.go.id/oauth/token",
            "scope": "*"
        }),
    );
    let endpoint = make_endpoint(integration.id, "GET", "/api/items", None);
    let mut secrets = SecretBag::new();
    secrets.insert("client_secret", "sec-oauth");

    // Dua kali fetch dengan integrasi sama -> /oauth/token hanya dipanggil sekali.
    for _ in 0..2 {
        let out = adapter
            .fetch(AdapterContext {
                integration: integration.clone(),
                secrets: secrets.clone(),
                endpoint: endpoint.clone(),
                params: json!({}),
                pagination: None,
                http: Client::new(),
            })
            .await
            .unwrap();
        assert_eq!(out.records[0].external_id.as_deref(), Some("oauth-1"));
    }

    let token_calls = fake
        .sent()
        .into_iter()
        .filter(|r| r.url() == "https://api.example.go.id/oauth/token")
        .count();
    assert_eq!(token_calls, 1);

    // Token berumur <= 60s tidak di-cache, sehingga panggilan ke-2 menukar token baru.
    let short_int = make_integration(
        "oauth2_cc",
        json!({
            "client_id": "hub-app",
            "token_url": "https://api.example.go.id/short/token",
        }),
    );
    let short_ep = make_endpoint(short_int.id, "GET", "/api/items", None);
    for _ in 0..2 {
        adapter
            .fetch(AdapterContext {
                integration: short_int.clone(),
                secrets: secrets.clone(),
                endpoint: short_ep.clone(),
                params: json!({}),
                pagination: None,
                http: Client::new(),
            })
            .await
            .unwrap();
    }
    let short_calls = fake
        .sent()
        .into_iter()
        .filter(|r| r.url() == "https://api.example.go.id/short/token")
        .count();
    assert_eq!(short_calls, 2);
}

#[laravel::test(app = common::app)]
async fn pagination_page_offset_and_cursor(_app: Application) {
    let adapter = GenericRestAdapter::new();

    let _fake = client::fake()
        .prevent_stray_requests()
        .with("https://api.example.go.id/p-page*", |req: &Request| {
            if req.url().contains("page=1") && req.url().contains("per_page=2") {
                client::response().json(json!({
                    "data": [{ "id": "1" }, { "id": "2" }],
                    "last_page": 2,
                    "total": 3,
                }))
            } else if req.url().contains("page=2") && req.url().contains("per_page=2") {
                client::response().json(json!({
                    "data": [{ "id": "3" }],
                    "last_page": 2,
                    "total": 3,
                }))
            } else {
                client::response().status(400)
            }
        })
        .with("https://api.example.go.id/p-offset*", |req: &Request| {
            if req.url().contains("offset=0") && req.url().contains("limit=2") {
                client::response().json(json!({
                    "data": [{ "id": "a" }, { "id": "b" }],
                    "total": 3,
                }))
            } else if req.url().contains("offset=2") && req.url().contains("limit=2") {
                client::response().json(json!({
                    "data": [{ "id": "c" }],
                    "total": 3,
                }))
            } else {
                client::response().status(400)
            }
        })
        .with("https://api.example.go.id/p-cursor*", |req: &Request| {
            if !req.url().contains("cursor=") && req.url().contains("limit=2") {
                client::response().json(json!({
                    "data": [{ "id": "x1" }, { "id": "x2" }],
                    "meta": { "next_cursor": "c-2" },
                    "total": 3,
                }))
            } else if req.url().contains("cursor=c-2") && req.url().contains("limit=2") {
                client::response().json(json!({
                    "data": [{ "id": "x3" }],
                    "meta": { "next_cursor": null },
                    "total": 3,
                }))
            } else {
                client::response().status(400)
            }
        });

    let integration = make_integration("none", json!({}));

    // 1. style = page
    let page_ep = make_endpoint(
        integration.id,
        "GET",
        "/p-page",
        Some(json!({ "style": "page", "default_per_page": 2 })),
    );
    let p1 = adapter
        .fetch(AdapterContext {
            integration: integration.clone(),
            secrets: SecretBag::new(),
            endpoint: page_ep.clone(),
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(p1.records.len(), 2);
    assert!(!p1.exhausted);
    assert_eq!(p1.total_reported, Some(3));
    assert_eq!(
        p1.next_cursor,
        Some(Cursor::Page {
            page: 2,
            per_page: 2
        })
    );

    let p2 = adapter
        .fetch(AdapterContext {
            integration: integration.clone(),
            secrets: SecretBag::new(),
            endpoint: page_ep,
            params: json!({}),
            pagination: p1.next_cursor,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(p2.records.len(), 1);
    assert!(p2.exhausted);
    assert_eq!(p2.next_cursor, None);

    // 2. style = offset
    let offset_ep = make_endpoint(
        integration.id,
        "GET",
        "/p-offset",
        Some(json!({ "style": "offset", "default_limit": 2 })),
    );
    let o1 = adapter
        .fetch(AdapterContext {
            integration: integration.clone(),
            secrets: SecretBag::new(),
            endpoint: offset_ep.clone(),
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(o1.records.len(), 2);
    assert!(!o1.exhausted);
    assert_eq!(
        o1.next_cursor,
        Some(Cursor::Offset {
            offset: 2,
            limit: 2
        })
    );

    let o2 = adapter
        .fetch(AdapterContext {
            integration: integration.clone(),
            secrets: SecretBag::new(),
            endpoint: offset_ep,
            params: json!({}),
            pagination: o1.next_cursor,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(o2.records.len(), 1);
    assert!(o2.exhausted);
    assert_eq!(o2.next_cursor, None);

    // 3. style = cursor
    let cursor_ep = make_endpoint(
        integration.id,
        "GET",
        "/p-cursor",
        Some(json!({
            "style": "cursor",
            "default_limit": 2,
            "next_cursor_path": "meta.next_cursor"
        })),
    );
    let c1 = adapter
        .fetch(AdapterContext {
            integration: integration.clone(),
            secrets: SecretBag::new(),
            endpoint: cursor_ep.clone(),
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(c1.records.len(), 2);
    assert!(!c1.exhausted);
    assert_eq!(
        c1.next_cursor,
        Some(Cursor::Token {
            cursor: "c-2".to_owned(),
            limit: Some(2),
        })
    );

    let c2 = adapter
        .fetch(AdapterContext {
            integration,
            secrets: SecretBag::new(),
            endpoint: cursor_ep,
            params: json!({}),
            pagination: c1.next_cursor,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(c2.records.len(), 1);
    assert!(c2.exhausted);
    assert_eq!(c2.next_cursor, None);
}

#[laravel::test(app = common::app)]
async fn connection_test_push_and_error_retryability(app: Application) {
    let registry = app.resolve::<AdapterRegistry>().await;
    let adapter = registry
        .get("generic_rest")
        .expect("generic_rest harus terdaftar di registry bawaan");

    let _fake = client::fake()
        .prevent_stray_requests()
        .with("https://api.example.go.id/sample*", |req: &Request| {
            if req.url().contains("per_page=1") && req.has_header("authorization", "Bearer ok-tok")
            {
                client::response().json(json!({ "data": [{ "id": "1" }] }))
            } else {
                client::response().status(401)
            }
        })
        .with(
            "https://api.example.go.id/push",
            client::sequence().push(201).push(422),
        )
        .with("https://api.example.go.id/err-429", 429)
        .with("https://api.example.go.id/err-503", 503)
        .with("https://api.example.go.id/err-404", 404)
        .with("https://api.example.go.id/err-401", 401);

    // 1. test(): sukses vs gagal 401
    let mut secrets_ok = SecretBag::new();
    secrets_ok.insert("token", "ok-tok");
    let integration = make_integration("bearer", json!({}));
    let sample_ep = make_endpoint(
        integration.id,
        "GET",
        "/sample",
        Some(json!({ "style": "page" })),
    );

    let ok_res = adapter
        .test(&AdapterContext {
            integration: integration.clone(),
            secrets: secrets_ok.clone(),
            endpoint: sample_ep.clone(),
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await;
    assert!(ok_res.ok);
    assert_eq!(ok_res.stages.len(), 2);
    assert_eq!(ok_res.stages[0].stage, ConnectionStage::Auth);
    assert_eq!(ok_res.stages[1].stage, ConnectionStage::Sample);

    let mut secrets_bad = SecretBag::new();
    secrets_bad.insert("token", "wrong-tok");
    let fail_res = adapter
        .test(&AdapterContext {
            integration: integration.clone(),
            secrets: secrets_bad,
            endpoint: sample_ep,
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await;
    assert!(!fail_res.ok);

    // 2. push(): 1 sukses + 1 gagal validasi (422)
    let push_res = adapter
        .push(
            AdapterContext {
                integration: integration.clone(),
                secrets: secrets_ok.clone(),
                endpoint: make_endpoint(integration.id, "POST", "/push", None),
                params: json!({}),
                pagination: None,
                http: Client::new(),
            },
            vec![
                CanonicalRecord {
                    resource: "items".to_owned(),
                    external_id: "r-1".to_owned(),
                    payload: json!({ "name": "Satu" }),
                },
                CanonicalRecord {
                    resource: "items".to_owned(),
                    external_id: "r-2".to_owned(),
                    payload: json!({ "name": "" }),
                },
            ],
        )
        .await
        .unwrap();
    assert_eq!(push_res.accepted, 1);
    assert_eq!(push_res.failed, 1);
    assert!(push_res.errors[0].contains("r-2"));

    // 3. Klasifikasi retryable (Bagian I.2)
    for (path, expected_retryable, is_auth) in [
        ("/err-429", true, false),
        ("/err-503", true, false),
        ("/err-404", false, false),
        ("/err-401", false, true),
    ] {
        let err = adapter
            .fetch(AdapterContext {
                integration: integration.clone(),
                secrets: secrets_ok.clone(),
                endpoint: make_endpoint(integration.id, "GET", path, None),
                params: json!({}),
                pagination: None,
                http: Client::new(),
            })
            .await
            .unwrap_err();
        assert_eq!(err.is_retryable(), expected_retryable, "path={path}");
        assert_eq!(
            matches!(err, AdapterError::AuthFailed(_)),
            is_auth,
            "path={path}"
        );
    }
}
