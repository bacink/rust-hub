//! Model tabel `value_lookups` (tabel penerjemahan nilai enumerasi per integrasi).

use laravel::db::{self, Row};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValueLookup {
    pub id: Uuid,
    pub integration_id: Uuid,
    pub name: String,
    pub mapping: Value,
}

fn from_row(row: &Row) -> laravel::Result<ValueLookup> {
    Ok(ValueLookup {
        id: row.try_get("id")?,
        integration_id: row.try_get("integration_id")?,
        name: row.try_get("name")?,
        mapping: row.try_get("mapping")?,
    })
}

pub async fn insert(
    id: Uuid,
    integration_id: Uuid,
    name: &str,
    mapping: &Value,
) -> laravel::Result<ValueLookup> {
    let row = db::query!(
        "INSERT INTO value_lookups (id, integration_id, name, mapping)
         VALUES ({id}, {integration_id}, {name}, {mapping})
         RETURNING id, integration_id, name, mapping"
    )
    .insert_returning()
    .await?
    .expect("INSERT ... RETURNING value_lookups harus mengembalikan satu baris");

    from_row(&row)
}

pub async fn list_by_integration(integration_id: Uuid) -> laravel::Result<Vec<ValueLookup>> {
    let rows = db::query!(
        "SELECT id, integration_id, name, mapping
         FROM value_lookups
         WHERE integration_id = {integration_id}
         ORDER BY name ASC"
    )
    .select()
    .await?;

    rows.iter().map(from_row).collect()
}
