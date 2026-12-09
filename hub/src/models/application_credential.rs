//! Model tabel `application_credentials` (identitas mesin & pencabutan token).

use std::fmt;

use laravel::db::{self, Json, Row};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Serialize)]
pub struct ApplicationCredentialRecord {
    pub id: Uuid,
    pub application_id: Uuid,
    pub name: String,
    pub client_id: String,
    #[serde(skip_serializing)]
    pub secret_hash: String,
    pub scopes: Vec<String>,
    pub token_version: i32,
    pub expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl fmt::Debug for ApplicationCredentialRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApplicationCredentialRecord")
            .field("id", &self.id)
            .field("application_id", &self.application_id)
            .field("name", &self.name)
            .field("client_id", &self.client_id)
            .field("secret_hash", &"[redacted]")
            .field("scopes", &self.scopes)
            .field("token_version", &self.token_version)
            .field("expires_at", &self.expires_at)
            .field("revoked_at", &self.revoked_at)
            .field("last_used_at", &self.last_used_at)
            .field("created_at", &self.created_at)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct CredentialWithApplication {
    pub credential: ApplicationCredentialRecord,
    pub application_code: String,
    pub application_name: String,
    pub application_status: String,
}

fn from_row(row: &Row) -> laravel::Result<ApplicationCredentialRecord> {
    let scopes_value: Value = row.try_get("scopes")?;
    let scopes: Vec<String> = serde_json::from_value(scopes_value)?;

    Ok(ApplicationCredentialRecord {
        id: row.try_get("id")?,
        application_id: row.try_get("application_id")?,
        name: row.try_get("name")?,
        client_id: row.try_get("client_id")?,
        secret_hash: row.try_get("secret_hash")?,
        scopes,
        token_version: row.try_get("token_version")?,
        expires_at: row.try_get("expires_at")?,
        revoked_at: row.try_get("revoked_at")?,
        last_used_at: row.try_get("last_used_at")?,
        created_at: row.try_get("created_at")?,
    })
}

fn with_app_from_row(row: &Row) -> laravel::Result<CredentialWithApplication> {
    Ok(CredentialWithApplication {
        credential: from_row(row)?,
        application_code: row.try_get("application_code")?,
        application_name: row.try_get("application_name")?,
        application_status: row.try_get("application_status")?,
    })
}

pub async fn insert(
    id: Uuid,
    application_id: Uuid,
    name: &str,
    client_id: &str,
    secret_hash: &str,
    scopes: &[String],
    expires_at: Option<Timestamp>,
) -> laravel::Result<ApplicationCredentialRecord> {
    let scopes_json = Json(scopes);
    let row = db::query!(
        "INSERT INTO application_credentials
         (id, application_id, name, client_id, secret_hash, scopes, expires_at)
         VALUES ({id}, {application_id}, {name}, {client_id}, {secret_hash}, {scopes_json}, {expires_at})
         RETURNING id, application_id, name, client_id, secret_hash, scopes, token_version, expires_at, revoked_at, last_used_at, created_at"
    )
    .insert_returning()
    .await?
    .expect("INSERT ... RETURNING application_credentials harus mengembalikan satu baris");

    from_row(&row)
}

pub async fn find_with_application_by_client_id(
    client_id: &str,
) -> laravel::Result<Option<CredentialWithApplication>> {
    let row = db::query!(
        "SELECT
             c.id, c.application_id, c.name, c.client_id, c.secret_hash, c.scopes,
             c.token_version, c.expires_at, c.revoked_at, c.last_used_at, c.created_at,
             a.code AS application_code,
             a.name AS application_name,
             a.status AS application_status
         FROM application_credentials c
         INNER JOIN applications a ON a.id = c.application_id
         WHERE c.client_id = {client_id}"
    )
    .select_one()
    .await?;

    row.as_ref().map(with_app_from_row).transpose()
}

pub async fn find_with_application_by_id(
    id: Uuid,
) -> laravel::Result<Option<CredentialWithApplication>> {
    let row = db::query!(
        "SELECT
             c.id, c.application_id, c.name, c.client_id, c.secret_hash, c.scopes,
             c.token_version, c.expires_at, c.revoked_at, c.last_used_at, c.created_at,
             a.code AS application_code,
             a.name AS application_name,
             a.status AS application_status
         FROM application_credentials c
         INNER JOIN applications a ON a.id = c.application_id
         WHERE c.id = {id}"
    )
    .select_one()
    .await?;

    row.as_ref().map(with_app_from_row).transpose()
}

pub async fn list_by_application_id(
    application_id: Uuid,
) -> laravel::Result<Vec<ApplicationCredentialRecord>> {
    let rows = db::query!(
        "SELECT id, application_id, name, client_id, secret_hash, scopes, token_version, expires_at, revoked_at, last_used_at, created_at
         FROM application_credentials
         WHERE application_id = {application_id}
         ORDER BY created_at ASC"
    )
    .select()
    .await?;

    rows.iter().map(from_row).collect()
}

pub async fn revoke(id: Uuid) -> laravel::Result<Option<ApplicationCredentialRecord>> {
    let row = db::query!(
        "UPDATE application_credentials
         SET revoked_at = COALESCE(revoked_at, now()),
             token_version = token_version + 1
         WHERE id = {id}
         RETURNING id, application_id, name, client_id, secret_hash, scopes, token_version, expires_at, revoked_at, last_used_at, created_at"
    )
    .update_returning()
    .await?;

    row.as_ref().map(from_row).transpose()
}

pub async fn update_scopes(
    id: Uuid,
    scopes: &[String],
) -> laravel::Result<Option<ApplicationCredentialRecord>> {
    let scopes_json = Json(scopes);
    let row = db::query!(
        "UPDATE application_credentials
         SET scopes = {scopes_json},
             token_version = token_version + 1
         WHERE id = {id}
         RETURNING id, application_id, name, client_id, secret_hash, scopes, token_version, expires_at, revoked_at, last_used_at, created_at"
    )
    .update_returning()
    .await?;

    row.as_ref().map(from_row).transpose()
}

pub async fn touch_last_used(id: Uuid) -> laravel::Result<()> {
    db::query!(
        "UPDATE application_credentials
         SET last_used_at = now()
         WHERE id = {id}"
    )
    .update()
    .await?;

    Ok(())
}

pub async fn touch_last_used_if_stale(id: Uuid) -> laravel::Result<()> {
    db::query!(
        "UPDATE application_credentials
         SET last_used_at = now()
         WHERE id = {id}
           AND (last_used_at IS NULL OR last_used_at < now() - interval '60 seconds')"
    )
    .update()
    .await?;

    Ok(())
}
