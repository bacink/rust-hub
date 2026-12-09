//! Model tabel `integration_endpoints` (endpoint sumber/tujuan tiap integrasi).

use laravel::db::{self, Row};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IntegrationEndpoint {
    pub id: Uuid,
    pub integration_id: Uuid,
    pub code: String,
    pub method: String,
    pub path: String,
    pub direction: String,
    pub resource: Option<String>,
    pub pagination: Option<Value>,
    pub request_schema: Option<Value>,
    pub response_schema: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct NewIntegrationEndpoint {
    pub id: Uuid,
    pub integration_id: Uuid,
    pub code: String,
    pub method: String,
    pub path: String,
    pub direction: String,
    pub resource: Option<String>,
    pub pagination: Option<Value>,
    pub request_schema: Option<Value>,
    pub response_schema: Option<Value>,
}

fn from_row(row: &Row) -> laravel::Result<IntegrationEndpoint> {
    Ok(IntegrationEndpoint {
        id: row.try_get("id")?,
        integration_id: row.try_get("integration_id")?,
        code: row.try_get("code")?,
        method: row.try_get("method")?,
        path: row.try_get("path")?,
        direction: row.try_get("direction")?,
        resource: row.try_get("resource")?,
        pagination: row.try_get("pagination")?,
        request_schema: row.try_get("request_schema")?,
        response_schema: row.try_get("response_schema")?,
    })
}

pub async fn insert(input: &NewIntegrationEndpoint) -> laravel::Result<IntegrationEndpoint> {
    let id = input.id;
    let integration_id = input.integration_id;
    let code = &input.code;
    let method = &input.method;
    let path = &input.path;
    let direction = &input.direction;
    let resource = input.resource.as_deref();
    let pagination = &input.pagination;
    let request_schema = &input.request_schema;
    let response_schema = &input.response_schema;

    let row = db::query!(
        "INSERT INTO integration_endpoints
         (id, integration_id, code, method, path, direction, resource, pagination, request_schema, response_schema)
         VALUES ({id}, {integration_id}, {code}, {method}, {path}, {direction}, {resource}, {pagination}, {request_schema}, {response_schema})
         RETURNING id, integration_id, code, method, path, direction, resource, pagination, request_schema, response_schema"
    )
    .insert_returning()
    .await?
    .expect("INSERT ... RETURNING integration_endpoints harus mengembalikan satu baris");

    from_row(&row)
}

pub async fn find_by_code(
    integration_id: Uuid,
    code: &str,
) -> laravel::Result<Option<IntegrationEndpoint>> {
    let row = db::query!(
        "SELECT id, integration_id, code, method, path, direction, resource, pagination, request_schema, response_schema
         FROM integration_endpoints
         WHERE integration_id = {integration_id}
           AND code = {code}"
    )
    .select_one()
    .await?;

    row.as_ref().map(from_row).transpose()
}

pub async fn list_by_integration(
    integration_id: Uuid,
) -> laravel::Result<Vec<IntegrationEndpoint>> {
    let rows = db::query!(
        "SELECT id, integration_id, code, method, path, direction, resource, pagination, request_schema, response_schema
         FROM integration_endpoints
         WHERE integration_id = {integration_id}
         ORDER BY code ASC"
    )
    .select()
    .await?;

    rows.iter().map(from_row).collect()
}
