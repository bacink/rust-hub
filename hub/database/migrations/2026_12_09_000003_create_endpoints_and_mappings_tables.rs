use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE integration_endpoints (
    id               uuid PRIMARY KEY,
    integration_id   uuid NOT NULL REFERENCES integrations(id) ON DELETE CASCADE,
    code             text NOT NULL,
    method           text NOT NULL DEFAULT 'GET',
    path             text NOT NULL,
    direction        text NOT NULL CHECK (direction IN ('inbound','outbound')),
    resource         text,
    pagination       jsonb,
    request_schema   jsonb,
    response_schema  jsonb,
    UNIQUE (integration_id, code)
);

CREATE TABLE field_mappings (
    id               uuid PRIMARY KEY,
    endpoint_id      uuid NOT NULL REFERENCES integration_endpoints(id) ON DELETE CASCADE,
    source_path      text NOT NULL,
    target_path      text NOT NULL,
    transform        text,
    is_required      boolean NOT NULL DEFAULT false,
    default_value    text
);

CREATE TABLE value_lookups (
    id               uuid PRIMARY KEY,
    integration_id   uuid NOT NULL REFERENCES integrations(id) ON DELETE CASCADE,
    name             text NOT NULL,
    mapping          jsonb NOT NULL,
    UNIQUE (integration_id, name)
);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
