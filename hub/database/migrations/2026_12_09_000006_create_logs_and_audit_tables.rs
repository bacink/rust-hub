use laravel::db::Transaction;

// TODO(O-05): kebijakan retensi integration_logs belum diputuskan BKPSDM + Diskominfo
const SQL: &str = r#"
CREATE TABLE integration_logs (
    id              bigserial PRIMARY KEY,
    application_id  uuid,
    integration_id  uuid,
    correlation_id  text,
    phase           text NOT NULL,
    request_meta    jsonb,
    response_meta   jsonb,
    duration_ms     int,
    status          text NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON integration_logs (application_id, created_at DESC);
CREATE INDEX ON integration_logs (integration_id, created_at DESC);

CREATE TABLE audit_events (
    id              bigserial PRIMARY KEY,
    actor_type      text NOT NULL,
    actor_id        text,
    action          text NOT NULL,
    target_type     text NOT NULL,
    target_id       text NOT NULL,
    changes         jsonb,
    ip              inet,
    correlation_id  text,
    created_at      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON audit_events (target_type, target_id, created_at DESC);
CREATE INDEX ON audit_events (actor_type, actor_id, created_at DESC);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
