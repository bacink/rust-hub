//! Ringkasan publik portal HUB (hanya metadata agregat & katalog non-rahasia).
//!
//! Patuh ADR-003 (batas modul via `actions/`) dan ADR-005 / Bagian J:
//! tidak pernah mengembalikan `base_url`, `config`, `retry_policy`,
//! `credentials`, `client_id`, `secret_hash`, atau `scopes`.

use laravel::db;
use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ApplicationCounts {
    pub total: i64,
    pub active: i64,
    pub suspended: i64,
    pub archived: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IntegrationCounts {
    pub total: i64,
    pub active: i64,
    pub testing: i64,
    pub draft: i64,
    pub disabled: i64,
    pub platform_owned: i64,
    pub app_owned: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AdapterCounts {
    pub total: i64,
    pub custom: i64,
    pub generic: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EndpointCounts {
    pub total: i64,
    pub inbound: i64,
    pub outbound: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct HubOverviewMetrics {
    pub applications: ApplicationCounts,
    pub integrations: IntegrationCounts,
    pub adapters: AdapterCounts,
    pub endpoints: EndpointCounts,
    pub database_ok: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ServiceCoverageRow {
    pub adapter_key: String,
    pub adapter_name: String,
    pub adapter_kind: String,
    pub adapter_version: String,
    pub description: Option<String>,
    pub integration_count: i64,
    pub active_count: i64,
    pub testing_count: i64,
    pub draft_count: i64,
    pub disabled_count: i64,
    pub endpoint_count: i64,
    pub readiness: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PublicApplicationSummary {
    pub code: String,
    pub name: String,
    pub owner_unit: String,
    pub description: Option<String>,
    pub status: String,
    pub integration_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PublicIntegrationSummary {
    pub code: String,
    pub name: String,
    pub adapter_key: String,
    pub adapter_name: String,
    pub category: String,
    pub auth_type: String,
    pub status: String,
    pub ownership_label: String,
    pub ownership_kind: String,
    pub endpoint_count: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RegistryLookupResult {
    pub kind: String,
    pub code: String,
    pub name: String,
    pub status: String,
    pub meta_primary: String,
    pub meta_secondary: String,
    pub description: Option<String>,
}

fn format_timestamp(ts: Timestamp) -> String {
    ts.to_string()
}

fn normalize_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn normalize_like_pattern(value: Option<&str>) -> Option<String> {
    normalize_filter(value).map(|s| format!("%{s}%"))
}

/// Muat metrik agregat publik untuk landing page dan header portal.
pub async fn load_overview() -> laravel::Result<HubOverviewMetrics> {
    let db_ok = matches!(db::query!("SELECT 1").scalar::<i32>().await, Ok(Some(1)));

    let app_row = db::query!(
        "SELECT
            COUNT(*)::bigint AS total,
            COUNT(*) FILTER (WHERE status = 'active')::bigint AS active,
            COUNT(*) FILTER (WHERE status = 'suspended')::bigint AS suspended,
            COUNT(*) FILTER (WHERE status = 'archived')::bigint AS archived
         FROM applications"
    )
    .select_one()
    .await?
    .expect("agregat COUNT applications selalu mengembalikan satu baris");

    let int_row = db::query!(
        "SELECT
            COUNT(*)::bigint AS total,
            COUNT(*) FILTER (WHERE status = 'active')::bigint AS active,
            COUNT(*) FILTER (WHERE status = 'testing')::bigint AS testing,
            COUNT(*) FILTER (WHERE status = 'draft')::bigint AS draft,
            COUNT(*) FILTER (WHERE status = 'disabled')::bigint AS disabled,
            COUNT(*) FILTER (WHERE application_id IS NULL)::bigint AS platform_owned,
            COUNT(*) FILTER (WHERE application_id IS NOT NULL)::bigint AS app_owned
         FROM integrations"
    )
    .select_one()
    .await?
    .expect("agregat COUNT integrations selalu mengembalikan satu baris");

    let adapter_row = db::query!(
        "SELECT
            COUNT(*)::bigint AS total,
            COUNT(*) FILTER (WHERE kind = 'custom')::bigint AS custom,
            COUNT(*) FILTER (WHERE kind = 'generic')::bigint AS generic
         FROM adapters"
    )
    .select_one()
    .await?
    .expect("agregat COUNT adapters selalu mengembalikan satu baris");

    let endpoint_row = db::query!(
        "SELECT
            COUNT(*)::bigint AS total,
            COUNT(*) FILTER (WHERE direction = 'inbound')::bigint AS inbound,
            COUNT(*) FILTER (WHERE direction = 'outbound')::bigint AS outbound
         FROM integration_endpoints"
    )
    .select_one()
    .await?
    .expect("agregat COUNT integration_endpoints selalu mengembalikan satu baris");

    Ok(HubOverviewMetrics {
        applications: ApplicationCounts {
            total: app_row.try_get("total")?,
            active: app_row.try_get("active")?,
            suspended: app_row.try_get("suspended")?,
            archived: app_row.try_get("archived")?,
        },
        integrations: IntegrationCounts {
            total: int_row.try_get("total")?,
            active: int_row.try_get("active")?,
            testing: int_row.try_get("testing")?,
            draft: int_row.try_get("draft")?,
            disabled: int_row.try_get("disabled")?,
            platform_owned: int_row.try_get("platform_owned")?,
            app_owned: int_row.try_get("app_owned")?,
        },
        adapters: AdapterCounts {
            total: adapter_row.try_get("total")?,
            custom: adapter_row.try_get("custom")?,
            generic: adapter_row.try_get("generic")?,
        },
        endpoints: EndpointCounts {
            total: endpoint_row.try_get("total")?,
            inbound: endpoint_row.try_get("inbound")?,
            outbound: endpoint_row.try_get("outbound")?,
        },
        database_ok: db_ok,
    })
}

/// Muat matriks cakupan layanan/adapter HUB (SIM-ASN, SI-ASN, TTE, Generic REST, dll.).
pub async fn load_service_coverage() -> laravel::Result<Vec<ServiceCoverageRow>> {
    let rows = db::query!(
        "SELECT
            a.key AS adapter_key,
            a.name AS adapter_name,
            a.kind AS adapter_kind,
            a.version AS adapter_version,
            a.description AS description,
            COUNT(DISTINCT i.id)::bigint AS integration_count,
            COUNT(DISTINCT i.id) FILTER (WHERE i.status = 'active')::bigint AS active_count,
            COUNT(DISTINCT i.id) FILTER (WHERE i.status = 'testing')::bigint AS testing_count,
            COUNT(DISTINCT i.id) FILTER (WHERE i.status = 'draft')::bigint AS draft_count,
            COUNT(DISTINCT i.id) FILTER (WHERE i.status = 'disabled')::bigint AS disabled_count,
            COUNT(DISTINCT e.id)::bigint AS endpoint_count
         FROM adapters a
         LEFT JOIN integrations i ON i.adapter_key = a.key
         LEFT JOIN integration_endpoints e ON e.integration_id = i.id
         GROUP BY a.key, a.name, a.kind, a.version, a.description
         ORDER BY
            CASE a.key
                WHEN 'sim_asn' THEN 1
                WHEN 'si_asn' THEN 2
                WHEN 'tte' THEN 3
                WHEN 'generic_rest' THEN 4
                ELSE 5
            END,
            a.name ASC"
    )
    .select()
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let integration_count: i64 = row.try_get("integration_count")?;
        let active_count: i64 = row.try_get("active_count")?;
        let testing_count: i64 = row.try_get("testing_count")?;

        let readiness = if active_count > 0 {
            "active"
        } else if testing_count > 0 {
            "testing"
        } else if integration_count > 0 {
            "draft"
        } else {
            "ready"
        }
        .to_owned();

        out.push(ServiceCoverageRow {
            adapter_key: row.try_get("adapter_key")?,
            adapter_name: row.try_get("adapter_name")?,
            adapter_kind: row.try_get("adapter_kind")?,
            adapter_version: row.try_get("adapter_version")?,
            description: row.try_get("description")?,
            integration_count,
            active_count,
            testing_count,
            draft_count: row.try_get("draft_count")?,
            disabled_count: row.try_get("disabled_count")?,
            endpoint_count: row.try_get("endpoint_count")?,
            readiness,
        });
    }

    Ok(out)
}

/// Muat daftar publik aplikasi konsumen pengguna HUB tanpa kolom rahasia (`client_id`, `secret_hash`, `scopes`).
pub async fn list_public_applications(
    q: Option<&str>,
    status: Option<&str>,
) -> laravel::Result<Vec<PublicApplicationSummary>> {
    let pattern = normalize_like_pattern(q);
    let status_filter = normalize_filter(status).filter(|s| {
        matches!(s.as_str(), "active" | "suspended" | "archived")
    });

    let rows = db::query!(
        "SELECT
            app.code,
            app.name,
            app.owner_unit,
            app.description,
            app.status,
            COUNT(i.id)::bigint AS integration_count,
            app.created_at
         FROM applications app
         LEFT JOIN integrations i ON i.application_id = app.id
         WHERE ({pattern}::text IS NULL
                OR app.code ILIKE {pattern}
                OR app.name ILIKE {pattern}
                OR app.owner_unit ILIKE {pattern}
                OR COALESCE(app.description, '') ILIKE {pattern})
           AND ({status_filter}::text IS NULL OR app.status = {status_filter})
         GROUP BY app.id, app.code, app.name, app.owner_unit, app.description, app.status, app.created_at
         ORDER BY
            CASE app.status WHEN 'active' THEN 1 WHEN 'suspended' THEN 2 ELSE 3 END,
            app.name ASC"
    )
    .select()
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let created_at: Timestamp = row.try_get("created_at")?;
        out.push(PublicApplicationSummary {
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            owner_unit: row.try_get("owner_unit")?,
            description: row.try_get("description")?,
            status: row.try_get("status")?,
            integration_count: row.try_get("integration_count")?,
            created_at: format_timestamp(created_at),
        });
    }

    Ok(out)
}

/// Muat daftar publik integrasi layanan tanpa kolom rahasia (`base_url`, `config`, `retry_policy`, `credentials`).
pub async fn list_public_integrations(
    q: Option<&str>,
    status: Option<&str>,
    adapter: Option<&str>,
) -> laravel::Result<Vec<PublicIntegrationSummary>> {
    let pattern = normalize_like_pattern(q);
    let status_filter = normalize_filter(status).filter(|s| {
        matches!(s.as_str(), "active" | "testing" | "draft" | "disabled")
    });
    let adapter_filter = normalize_filter(adapter);

    let rows = db::query!(
        "SELECT
            i.code,
            i.name,
            i.adapter_key,
            a.name AS adapter_name,
            i.category,
            i.auth_type,
            i.status,
            CASE WHEN i.application_id IS NULL THEN 'Platform HUB' ELSE COALESCE(app.name, 'Aplikasi Terhubung') END AS ownership_label,
            CASE WHEN i.application_id IS NULL THEN 'platform' ELSE 'application' END AS ownership_kind,
            COUNT(e.id)::bigint AS endpoint_count,
            i.updated_at
         FROM integrations i
         JOIN adapters a ON a.key = i.adapter_key
         LEFT JOIN applications app ON app.id = i.application_id
         LEFT JOIN integration_endpoints e ON e.integration_id = i.id
         WHERE ({pattern}::text IS NULL
                OR i.code ILIKE {pattern}
                OR i.name ILIKE {pattern}
                OR i.category ILIKE {pattern}
                OR a.key ILIKE {pattern}
                OR a.name ILIKE {pattern})
           AND ({status_filter}::text IS NULL OR i.status = {status_filter})
           AND ({adapter_filter}::text IS NULL OR i.adapter_key = {adapter_filter})
         GROUP BY i.id, i.code, i.name, i.adapter_key, a.name, i.category, i.auth_type, i.status, i.application_id, app.name, i.updated_at
         ORDER BY
            CASE i.status WHEN 'active' THEN 1 WHEN 'testing' THEN 2 WHEN 'draft' THEN 3 ELSE 4 END,
            i.name ASC"
    )
    .select()
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let updated_at: Timestamp = row.try_get("updated_at")?;
        out.push(PublicIntegrationSummary {
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            adapter_key: row.try_get("adapter_key")?,
            adapter_name: row.try_get("adapter_name")?,
            category: row.try_get("category")?,
            auth_type: row.try_get("auth_type")?,
            status: row.try_get("status")?,
            ownership_label: row.try_get("ownership_label")?,
            ownership_kind: row.try_get("ownership_kind")?,
            endpoint_count: row.try_get("endpoint_count")?,
            updated_at: format_timestamp(updated_at),
        });
    }

    Ok(out)
}

/// Cari status publik satu entri registri (aplikasi atau integrasi) berdasarkan `code`.
pub async fn lookup_registry_code(
    kind: &str,
    code: &str,
) -> laravel::Result<Option<RegistryLookupResult>> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    match kind {
        "application" => {
            let row = db::query!(
                "SELECT
                    app.code,
                    app.name,
                    app.owner_unit,
                    app.description,
                    app.status,
                    COUNT(i.id)::bigint AS integration_count
                 FROM applications app
                 LEFT JOIN integrations i ON i.application_id = app.id
                 WHERE LOWER(app.code) = LOWER({trimmed})
                 GROUP BY app.id, app.code, app.name, app.owner_unit, app.description, app.status"
            )
            .select_one()
            .await?;

            let Some(row) = row else {
                return Ok(None);
            };
            let integration_count: i64 = row.try_get("integration_count")?;
            let owner_unit: String = row.try_get("owner_unit")?;
            Ok(Some(RegistryLookupResult {
                kind: String::from("application"),
                code: row.try_get("code")?,
                name: row.try_get("name")?,
                status: row.try_get("status")?,
                meta_primary: owner_unit,
                meta_secondary: format!("{integration_count} integrasi khusus aplikasi"),
                description: row.try_get("description")?,
            }))
        }
        "integration" => {
            let row = db::query!(
                "SELECT
                    i.code,
                    i.name,
                    i.status,
                    i.category,
                    a.name AS adapter_name,
                    CASE WHEN i.application_id IS NULL THEN 'Platform HUB' ELSE COALESCE(app.name, 'Aplikasi Terhubung') END AS ownership_label,
                    COUNT(e.id)::bigint AS endpoint_count
                 FROM integrations i
                 JOIN adapters a ON a.key = i.adapter_key
                 LEFT JOIN applications app ON app.id = i.application_id
                 LEFT JOIN integration_endpoints e ON e.integration_id = i.id
                 WHERE LOWER(i.code) = LOWER({trimmed})
                 GROUP BY i.id, i.code, i.name, i.status, i.category, a.name, i.application_id, app.name
                 ORDER BY CASE WHEN i.application_id IS NULL THEN 0 ELSE 1 END, i.created_at ASC
                 LIMIT 1"
            )
            .select_one()
            .await?;

            let Some(row) = row else {
                return Ok(None);
            };
            let adapter_name: String = row.try_get("adapter_name")?;
            let ownership_label: String = row.try_get("ownership_label")?;
            let endpoint_count: i64 = row.try_get("endpoint_count")?;
            let category: String = row.try_get("category")?;
            Ok(Some(RegistryLookupResult {
                kind: String::from("integration"),
                code: row.try_get("code")?,
                name: row.try_get("name")?,
                status: row.try_get("status")?,
                meta_primary: format!("{adapter_name} · {ownership_label}"),
                meta_secondary: format!("{endpoint_count} endpoint terkonfigurasi · Kategori {category}"),
                description: None,
            }))
        }
        _ => Ok(None),
    }
}
