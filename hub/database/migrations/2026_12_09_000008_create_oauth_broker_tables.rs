use laravel::db::Transaction;

const SQL: &str = r#"
-- Identity broker untuk login pengguna aplikasi (ADR-014).
CREATE TABLE oauth_users (
    id                   uuid PRIMARY KEY,
    sim_asn_user_id      text NOT NULL UNIQUE,
    email                text,
    given_name           text,
    family_name          text,
    display_name         text NOT NULL,
    employee_external_id text,
    status               text NOT NULL DEFAULT 'active'
                         CHECK (status IN ('active','suspended')),
    last_login_at        timestamptz,
    created_at           timestamptz NOT NULL DEFAULT now(),
    updated_at           timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON oauth_users (employee_external_id);

CREATE TABLE oauth_authorization_codes (
    id                    uuid PRIMARY KEY,
    application_id        uuid NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    user_id               uuid NOT NULL REFERENCES oauth_users(id) ON DELETE CASCADE,
    code_hash             text NOT NULL UNIQUE,
    redirect_uri          text NOT NULL,
    scopes                text[] NOT NULL DEFAULT '{}',
    code_challenge        text,
    code_challenge_method text CHECK (code_challenge_method IN ('S256','plain')),
    expires_at            timestamptz NOT NULL,
    used_at               timestamptz,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CHECK ((code_challenge IS NULL) = (code_challenge_method IS NULL))
);
CREATE INDEX ON oauth_authorization_codes (application_id, expires_at);

CREATE TABLE oauth_refresh_tokens (
    id          bigserial PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES oauth_users(id) ON DELETE CASCADE,
    token_hash  text NOT NULL UNIQUE,
    expires_at  timestamptz NOT NULL,
    revoked_at  timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON oauth_refresh_tokens (user_id, expires_at);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
