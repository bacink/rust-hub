use laravel::db::Transaction;

const SQL: &str = r#"
-- Identitas datang dari SSO SIM-ASN; hanya akun break-glass yang punya password (ADR-012).
CREATE TABLE hub_admins (
    id              uuid PRIMARY KEY,
    sim_asn_user_id text UNIQUE,
    email           text,
    display_name    text NOT NULL,
    role            text NOT NULL
                    CHECK (role IN ('hub_admin','hub_operator','hub_auditor')),
    status          text NOT NULL DEFAULT 'active'
                    CHECK (status IN ('active','suspended')),
    password_hash   text,
    is_break_glass  boolean NOT NULL DEFAULT false,
    last_login_at   timestamptz,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CHECK (
        (is_break_glass AND sim_asn_user_id IS NULL AND password_hash IS NOT NULL)
        OR (NOT is_break_glass AND sim_asn_user_id IS NOT NULL AND password_hash IS NULL)
    )
);
CREATE INDEX ON hub_admins (role, status);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
