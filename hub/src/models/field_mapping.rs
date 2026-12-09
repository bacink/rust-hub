//! Model tabel `field_mappings` (pemetaan field per endpoint).

use laravel::db::{self, Row};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FieldMapping {
    pub id: Uuid,
    pub endpoint_id: Uuid,
    pub source_path: String,
    pub target_path: String,
    pub transform: Option<String>,
    pub is_required: bool,
    pub default_value: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewFieldMapping {
    pub id: Uuid,
    pub endpoint_id: Uuid,
    pub source_path: String,
    pub target_path: String,
    pub transform: Option<String>,
    pub is_required: bool,
    pub default_value: Option<String>,
}

fn from_row(row: &Row) -> laravel::Result<FieldMapping> {
    Ok(FieldMapping {
        id: row.try_get("id")?,
        endpoint_id: row.try_get("endpoint_id")?,
        source_path: row.try_get("source_path")?,
        target_path: row.try_get("target_path")?,
        transform: row.try_get("transform")?,
        is_required: row.try_get("is_required")?,
        default_value: row.try_get("default_value")?,
    })
}

pub async fn insert(input: &NewFieldMapping) -> laravel::Result<FieldMapping> {
    let id = input.id;
    let endpoint_id = input.endpoint_id;
    let source_path = &input.source_path;
    let target_path = &input.target_path;
    let transform = input.transform.as_deref();
    let is_required = input.is_required;
    let default_value = input.default_value.as_deref();

    let row = db::query!(
        "INSERT INTO field_mappings
         (id, endpoint_id, source_path, target_path, transform, is_required, default_value)
         VALUES ({id}, {endpoint_id}, {source_path}, {target_path}, {transform}, {is_required}, {default_value})
         RETURNING id, endpoint_id, source_path, target_path, transform, is_required, default_value"
    )
    .insert_returning()
    .await?
    .expect("INSERT ... RETURNING field_mappings harus mengembalikan satu baris");

    from_row(&row)
}

pub async fn list_by_endpoint(endpoint_id: Uuid) -> laravel::Result<Vec<FieldMapping>> {
    let rows = db::query!(
        "SELECT id, endpoint_id, source_path, target_path, transform, is_required, default_value
         FROM field_mappings
         WHERE endpoint_id = {endpoint_id}
         ORDER BY id ASC"
    )
    .select()
    .await?;

    rows.iter().map(from_row).collect()
}
