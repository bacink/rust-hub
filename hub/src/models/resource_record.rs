//! Model tabel `resource_records` (cache transit resource kanonis).

use laravel::db::{self, Json, Row};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResourceRecord {
    pub id: Uuid,
    pub integration_id: Uuid,
    pub resource: String,
    pub external_id: String,
    pub payload: Value,
    pub checksum: String,
    pub source_updated_at: Option<Timestamp>,
    pub synced_at: Timestamp,
    pub expires_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpsertOutcome {
    Created,
    Updated,
    Skipped,
}

#[derive(Debug, Clone)]
pub struct UpsertResourceInput {
    pub integration_id: Uuid,
    pub resource: String,
    pub external_id: String,
    pub payload: Value,
    pub checksum: String,
    pub source_updated_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
}

fn from_row(row: &Row) -> laravel::Result<ResourceRecord> {
    Ok(ResourceRecord {
        id: row.try_get("id")?,
        integration_id: row.try_get("integration_id")?,
        resource: row.try_get("resource")?,
        external_id: row.try_get("external_id")?,
        payload: row.try_get("payload")?,
        checksum: row.try_get("checksum")?,
        source_updated_at: row.try_get("source_updated_at")?,
        synced_at: row.try_get("synced_at")?,
        expires_at: row.try_get("expires_at")?,
    })
}

pub async fn find_by_external_id(
    integration_id: Uuid,
    resource: &str,
    external_id: &str,
) -> laravel::Result<Option<ResourceRecord>> {
    let row = db::query!(
        "SELECT id, integration_id, resource, external_id, payload, checksum, source_updated_at, synced_at, expires_at
         FROM resource_records
         WHERE integration_id = {integration_id}
           AND resource = {resource}
           AND external_id = {external_id}"
    )
    .select_one()
    .await?;

    row.as_ref().map(from_row).transpose()
}

/// Upsert idempoten berbasis `(integration_id, resource, external_id)` dan `checksum`.
pub async fn upsert_if_changed(
    input: &UpsertResourceInput,
) -> laravel::Result<(ResourceRecord, UpsertOutcome)> {
    let integration_id = input.integration_id;
    let resource = &input.resource;
    let external_id = &input.external_id;
    let payload = &input.payload;
    let checksum = &input.checksum;
    let source_updated_at = input.source_updated_at;
    let expires_at = input.expires_at;

    if let Some(existing) = find_by_external_id(integration_id, resource, external_id).await? {
        if existing.checksum == *checksum {
            let existing_id = existing.id;
            let row = db::query!(
                "UPDATE resource_records
                 SET synced_at = now(),
                     expires_at = COALESCE({expires_at}, expires_at)
                 WHERE id = {existing_id}
                 RETURNING id, integration_id, resource, external_id, payload, checksum, source_updated_at, synced_at, expires_at"
            )
            .update_returning()
            .await?
            .expect("UPDATE ... RETURNING resource_records harus mengembalikan satu baris");

            return Ok((from_row(&row)?, UpsertOutcome::Skipped));
        }

        let existing_id = existing.id;
        let row = db::query!(
            "UPDATE resource_records
             SET payload = {payload},
                 checksum = {checksum},
                 source_updated_at = {source_updated_at},
                 synced_at = now(),
                 expires_at = COALESCE({expires_at}, expires_at)
             WHERE id = {existing_id}
             RETURNING id, integration_id, resource, external_id, payload, checksum, source_updated_at, synced_at, expires_at"
        )
        .update_returning()
        .await?
        .expect("UPDATE ... RETURNING resource_records harus mengembalikan satu baris");

        return Ok((from_row(&row)?, UpsertOutcome::Updated));
    }

    let id = Uuid::now_v7();
    let row = db::query!(
        "INSERT INTO resource_records
         (id, integration_id, resource, external_id, payload, checksum, source_updated_at, expires_at)
         VALUES ({id}, {integration_id}, {resource}, {external_id}, {payload}, {checksum}, {source_updated_at}, {expires_at})
         RETURNING id, integration_id, resource, external_id, payload, checksum, source_updated_at, synced_at, expires_at"
    )
    .insert_returning()
    .await?
    .expect("INSERT ... RETURNING resource_records harus mengembalikan satu baris");

    Ok((from_row(&row)?, UpsertOutcome::Created))
}

pub async fn list_by_resource(
    integration_id: Uuid,
    resource: &str,
    employee_types: Option<&[String]>,
) -> laravel::Result<Vec<ResourceRecord>> {
    let rows = match employee_types {
        Some(types) if !types.is_empty() => {
            let types_json = Json(types);
            db::query!(
                "SELECT id, integration_id, resource, external_id, payload, checksum, source_updated_at, synced_at, expires_at
                 FROM resource_records
                 WHERE integration_id = {integration_id}
                   AND resource = {resource}
                   AND payload->>'employee_type' IN (
                       SELECT jsonb_array_elements_text(CAST({types_json} AS jsonb))
                   )
                 ORDER BY external_id ASC"
            )
            .select()
            .await?
        }
        Some(_) => return Ok(Vec::new()),
        None => {
            db::query!(
                "SELECT id, integration_id, resource, external_id, payload, checksum, source_updated_at, synced_at, expires_at
                 FROM resource_records
                 WHERE integration_id = {integration_id}
                   AND resource = {resource}
                 ORDER BY external_id ASC"
            )
            .select()
            .await?
        }
    };

    rows.iter().map(from_row).collect()
}
