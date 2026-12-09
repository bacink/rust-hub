mod common;

use std::collections::HashMap;

use hub::actions::credentials::{open_active_credential, store_credential};
use hub::crypto::CredentialBox;
use hub::integrations::custom::sim_asn::{
    VALID_ASN_EMPLOYEE_TYPES, default_employee_field_mappings,
};
use hub::integrations::{
    AdapterContext, AdapterError, AdapterRegistry, CanonicalRecord, ConnectionStage, Cursor,
    IntegrationAdapter, SecretBag, SimAsnAdapter,
};
use hub::models::field_mapping;
use hub::models::integration::{self, Integration, NewIntegration};
use hub::models::integration_endpoint::{self, IntegrationEndpoint, NewIntegrationEndpoint};
use hub::models::resource_record::{
    self, UpsertOutcome, UpsertResourceInput, list_by_resource, upsert_if_changed,
};
use hub::sync::mapper::{apply_mappings, compute_checksum};
use laravel::Application;
use laravel::http::client::{self, Client, Request};
use laravel::testing::InteractsWithDatabase;
use serde_json::{Value, json};
use uuid::Uuid;

const FIXTURE_TOKEN_OK: &str = include_str!("fixtures/sim_asn/token_ok.json");
const FIXTURE_TOKEN_INVALID: &str = include_str!("fixtures/sim_asn/token_invalid.json");
const FIXTURE_PEGAWAI_PAGE_1: &str = include_str!("fixtures/sim_asn/pegawai_page_1.json");
const FIXTURE_PEGAWAI_PAGE_LAST: &str = include_str!("fixtures/sim_asn/pegawai_page_last.json");

async fn setup_sim_asn_db(code: &str) -> laravel::Result<(Integration, IntegrationEndpoint)> {
    let sim_int = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "sim_asn".to_owned(),
        code: code.to_owned(),
        name: "SIM-ASN BKPSDM Karawang".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://api.sim-asn.bkpsdm.karawangkab.go.id".to_owned()),
        auth_type: "oauth2_cc".to_owned(),
        status: "draft".to_owned(),
        timeout_ms: 15_000,
        retry_policy: json!({ "max": 3, "backoff_ms": [1000, 5000, 30000] }),
        config: json!({
            "client_id": "hub-simasn-client",
            "token_path": "/oauth/token",
            "scope": "*",
            "page_size": 100
        }),
    })
    .await?;

    let ep = integration_endpoint::insert(&NewIntegrationEndpoint {
        id: Uuid::now_v7(),
        integration_id: sim_int.id,
        code: "employees.list".to_owned(),
        method: "GET".to_owned(),
        path: "/api/pegawai".to_owned(),
        direction: "inbound".to_owned(),
        resource: Some("employees".to_owned()),
        pagination: Some(json!({
            "style": "page",
            "page_param": "page",
            "per_page_param": "per_page",
            "size": 100,
            "last_page_path": "last_page",
            "total_path": "total",
            "data_path": "data"
        })),
        request_schema: None,
        response_schema: None,
    })
    .await?;

    for mapping in default_employee_field_mappings(ep.id) {
        field_mapping::insert(&mapping).await?;
    }

    let crypto_box = CredentialBox::from_config().unwrap();
    store_credential(
        &crypto_box,
        sim_int.id,
        "client_secret",
        "sim-asn-fixture-secret",
        None,
    )
    .await
    .unwrap();

    Ok((sim_int, ep))
}

#[laravel::test(app = common::app)]
async fn sim_asn_token_list_mapping_and_idempotent_upsert(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;
    let (sim_int, ep) = setup_sim_asn_db("sim-asn").await?;

    let token_ok: Value = serde_json::from_str(FIXTURE_TOKEN_OK)?;
    let page_1: Value = serde_json::from_str(FIXTURE_PEGAWAI_PAGE_1)?;
    let page_last: Value = serde_json::from_str(FIXTURE_PEGAWAI_PAGE_LAST)?;

    let fake = client::fake()
        .prevent_stray_requests()
        .with(
            "https://api.sim-asn.bkpsdm.karawangkab.go.id/oauth/token",
            move |req: &Request| {
                let body = req.data();
                if body["grant_type"] == "client_credentials"
                    && body["client_id"] == "hub-simasn-client"
                    && body["client_secret"] == "sim-asn-fixture-secret"
                    && body["scope"] == "*"
                {
                    client::response().json(token_ok.clone())
                } else {
                    client::response().status(401)
                }
            },
        )
        .with(
            "https://api.sim-asn.bkpsdm.karawangkab.go.id/api/pegawai*",
            move |req: &Request| {
                if !req.has_header("authorization", "Bearer sim-asn-fixture-access-token") {
                    return client::response().status(401);
                }
                // Wajib per_page <= 100 meskipun pemanggil meminta 500 (O-03).
                if !req.url().contains("per_page=100") {
                    return client::response().status(400);
                }
                if req.url().contains("?page=1&") || req.url().ends_with("?page=1") {
                    client::response().json(page_1.clone())
                } else if req.url().contains("?page=2&") || req.url().ends_with("?page=2") {
                    client::response().json(page_last.clone())
                } else {
                    client::response().status(404)
                }
            },
        );

    let registry = app.resolve::<AdapterRegistry>().await;
    let adapter = registry.resolve_for(&sim_int).unwrap();
    assert_eq!(adapter.key(), SimAsnAdapter::KEY);

    let crypto_box = CredentialBox::from_config().unwrap();
    let secret = open_active_credential(&crypto_box, sim_int.id, "client_secret")
        .await
        .unwrap();
    let mut secrets = SecretBag::new();
    secrets.insert("client_secret", secret);

    let mappings = field_mapping::list_by_endpoint(ep.id).await?;
    let lookups = HashMap::new();

    // Halaman 1: sengaja minta per_page=500 untuk membuktikan clamping ke 100.
    let out1 = adapter
        .fetch(AdapterContext {
            integration: sim_int.clone(),
            secrets: secrets.clone(),
            endpoint: ep.clone(),
            params: json!({}),
            pagination: Some(Cursor::Page {
                page: 1,
                per_page: 500,
            }),
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out1.records.len(), 3);
    assert!(!out1.exhausted);
    assert_eq!(out1.total_reported, Some(20247));
    assert_eq!(
        out1.next_cursor,
        Some(Cursor::Page {
            page: 2,
            per_page: 100
        })
    );

    // Halaman 2 (last_page = 2): memakai cache token yang sama & berhenti di last_page.
    let out2 = adapter
        .fetch(AdapterContext {
            integration: sim_int.clone(),
            secrets,
            endpoint: ep,
            params: json!({}),
            pagination: out1.next_cursor,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out2.records.len(), 1);
    assert!(out2.exhausted);
    assert_eq!(out2.next_cursor, None);

    // Pastikan /oauth/token hanya dipanggil 1x untuk dua halaman (token cached).
    let token_calls = fake
        .sent()
        .into_iter()
        .filter(|r| r.url().ends_with("/oauth/token"))
        .count();
    assert_eq!(token_calls, 1);

    // Mapping & upsert seluruh 4 record ke resource_records.
    let mut mapped_all = Vec::new();
    for raw in out1.records.into_iter().chain(out2.records.into_iter()) {
        let mapped = apply_mappings(&raw.data, &mappings, &lookups).expect("mapping SIM-ASN valid");
        let (stored, outcome) = upsert_if_changed(&UpsertResourceInput {
            integration_id: sim_int.id,
            resource: "employees".to_owned(),
            external_id: mapped.external_id.clone(),
            payload: mapped.payload.clone(),
            checksum: mapped.checksum.clone(),
            source_updated_at: None,
            expires_at: None,
        })
        .await?;
        assert_eq!(outcome, UpsertOutcome::Created);
        assert_eq!(stored.checksum, mapped.checksum);
        mapped_all.push(mapped);
    }

    // Verifikasi aturan Bagian G.7b:
    // 1. nip: null tetap tersimpan; custom_fields: null menjadi []; field pribadi tak dipetakan hilang.
    let politisi_1 = resource_record::find_by_external_id(
        sim_int.id,
        "employees",
        "934cf6d8-e244-4e17-9555-f67a4dbd64f7",
    )
    .await?
    .unwrap();
    assert_eq!(politisi_1.payload["employee_type"], "politisi");
    assert_eq!(politisi_1.payload["employee_number"], Value::Null);
    assert_eq!(politisi_1.payload["organization_external_id"], Value::Null);
    assert_eq!(politisi_1.payload["retirement_date"], Value::Null);
    assert_eq!(politisi_1.payload["custom_fields"], json!([]));
    assert!(politisi_1.payload.get("photo").is_none());
    assert!(politisi_1.payload.get("video_url").is_none());
    assert!(politisi_1.payload.get("usia").is_none());
    assert!(politisi_1.payload.get("panggilan").is_none());

    let pns_1 = resource_record::find_by_external_id(
        sim_int.id,
        "employees",
        "4500bb74-4924-40f2-b8e5-e6cbdbee4f13",
    )
    .await?
    .unwrap();
    assert_eq!(pns_1.payload["employee_type"], "pns");
    assert_eq!(pns_1.payload["birth_date"], "1978-05-21");
    assert_eq!(pns_1.payload["retirement_date"], "2038-06-01");
    assert_eq!(pns_1.payload["organization_short_name"], "SETDA");
    assert!(pns_1.payload.get("skpd").is_none());

    // Re-upsert data identik -> seluruhnya Skipped (idempoten).
    for mapped in &mapped_all {
        let (_, outcome) = upsert_if_changed(&UpsertResourceInput {
            integration_id: sim_int.id,
            resource: "employees".to_owned(),
            external_id: mapped.external_id.clone(),
            payload: mapped.payload.clone(),
            checksum: mapped.checksum.clone(),
            source_updated_at: None,
            expires_at: None,
        })
        .await?;
        assert_eq!(outcome, UpsertOutcome::Skipped);
    }

    // Ubah satu field -> outcome Updated dan checksum berubah.
    let mut updated_payload = mapped_all[0].payload.clone();
    updated_payload["full_name"] = json!("H. Aep Syaepuloh (Updated)");
    let updated_checksum = compute_checksum(&updated_payload);
    let (updated_row, outcome) = upsert_if_changed(&UpsertResourceInput {
        integration_id: sim_int.id,
        resource: "employees".to_owned(),
        external_id: mapped_all[0].external_id.clone(),
        payload: updated_payload,
        checksum: updated_checksum.clone(),
        source_updated_at: None,
        expires_at: None,
    })
    .await?;
    assert_eq!(outcome, UpsertOutcome::Updated);
    assert_eq!(updated_row.checksum, updated_checksum);

    // Filter ASN untuk Corpu (O-08): politisi tidak ikut dikonsumsi.
    let asn_types: Vec<String> = VALID_ASN_EMPLOYEE_TYPES
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let asn_only = list_by_resource(sim_int.id, "employees", Some(&asn_types)).await?;
    assert_eq!(asn_only.len(), 2);
    assert!(
        asn_only
            .iter()
            .all(|r| r.payload["employee_type"] == "pns" || r.payload["employee_type"] == "pppk")
    );

    Ok(())
}

#[laravel::test(app = common::app)]
async fn sim_asn_pagination_stops_at_last_page_not_empty_data(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;
    let (sim_int, ep) = setup_sim_asn_db("sim-asn-empty-mid").await?;

    let token_ok: Value = serde_json::from_str(FIXTURE_TOKEN_OK)?;
    let page_last: Value = serde_json::from_str(FIXTURE_PEGAWAI_PAGE_LAST)?;

    let _fake = client::fake()
        .prevent_stray_requests()
        .with(
            "https://api.sim-asn.bkpsdm.karawangkab.go.id/oauth/token",
            move |_: &Request| client::response().json(token_ok.clone()),
        )
        .with(
            "https://api.sim-asn.bkpsdm.karawangkab.go.id/api/pegawai*",
            move |req: &Request| {
                if req.url().contains("?page=1&") || req.url().ends_with("?page=1") {
                    client::response().json(json!({
                        "current_page": 1,
                        "data": [],
                        "last_page": 2,
                        "per_page": 100,
                        "total": 1
                    }))
                } else {
                    client::response().json(page_last.clone())
                }
            },
        );

    let adapter = SimAsnAdapter::new();
    let mut secrets = SecretBag::new();
    secrets.insert("client_secret", "sim-asn-fixture-secret");

    let out1 = adapter
        .fetch(AdapterContext {
            integration: sim_int.clone(),
            secrets: secrets.clone(),
            endpoint: ep.clone(),
            params: json!({}),
            pagination: None,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert!(out1.records.is_empty());
    assert!(!out1.exhausted);
    assert_eq!(
        out1.next_cursor,
        Some(Cursor::Page {
            page: 2,
            per_page: 100
        })
    );

    let out2 = adapter
        .fetch(AdapterContext {
            integration: sim_int,
            secrets,
            endpoint: ep,
            params: json!({}),
            pagination: out1.next_cursor,
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(out2.records.len(), 1);
    assert!(out2.exhausted);
    assert_eq!(out2.next_cursor, None);

    Ok(())
}

#[laravel::test(app = common::app)]
async fn sim_asn_connection_test_invalid_token_and_readonly_push(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;
    let (sim_int, ep) = setup_sim_asn_db("sim-asn-test").await?;

    let token_ok: Value = serde_json::from_str(FIXTURE_TOKEN_OK)?;
    let token_invalid: Value = serde_json::from_str(FIXTURE_TOKEN_INVALID)?;
    let page_1: Value = serde_json::from_str(FIXTURE_PEGAWAI_PAGE_1)?;

    let _fake = client::fake()
        .prevent_stray_requests()
        .with(
            "https://api.sim-asn.bkpsdm.karawangkab.go.id/oauth/token",
            move |req: &Request| {
                let body = req.data();
                if body["client_secret"] == "sim-asn-fixture-secret" {
                    client::response().json(token_ok.clone())
                } else {
                    client::response().status(401).json(token_invalid.clone())
                }
            },
        )
        .with(
            "https://api.sim-asn.bkpsdm.karawangkab.go.id/api/pegawai*",
            move |req: &Request| {
                if req.url().contains("per_page=1") {
                    client::response().json(page_1.clone())
                } else {
                    client::response().status(400)
                }
            },
        );

    let adapter = SimAsnAdapter::new();
    let mut ok_secrets = SecretBag::new();
    ok_secrets.insert("client_secret", "sim-asn-fixture-secret");

    let ok_ctx = AdapterContext {
        integration: sim_int.clone(),
        secrets: ok_secrets,
        endpoint: ep.clone(),
        params: json!({}),
        pagination: None,
        http: Client::new(),
    };
    let ok_test = adapter.test(&ok_ctx).await;
    assert!(ok_test.ok);
    assert_eq!(ok_test.stages.len(), 2);
    assert_eq!(ok_test.stages[0].stage, ConnectionStage::Auth);
    assert_eq!(ok_test.stages[1].stage, ConnectionStage::Sample);

    // Kredensial salah -> test() gagal di tahap Auth, fetch() -> AuthFailed.
    let mut bad_secrets = SecretBag::new();
    bad_secrets.insert("client_secret", "salah");
    let bad_ctx = AdapterContext {
        integration: sim_int.clone(),
        secrets: bad_secrets,
        endpoint: ep.clone(),
        params: json!({}),
        pagination: None,
        http: Client::new(),
    };
    let bad_test = adapter.test(&bad_ctx).await;
    assert!(!bad_test.ok);
    assert_eq!(bad_test.stages.len(), 1);
    assert_eq!(bad_test.stages[0].stage, ConnectionStage::Auth);

    let err = adapter.fetch(bad_ctx).await.unwrap_err();
    assert!(matches!(err, AdapterError::AuthFailed(_)));
    assert!(!err.is_retryable());

    // push() pada sim_asn ditolak karena read-only (ADR-009).
    let push_err = adapter
        .push(
            ok_ctx,
            vec![CanonicalRecord {
                resource: "employees".to_owned(),
                external_id: "1".to_owned(),
                payload: json!({}),
            }],
        )
        .await
        .unwrap_err();
    assert!(matches!(push_err, AdapterError::UnsupportedOperation(_)));

    Ok(())
}
