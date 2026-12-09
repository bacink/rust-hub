use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE webhook_subscriptions (
    id                uuid PRIMARY KEY,
    application_id    uuid NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    event             text NOT NULL,
    target_url        text NOT NULL,
    secret_ciphertext bytea NOT NULL,
    active            boolean NOT NULL DEFAULT true,
    created_at        timestamptz NOT NULL DEFAULT now(),
    UNIQUE (application_id, event, target_url)
);

CREATE TABLE webhook_deliveries (
    id               uuid PRIMARY KEY,
    subscription_id  uuid NOT NULL REFERENCES webhook_subscriptions(id) ON DELETE CASCADE,
    event            text NOT NULL,
    payload          jsonb NOT NULL,
    attempts         int NOT NULL DEFAULT 0,
    response_code    int,
    status           text NOT NULL DEFAULT 'pending'
                     CHECK (status IN ('pending','delivered','failed')),
    next_attempt_at  timestamptz,
    delivered_at     timestamptz,
    created_at       timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON webhook_deliveries (status, next_attempt_at);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
