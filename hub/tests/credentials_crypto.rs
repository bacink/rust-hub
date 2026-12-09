mod common;

use std::collections::BTreeSet;
use std::sync::OnceLock;

use hub::actions::credentials::{
    open_active_credential, retire_transition_credential, rotate_credential, store_credential,
};
use hub::crypto::{CredentialBox, KeyRing};
use hub::models::credential;
use laravel::Application;
use laravel::crypt::{Cipher, Encrypter};
use laravel::db;
use laravel::testing::{InteractsWithDatabase, MakesConsoleRequests};
use serde_json::Value;
use uuid::Uuid;

fn rotation_keys() -> &'static (String, String) {
    static KEYS: OnceLock<(String, String)> = OnceLock::new();
    KEYS.get_or_init(|| {
        (
            Encrypter::generate_key(Cipher::Aes256Gcm),
            Encrypter::generate_key(Cipher::Aes256Gcm),
        )
    })
}

fn rotated_key_app() -> Application {
    let (key_v1, key_v2) = rotation_keys();
    hub::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", common::test_database_url())
        .with_env("APP_KEY", key_v2)
        .with_env("APP_PREVIOUS_KEYS", key_v1)
        .refresh_database()
        .create()
}

async fn insert_test_integration(code: &str) -> laravel::Result<Uuid> {
    let integration_id = Uuid::now_v7();
    db::query!(
        "INSERT INTO integrations (id, adapter_key, code, name, category, auth_type)
         VALUES ({integration_id}, 'sim_asn', {code}, 'SIM-ASN Test', 'directory', 'oauth2_cc')"
    )
    .insert()
    .await?;

    Ok(integration_id)
}

#[laravel::test(app = common::app)]
async fn store_open_metadata_serialization_and_no_plaintext_in_db(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;
    let integration_id = insert_test_integration("sim-asn-crypto-1").await?;
    let crypto_box = CredentialBox::from_config().expect("CredentialBox harus terbentuk");

    let secret = "super-rahasia-sim-asn-123";
    let stored = store_credential(&crypto_box, integration_id, "client_secret", secret, None)
        .await
        .expect("store_credential harus sukses");

    assert_eq!(stored.slot, "client_secret");
    assert_eq!(stored.status, "active");
    assert_eq!(stored.key_version, crypto_box.active_key_version());
    assert!(stored.last_used_at.is_none());

    // Pastikan ciphertext di database bukan plaintext.
    assert!(!stored.ciphertext.windows(secret.len()).any(|w| w == secret.as_bytes()));

    // Pastikan Debug dan serialisasi JSON tidak membocorkan ciphertext maupun plaintext (Bagian E.4 #2).
    let debug_str = format!("{stored:?}");
    assert!(!debug_str.contains(secret));
    assert!(debug_str.contains("[redacted]"));

    let json = serde_json::to_value(&stored)?;
    let obj = json.as_object().expect("Credential harus berserialisasi sebagai objek");
    let keys: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        BTreeSet::from(["slot", "status", "key_version", "rotated_at", "last_used_at"])
    );

    // Dekripsi di memori dan pastikan last_used_at terupdate.
    let opened = open_active_credential(&crypto_box, integration_id, "client_secret")
        .await
        .expect("open_active_credential harus sukses");
    assert_eq!(opened, secret);

    let reloaded = credential::find_by_id(stored.id).await?.unwrap();
    assert!(reloaded.last_used_at.is_some());

    Ok(())
}

#[laravel::test(app = common::app)]
async fn credential_rotation_moves_previous_active_to_transition_and_retires(
    app: Application,
) -> laravel::Result<()> {
    app.seed(hub::seeders::adapters).await;
    let integration_id = insert_test_integration("sim-asn-crypto-2").await?;
    let crypto_box = CredentialBox::from_config().expect("CredentialBox harus terbentuk");

    let v1 = store_credential(
        &crypto_box,
        integration_id,
        "client_secret",
        "secret-v1",
        None,
    )
    .await
    .unwrap();
    let v2 = rotate_credential(
        &crypto_box,
        integration_id,
        "client_secret",
        "secret-v2",
        None,
    )
    .await
    .unwrap();

    assert_eq!(v2.status, "active");
    assert!(v2.rotated_at.is_some());

    let v1_after = credential::find_by_id(v1.id).await?.unwrap();
    assert_eq!(v1_after.status, "transition");

    let opened = open_active_credential(&crypto_box, integration_id, "client_secret")
        .await
        .unwrap();
    assert_eq!(opened, "secret-v2");

    // Rotasi lagi untuk memastikan constraint UNIQUE (integration_id, slot, status) tetap aman.
    let v3 = rotate_credential(
        &crypto_box,
        integration_id,
        "client_secret",
        "secret-v3",
        None,
    )
    .await
    .unwrap();
    assert_eq!(v3.status, "active");

    let v2_after = credential::find_by_id(v2.id).await?.unwrap();
    assert_eq!(v2_after.status, "transition");

    let retired_count = retire_transition_credential(integration_id, "client_secret")
        .await
        .unwrap();
    assert_eq!(retired_count, 1);

    let v2_retired = credential::find_by_id(v2.id).await?.unwrap();
    assert_eq!(v2_retired.status, "retired");

    let opened_v3 = open_active_credential(&crypto_box, integration_id, "client_secret")
        .await
        .unwrap();
    assert_eq!(opened_v3, "secret-v3");

    Ok(())
}

#[laravel::test(app = rotated_key_app)]
async fn key_rotation_and_reencrypt_console_command(app: Application) -> laravel::Result<()> {
    let (key_v1, key_v2) = rotation_keys();
    app.seed(hub::seeders::adapters).await;
    let integration_id = insert_test_integration("sim-asn-reencrypt").await?;

    let secret = "rahasia-rotasi-kunci-999";
    let box_v1 = CredentialBox::from_key_ring(KeyRing::from_keys(key_v1, &[]).unwrap());
    let v1_version = box_v1.active_key_version().to_owned();

    // Simpan kredensial terenkripsi memakai kunci lama (v1).
    let stored = store_credential(&box_v1, integration_id, "client_secret", secret, None)
        .await
        .unwrap();
    assert_eq!(stored.key_version, v1_version);

    // Aplikasi memakai key_v2 + APP_PREVIOUS_KEYS=[key_v1], harus bisa membaca baris v1.
    let box_config = CredentialBox::from_config().unwrap();
    let v2_version = box_config.active_key_version().to_owned();
    assert_ne!(v1_version, v2_version);
    assert_eq!(
        open_active_credential(&box_config, integration_id, "client_secret")
            .await
            .unwrap(),
        secret
    );

    // 1. Dry-run: memverifikasi dekripsi tanpa mengubah DB dan tanpa membocorkan rahasia.
    app.command("credentials:reencrypt --dry-run")
        .await
        .assert_successful()
        .assert_error_output_contains(&v2_version)
        .assert_error_output_missing(secret)
        .assert_error_output_missing(key_v1)
        .assert_error_output_missing(key_v2)
        .assert_output_missing(secret)
        .assert_output_missing(key_v1)
        .assert_output_missing(key_v2);

    let after_dry_run = credential::find_by_id(stored.id).await?.unwrap();
    assert_eq!(after_dry_run.key_version, v1_version);

    // 2. Reencrypt aktual: menulis ulang ciphertext dengan kunci aktif (v2).
    app.command("credentials:reencrypt")
        .await
        .assert_successful()
        .assert_error_output_contains(&v2_version)
        .assert_error_output_missing(secret)
        .assert_error_output_missing(key_v1)
        .assert_error_output_missing(key_v2)
        .assert_output_missing(secret)
        .assert_output_missing(key_v1)
        .assert_output_missing(key_v2);

    let after_reencrypt = credential::find_by_id(stored.id).await?.unwrap();
    assert_eq!(after_reencrypt.key_version, v2_version);
    assert!(after_reencrypt.rotated_at.is_some());

    // Pastikan CredentialBox dengan HANYA key_v2 (tanpa key_v1) dapat mendekripsi baris yang sudah di-reencrypt.
    let box_v2_only = CredentialBox::from_key_ring(KeyRing::from_keys(key_v2, &[]).unwrap());
    assert_eq!(
        box_v2_only.open(&after_reencrypt.as_sealed()).unwrap(),
        secret
    );

    // 3. Jalankan ulang (idempoten): 0 baris diperbarui.
    app.command("credentials:reencrypt")
        .await
        .assert_successful()
        .assert_error_output_contains("0 dari 0 kredensial");

    // Pastikan juga serialisasi JSON baris akhir hanya memuat field non-rahasia.
    let json = serde_json::to_value(&after_reencrypt)?;
    assert_eq!(json["key_version"], Value::String(v2_version));

    Ok(())
}
