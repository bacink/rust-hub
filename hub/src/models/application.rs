//! Model tabel `applications` (registri aplikasi konsumen HUB).

use laravel::db::{self, Row};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApplicationRecord {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub owner_unit: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

fn from_row(row: &Row) -> laravel::Result<ApplicationRecord> {
    Ok(ApplicationRecord {
        id: row.try_get("id")?,
        code: row.try_get("code")?,
        name: row.try_get("name")?,
        owner_unit: row.try_get("owner_unit")?,
        description: row.try_get("description")?,
        status: row.try_get("status")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

pub async fn insert(
    id: Uuid,
    code: &str,
    name: &str,
    owner_unit: &str,
    description: Option<&str>,
) -> laravel::Result<ApplicationRecord> {
    let row = db::query!(
        "INSERT INTO applications (id, code, name, owner_unit, description)
         VALUES ({id}, {code}, {name}, {owner_unit}, {description})
         RETURNING id, code, name, owner_unit, description, status, created_at, updated_at"
    )
    .insert_returning()
    .await?
    .expect("INSERT ... RETURNING applications harus mengembalikan satu baris");

    from_row(&row)
}

pub async fn find_by_id(id: Uuid) -> laravel::Result<Option<ApplicationRecord>> {
    let row = db::query!(
        "SELECT id, code, name, owner_unit, description, status, created_at, updated_at
         FROM applications
         WHERE id = {id}"
    )
    .select_one()
    .await?;

    row.as_ref().map(from_row).transpose()
}

pub async fn find_by_code(code: &str) -> laravel::Result<Option<ApplicationRecord>> {
    let row = db::query!(
        "SELECT id, code, name, owner_unit, description, status, created_at, updated_at
         FROM applications
         WHERE code = {code}"
    )
    .select_one()
    .await?;

    row.as_ref().map(from_row).transpose()
}

pub async fn list_all() -> laravel::Result<Vec<ApplicationRecord>> {
    let rows = db::query!(
        "SELECT id, code, name, owner_unit, description, status, created_at, updated_at
         FROM applications
         ORDER BY created_at ASC"
    )
    .select()
    .await?;

    rows.iter().map(from_row).collect()
}

pub async fn update_status(id: Uuid, status: &str) -> laravel::Result<Option<ApplicationRecord>> {
    let row = db::query!(
        "UPDATE applications
         SET status = {status}, updated_at = now()
         WHERE id = {id}
         RETURNING id, code, name, owner_unit, description, status, created_at, updated_at"
    )
    .update_returning()
    .await?;

    row.as_ref().map(from_row).transpose()
}
