use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE sync_jobs (
    id              uuid PRIMARY KEY,
    integration_id  uuid NOT NULL REFERENCES integrations(id) ON DELETE CASCADE,
    endpoint_code   text NOT NULL,
    direction       text NOT NULL,
    status          text NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','running','succeeded','partial','failed','cancelled')),
    priority        int NOT NULL DEFAULT 0,
    idempotency_key text,
    requested_by    uuid REFERENCES applications(id),
    params          jsonb NOT NULL DEFAULT '{}',
    attempt         int NOT NULL DEFAULT 0,
    counts          jsonb NOT NULL DEFAULT '{}',
    cursor          jsonb,
    started_at      timestamptz,
    finished_at     timestamptz,
    error_code      text,
    error_message   text,
    created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON sync_jobs (integration_id, created_at DESC);
CREATE UNIQUE INDEX sync_jobs_idempotency
    ON sync_jobs (integration_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;

CREATE TABLE sync_job_items (
    id              bigserial PRIMARY KEY,
    sync_job_id     uuid NOT NULL REFERENCES sync_jobs(id) ON DELETE CASCADE,
    external_id     text NOT NULL,
    status          text NOT NULL CHECK (status IN ('created','updated','skipped','failed')),
    error_message   text
);
CREATE INDEX ON sync_job_items (sync_job_id, status);

-- Cache transit resource kanonis. BUKAN sistem pencatatan.
CREATE TABLE resource_records (
    id                uuid PRIMARY KEY,
    integration_id    uuid NOT NULL REFERENCES integrations(id) ON DELETE CASCADE,
    resource          text NOT NULL,
    external_id       text NOT NULL,
    payload           jsonb NOT NULL,
    checksum          text NOT NULL,
    source_updated_at timestamptz,
    synced_at         timestamptz NOT NULL DEFAULT now(),
    expires_at        timestamptz,
    UNIQUE (integration_id, resource, external_id)
);
CREATE INDEX ON resource_records (resource, external_id);
CREATE INDEX ON resource_records (integration_id, synced_at DESC);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
