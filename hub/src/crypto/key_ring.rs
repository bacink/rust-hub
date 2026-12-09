//! Key ring AES-256-GCM berbasis `APP_KEY` dan `APP_PREVIOUS_KEYS` (ADR-010).

use std::fmt;

use laravel::config::{Env, app::App};
use laravel::crypt::{Cipher, Encrypter};
use sha2::{Digest as _, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptError {
    KeyConfig(String),
    EncryptFailed,
    DecryptFailed,
}

impl fmt::Display for CryptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyConfig(msg) => write!(f, "konfigurasi kunci enkripsi tidak valid: {msg}"),
            Self::EncryptFailed => f.write_str("gagal mengenkripsi kredensial"),
            Self::DecryptFailed => f.write_str("gagal mendekripsi kredensial"),
        }
    }
}

impl std::error::Error for CryptError {}

/// Hitung `key_version` = 8 karakter hex pertama dari `SHA-256(raw_key)` (Bagian E.1).
#[must_use]
pub fn key_version_of(raw_key: &[u8]) -> String {
    let digest = Sha256::digest(raw_key);
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        digest[0], digest[1], digest[2], digest[3]
    )
}

#[derive(Clone)]
pub struct KeyRing {
    enc: Encrypter,
    active_version: String,
}

impl fmt::Debug for KeyRing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeyRing")
            .field("cipher", &self.enc.cipher())
            .field("active_version", &self.active_version)
            .field("key_count", &self.enc.keys().count())
            .finish()
    }
}

impl KeyRing {
    /// Bangun key ring dari konfigurasi aplikasi aktif (`APP_KEY` + `APP_PREVIOUS_KEYS`),
    /// selalu memaksa `Cipher::Aes256Gcm` sesuai ADR-010.
    pub fn from_config() -> Result<Self, CryptError> {
        let mut app = laravel::config().app.clone();
        app.cipher = Cipher::Aes256Gcm;
        Self::from_app_config(&app)
    }

    /// Bangun key ring dari kunci eksplisit (berguna untuk uji rotasi kunci).
    pub fn from_keys(active_key: &str, previous_keys: &[String]) -> Result<Self, CryptError> {
        let mut app = App::from_env(&Env::from_iter([
            ("APP_KEY", active_key),
            ("APP_CIPHER", "aes-256-gcm"),
        ]));
        app.previous_keys = previous_keys.to_vec();
        app.cipher = Cipher::Aes256Gcm;
        Self::from_app_config(&app)
    }

    fn from_app_config(app: &App) -> Result<Self, CryptError> {
        let enc = Encrypter::from_config(app)
            .map_err(|err| CryptError::KeyConfig(err.to_string()))?;
        let active_version = key_version_of(enc.key());
        Ok(Self {
            enc,
            active_version,
        })
    }

    #[must_use]
    pub fn active_key_version(&self) -> &str {
        &self.active_version
    }

    #[must_use]
    pub fn key_versions(&self) -> Vec<String> {
        self.enc.keys().map(key_version_of).collect()
    }

    pub(crate) const fn encrypter(&self) -> &Encrypter {
        &self.enc
    }
}
