//! Model tabel `adapters` (katalog jenis adapter generik dan custom).

use laravel::db::{self, Row};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdapterRecord {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub version: String,
    pub config_schema: Value,
    pub description: Option<String>,
}

fn from_row(row: &Row) -> laravel::Result<AdapterRecord> {
    Ok(AdapterRecord {
        key: row.try_get("key")?,
        name: row.try_get("name")?,
        kind: row.try_get("kind")?,
        version: row.try_get("version")?,
        config_schema: row.try_get("config_schema")?,
        description: row.try_get("description")?,
    })
}

pub async fn find_by_key(key: &str) -> laravel::Result<Option<AdapterRecord>> {
    let row = db::query!(
        "SELECT key, name, kind, version, config_schema, description
         FROM adapters
         WHERE key = {key}"
    )
    .select_one()
    .await?;

    row.as_ref().map(from_row).transpose()
}

pub async fn list_all() -> laravel::Result<Vec<AdapterRecord>> {
    let rows = db::query!(
        "SELECT key, name, kind, version, config_schema, description
         FROM adapters
         ORDER BY key ASC"
    )
    .select()
    .await?;

    rows.iter().map(from_row).collect()
}
