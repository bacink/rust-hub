use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE applications (
    id              uuid PRIMARY KEY,
    code            text NOT NULL UNIQUE,
    name            text NOT NULL,
    owner_unit      text NOT NULL,
    description     text,
    status          text NOT NULL DEFAULT 'active'
                    CHECK (status IN ('active','suspended','archived')),
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE application_credentials (
    id              uuid PRIMARY KEY,
    application_id  uuid NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    name            text NOT NULL,
    client_id       text NOT NULL UNIQUE,
    secret_hash     text NOT NULL,
    scopes          jsonb NOT NULL DEFAULT '[]',
    token_version   int  NOT NULL DEFAULT 1,
    expires_at      timestamptz,
    revoked_at      timestamptz,
    last_used_at    timestamptz,
    created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON application_credentials (application_id, revoked_at);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
