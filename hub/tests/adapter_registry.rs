mod common;

use std::sync::Arc;

use async_trait::async_trait;
use hub::actions::applications::{RegisterApplicationInput, register_application};
use hub::actions::credentials::{open_active_credential, store_credential};
use hub::crypto::CredentialBox;
use hub::integrations::{
    AdapterContext, AdapterError, AdapterOutput, AdapterRegistry, CanonicalRecord, ConnectionStage,
    ConnectionTest, Cursor, IntegrationAdapter, PushResult, RawRecord, RegistryError, SecretBag,
    StageResult,
};
use hub::models::integration::{
    self, NewIntegration, find_visible_to_application, list_visible_to_application,
};
use hub::models::integration_endpoint::{self, NewIntegrationEndpoint};
use laravel::Application;
use laravel::http::client::Client;
use laravel::testing::InteractsWithDatabase;
use serde_json::json;
use uuid::Uuid;

struct StubGenericRestAdapter;

#[async_trait]
impl IntegrationAdapter for StubGenericRestAdapter {
    fn key(&self) -> &'static str {
        "generic_rest"
    }

    async fn test(&self, _ctx: &AdapterContext) -> ConnectionTest {
        ConnectionTest::from_stages(vec![StageResult {
            stage: ConnectionStage::Sample,
            ok: true,
            duration_ms: 12,
            detail: "generic_rest stub ok".to_owned(),
        }])
    }

    async fn fetch(&self, ctx: AdapterContext) -> Result<AdapterOutput, AdapterError> {
        Ok(AdapterOutput {
            records: vec![RawRecord {
                external_id: Some("rest-1".to_owned()),
                data: json!({ "adapter": self.key(), "path": ctx.endpoint.path }),
            }],
            next_cursor: None,
            exhausted: true,
            total_reported: Some(1),
        })
    }

    async fn push(
        &self,
        _ctx: AdapterContext,
        records: Vec<CanonicalRecord>,
    ) -> Result<PushResult, AdapterError> {
        Ok(PushResult {
            accepted: records.len(),
            failed: 0,
            errors: vec![],
        })
    }
}

struct StubSimAsnAdapter;

#[async_trait]
impl IntegrationAdapter for StubSimAsnAdapter {
    fn key(&self) -> &'static str {
        "sim_asn"
    }

    async fn test(&self, _ctx: &AdapterContext) -> ConnectionTest {
        ConnectionTest::from_stages(vec![StageResult {
            stage: ConnectionStage::Auth,
            ok: true,
            duration_ms: 25,
            detail: "sim_asn stub ok".to_owned(),
        }])
    }

    async fn fetch(&self, _ctx: AdapterContext) -> Result<AdapterOutput, AdapterError> {
        Ok(AdapterOutput {
            records: vec![RawRecord {
                external_id: Some("934cf6d8-0000-0000-0000-000000000001".to_owned()),
                data: json!({ "adapter": self.key(), "jenis": "pns" }),
            }],
            next_cursor: Some(Cursor::Page {
                page: 2,
                per_page: 100,
            }),
            exhausted: false,
            total_reported: Some(20247),
        })
    }

    async fn push(
        &self,
        _ctx: AdapterContext,
        _records: Vec<CanonicalRecord>,
    ) -> Result<PushResult, AdapterError> {
        Err(AdapterError::UnsupportedOperation(
            "sim_asn hanya mendukung inbound".to_owned(),
        ))
    }
}

#[laravel::test(app = common::app)]
async fn two_adapters_registered_and_selected_by_key(app: Application) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;

    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(StubGenericRestAdapter)).unwrap();
    registry.register(Arc::new(StubSimAsnAdapter)).unwrap();

    assert_eq!(registry.len(), 2);
    assert!(!registry.is_empty());
    assert_eq!(registry.keys(), vec!["generic_rest", "sim_asn"]);
    assert!(registry.contains("generic_rest"));
    assert!(registry.contains("sim_asn"));

    assert_eq!(
        registry.register(Arc::new(StubSimAsnAdapter)).unwrap_err(),
        RegistryError::DuplicateAdapter("sim_asn".to_owned())
    );
    assert_eq!(
        registry.get("tidak_ada").err().unwrap(),
        RegistryError::UnknownAdapter("tidak_ada".to_owned())
    );

    let rest_int = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "generic_rest".to_owned(),
        code: "eksternal-rest".to_owned(),
        name: "REST Eksternal".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://api.example.go.id".to_owned()),
        auth_type: "bearer".to_owned(),
        status: "draft".to_owned(),
        timeout_ms: 15_000,
        retry_policy: json!({ "max": 3 }),
        config: json!({}),
    })
    .await?;

    let rest_ep = integration_endpoint::insert(&NewIntegrationEndpoint {
        id: Uuid::now_v7(),
        integration_id: rest_int.id,
        code: "items.list".to_owned(),
        method: "GET".to_owned(),
        path: "/v1/items".to_owned(),
        direction: "inbound".to_owned(),
        resource: Some("items".to_owned()),
        pagination: Some(json!({ "style": "page" })),
        request_schema: None,
        response_schema: None,
    })
    .await?;

    let sim_int = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "sim_asn".to_owned(),
        code: "sim-asn".to_owned(),
        name: "SIM-ASN".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://api.sim-asn.bkpsdm.karawangkab.go.id".to_owned()),
        auth_type: "oauth2_cc".to_owned(),
        status: "draft".to_owned(),
        timeout_ms: 15_000,
        retry_policy: json!({ "max": 3 }),
        config: json!({ "scope": "*", "page_size": 100 }),
    })
    .await?;

    let sim_ep = integration_endpoint::insert(&NewIntegrationEndpoint {
        id: Uuid::now_v7(),
        integration_id: sim_int.id,
        code: "employees.list".to_owned(),
        method: "GET".to_owned(),
        path: "/api/pegawai".to_owned(),
        direction: "inbound".to_owned(),
        resource: Some("employees".to_owned()),
        pagination: Some(json!({ "style": "page", "page_param": "page", "per_page_param": "per_page" })),
        request_schema: None,
        response_schema: None,
    })
    .await?;

    // Muat ulang dari DB dan pilih adapter lewat adapter_key.
    let loaded_rest = integration::find_by_id(rest_int.id).await?.unwrap();
    let loaded_rest_ep = integration_endpoint::find_by_code(loaded_rest.id, "items.list")
        .await?
        .unwrap();
    assert_eq!(loaded_rest_ep, rest_ep);

    let rest_adapter = registry.resolve_for(&loaded_rest).unwrap();
    assert_eq!(rest_adapter.key(), "generic_rest");
    let rest_ctx = AdapterContext {
        integration: loaded_rest,
        secrets: SecretBag::new(),
        endpoint: loaded_rest_ep,
        params: json!({}),
        pagination: None,
        http: Client::new(),
    };
    assert!(rest_adapter.test(&rest_ctx).await.ok);
    let rest_out = rest_adapter.fetch(AdapterContext {
        integration: rest_ctx.integration.clone(),
        secrets: SecretBag::new(),
        endpoint: rest_ctx.endpoint.clone(),
        params: json!({}),
        pagination: None,
        http: Client::new(),
    })
    .await
    .unwrap();
    assert_eq!(rest_out.records[0].data["adapter"], "generic_rest");
    let pushed = rest_adapter
        .push(
            rest_ctx,
            vec![CanonicalRecord {
                resource: "items".to_owned(),
                external_id: "1".to_owned(),
                payload: json!({ "ok": true }),
            }],
        )
        .await
        .unwrap();
    assert_eq!(pushed.accepted, 1);

    let loaded_sim = integration::find_by_id(sim_int.id).await?.unwrap();
    let loaded_sim_ep = integration_endpoint::find_by_code(loaded_sim.id, "employees.list")
        .await?
        .unwrap();
    assert_eq!(loaded_sim_ep, sim_ep);

    let sim_adapter = registry.resolve_for(&loaded_sim).unwrap();
    assert_eq!(sim_adapter.key(), "sim_asn");
    let sim_ctx = AdapterContext {
        integration: loaded_sim,
        secrets: SecretBag::new(),
        endpoint: loaded_sim_ep,
        params: json!({}),
        pagination: Some(Cursor::Page {
            page: 1,
            per_page: 100,
        }),
        http: Client::new(),
    };
    assert!(sim_adapter.test(&sim_ctx).await.ok);
    let sim_out = sim_adapter
        .fetch(AdapterContext {
            integration: sim_ctx.integration.clone(),
            secrets: SecretBag::new(),
            endpoint: sim_ctx.endpoint.clone(),
            params: json!({}),
            pagination: sim_ctx.pagination.clone(),
            http: Client::new(),
        })
        .await
        .unwrap();
    assert_eq!(sim_out.records[0].data["adapter"], "sim_asn");
    assert_eq!(sim_out.total_reported, Some(20247));
    assert!(matches!(
        sim_adapter.push(sim_ctx, vec![]).await.unwrap_err(),
        AdapterError::UnsupportedOperation(_)
    ));

    Ok(())
}

#[laravel::test(app = common::app)]
async fn adapter_context_opens_encrypted_secret_without_debug_leak(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;

    let sim_int = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "sim_asn".to_owned(),
        code: "sim-asn-secret-ctx".to_owned(),
        name: "SIM-ASN Secret Ctx".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://api.sim-asn.bkpsdm.karawangkab.go.id".to_owned()),
        auth_type: "oauth2_cc".to_owned(),
        status: "draft".to_owned(),
        timeout_ms: 15_000,
        retry_policy: json!({}),
        config: json!({}),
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
        pagination: None,
        request_schema: None,
        response_schema: None,
    })
    .await?;

    let crypto_box = CredentialBox::from_config().unwrap();
    let secret = "rahasia-adapter-spi-777";
    store_credential(&crypto_box, sim_int.id, "client_secret", secret, None)
        .await
        .unwrap();

    let opened = open_active_credential(&crypto_box, sim_int.id, "client_secret")
        .await
        .unwrap();
    let mut secrets = SecretBag::new();
    secrets.insert("client_secret", opened);

    let ctx = AdapterContext {
        integration: sim_int,
        secrets,
        endpoint: ep,
        params: json!({}),
        pagination: None,
        http: Client::new(),
    };

    let ctx_dbg = format!("{ctx:?}");
    assert!(!ctx_dbg.contains(secret));
    assert!(ctx_dbg.contains("client_secret"));
    assert_eq!(ctx.secrets.require("client_secret").unwrap(), secret);

    Ok(())
}

#[laravel::test(app = common::app)]
async fn integration_model_enforces_application_isolation_and_platform_visibility(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;

    let corpu = register_application(RegisterApplicationInput {
        code: "corpu".to_owned(),
        name: "Karawang Corpu".to_owned(),
        owner_unit: "BKPSDM".to_owned(),
        description: None,
    })
    .await
    .unwrap();

    let mutasi = register_application(RegisterApplicationInput {
        code: "mutasi-rotasi".to_owned(),
        name: "Mutasi & Rotasi".to_owned(),
        owner_unit: "BKPSDM".to_owned(),
        description: None,
    })
    .await
    .unwrap();

    let _private_corpu = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: Some(corpu.id),
        adapter_key: "generic_rest".to_owned(),
        code: "moodle-corpu".to_owned(),
        name: "Moodle Corpu".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://lms.karawangkab.go.id".to_owned()),
        auth_type: "bearer".to_owned(),
        status: "active".to_owned(),
        timeout_ms: 10_000,
        retry_policy: json!({}),
        config: json!({}),
    })
    .await?;

    let _platform_sim_asn = integration::insert(&NewIntegration {
        id: Uuid::now_v7(),
        application_id: None,
        adapter_key: "sim_asn".to_owned(),
        code: "sim-asn".to_owned(),
        name: "SIM-ASN Platform".to_owned(),
        category: "directory".to_owned(),
        base_url: Some("https://api.sim-asn.bkpsdm.karawangkab.go.id".to_owned()),
        auth_type: "oauth2_cc".to_owned(),
        status: "active".to_owned(),
        timeout_ms: 15_000,
        retry_policy: json!({}),
        config: json!({}),
    })
    .await?;

    let corpu_list = list_visible_to_application(corpu.id).await?;
    assert_eq!(corpu_list.len(), 2);
    assert!(find_visible_to_application(corpu.id, "moodle-corpu").await?.is_some());
    assert!(find_visible_to_application(corpu.id, "sim-asn").await?.is_some());

    let mutasi_list = list_visible_to_application(mutasi.id).await?;
    assert_eq!(mutasi_list.len(), 1);
    assert_eq!(mutasi_list[0].code, "sim-asn");
    assert!(
        find_visible_to_application(mutasi.id, "moodle-corpu")
            .await?
            .is_none()
    );

    // Pastikan AdapterRegistry tersedia dari container aplikasi.
    let container_registry = app.resolve::<AdapterRegistry>().await;
    assert!(container_registry.contains("generic_rest"));

    Ok(())
}
