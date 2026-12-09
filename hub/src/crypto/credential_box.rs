//! `CredentialBox` untuk enkripsi/dekripsi kredensial integrasi (Bagian E.3).

use std::fmt;

pub use super::key_ring::CryptError;
use super::key_ring::KeyRing;

#[derive(Clone, PartialEq, Eq)]
pub struct Sealed {
    pub ciphertext: Vec<u8>,
    pub key_version: String,
}

impl fmt::Debug for Sealed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sealed")
            .field("key_version", &self.key_version)
            .field("ciphertext_len", &self.ciphertext.len())
            .finish()
    }
}

#[derive(Clone)]
pub struct CredentialBox {
    ring: KeyRing,
}

impl fmt::Debug for CredentialBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CredentialBox")
            .field("ring", &self.ring)
            .finish()
    }
}

impl CredentialBox {
    /// Bangun `CredentialBox` dari `APP_KEY` dan `APP_PREVIOUS_KEYS` aplikasi.
    pub fn from_config() -> Result<Self, CryptError> {
        Ok(Self {
            ring: KeyRing::from_config()?,
        })
    }

    #[must_use]
    pub const fn from_key_ring(ring: KeyRing) -> Self {
        Self { ring }
    }

    #[must_use]
    pub fn active_key_version(&self) -> &str {
        self.ring.active_key_version()
    }

    #[must_use]
    pub fn needs_reencrypt(&self, key_version: &str) -> bool {
        self.active_key_version() != key_version
    }

    /// Enkripsi nilai rahasia menggunakan kunci aktif (AES-256-GCM, nonce acak per panggilan).
    /// Tidak pernah menulis plaintext ke log.
    pub fn seal(&self, plaintext: &str) -> Result<Sealed, CryptError> {
        let payload = self
            .ring
            .encrypter()
            .encrypt_string(plaintext)
            .map_err(|_| CryptError::EncryptFailed)?;

        Ok(Sealed {
            ciphertext: payload.into_bytes(),
            key_version: self.ring.active_key_version().to_owned(),
        })
    }

    /// Dekripsi ciphertext kredensial memakai key ring.
    /// Hanya dipanggil di memori selama pemanggilan adapter/rotasi, tidak pernah dari handler HTTP.
    pub fn open(&self, sealed: &Sealed) -> Result<String, CryptError> {
        let payload =
            std::str::from_utf8(&sealed.ciphertext).map_err(|_| CryptError::DecryptFailed)?;
        self.ring
            .encrypter()
            .decrypt_string(payload)
            .map_err(|_| CryptError::DecryptFailed)
    }
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use laravel::crypt::{Cipher, Encrypter};
    use serde::{Deserialize, Serialize};

    use super::*;

    #[derive(Serialize, Deserialize)]
    struct EncrypterPayload {
        iv: String,
        value: String,
        mac: String,
        tag: String,
    }

    #[test]
    fn seal_and_open_round_trip() {
        let key = Encrypter::generate_key(Cipher::Aes256Gcm);
        let ring = KeyRing::from_keys(&key, &[]).expect("key ring harus valid");
        let cbox = CredentialBox::from_key_ring(ring);

        let sealed = cbox.seal("sim-asn-secret-123").expect("seal harus sukses");
        assert_eq!(sealed.key_version.len(), 8);
        assert!(
            sealed
                .key_version
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        );

        let opened = cbox.open(&sealed).expect("open harus sukses");
        assert_eq!(opened, "sim-asn-secret-123");
    }

    #[test]
    fn two_seals_of_same_plaintext_produce_different_ciphertext() {
        let key = Encrypter::generate_key(Cipher::Aes256Gcm);
        let cbox = CredentialBox::from_key_ring(KeyRing::from_keys(&key, &[]).unwrap());

        let first = cbox.seal("rahasia-sama").unwrap();
        let second = cbox.seal("rahasia-sama").unwrap();

        assert_eq!(first.key_version, second.key_version);
        assert_ne!(first.ciphertext, second.ciphertext);
        assert_eq!(cbox.open(&first).unwrap(), "rahasia-sama");
        assert_eq!(cbox.open(&second).unwrap(), "rahasia-sama");
    }

    #[test]
    fn single_bit_flip_in_gcm_ciphertext_or_tag_fails_open() {
        let key = Encrypter::generate_key(Cipher::Aes256Gcm);
        let cbox = CredentialBox::from_key_ring(KeyRing::from_keys(&key, &[]).unwrap());
        let sealed = cbox.seal("integritas-gcm-wajib").unwrap();

        let outer_json = STANDARD.decode(&sealed.ciphertext).unwrap();
        let mut payload: EncrypterPayload = serde_json::from_slice(&outer_json).unwrap();

        // 1. Flip 1 bit pada ciphertext GCM (`value`)
        let mut raw_value = STANDARD.decode(&payload.value).unwrap();
        raw_value[0] ^= 0x01;
        let mut tampered_value = EncrypterPayload {
            iv: payload.iv.clone(),
            value: STANDARD.encode(raw_value),
            mac: payload.mac.clone(),
            tag: payload.tag.clone(),
        };
        let bad_value_bytes = STANDARD
            .encode(serde_json::to_vec(&tampered_value).unwrap())
            .into_bytes();
        assert_eq!(
            cbox.open(&Sealed {
                ciphertext: bad_value_bytes,
                key_version: sealed.key_version.clone(),
            })
            .unwrap_err(),
            CryptError::DecryptFailed
        );

        // 2. Flip 1 bit pada tag GCM (`tag`)
        let mut raw_tag = STANDARD.decode(&payload.tag).unwrap();
        raw_tag[0] ^= 0x01;
        payload.tag = STANDARD.encode(raw_tag);
        tampered_value.value = STANDARD.encode(
            STANDARD
                .decode(
                    serde_json::from_slice::<EncrypterPayload>(&outer_json)
                        .unwrap()
                        .value,
                )
                .unwrap(),
        );
        tampered_value.tag = payload.tag;
        let bad_tag_bytes = STANDARD
            .encode(serde_json::to_vec(&tampered_value).unwrap())
            .into_bytes();
        assert_eq!(
            cbox.open(&Sealed {
                ciphertext: bad_tag_bytes,
                key_version: sealed.key_version.clone(),
            })
            .unwrap_err(),
            CryptError::DecryptFailed
        );

        // 3. Flip 1 byte langsung pada payload terenkode
        let mut flipped = sealed.ciphertext.clone();
        flipped[10] ^= 0x01;
        assert_eq!(
            cbox.open(&Sealed {
                ciphertext: flipped,
                key_version: sealed.key_version,
            })
            .unwrap_err(),
            CryptError::DecryptFailed
        );
    }

    #[test]
    fn previous_key_in_key_ring_decrypts_until_removed() {
        let key_v1 = Encrypter::generate_key(Cipher::Aes256Gcm);
        let key_v2 = Encrypter::generate_key(Cipher::Aes256Gcm);

        let box_v1 = CredentialBox::from_key_ring(KeyRing::from_keys(&key_v1, &[]).unwrap());
        let sealed_v1 = box_v1.seal("kredensial-rotasi").unwrap();

        let box_v2_with_prev = CredentialBox::from_key_ring(
            KeyRing::from_keys(&key_v2, std::slice::from_ref(&key_v1)).unwrap(),
        );
        assert_ne!(
            box_v2_with_prev.active_key_version(),
            sealed_v1.key_version
        );
        assert!(box_v2_with_prev.needs_reencrypt(&sealed_v1.key_version));
        assert_eq!(
            box_v2_with_prev.open(&sealed_v1).unwrap(),
            "kredensial-rotasi"
        );

        let sealed_v2 = box_v2_with_prev.seal("kredensial-rotasi").unwrap();
        assert_eq!(
            sealed_v2.key_version,
            box_v2_with_prev.active_key_version()
        );
        assert!(!box_v2_with_prev.needs_reencrypt(&sealed_v2.key_version));

        let box_v2_only = CredentialBox::from_key_ring(KeyRing::from_keys(&key_v2, &[]).unwrap());
        assert_eq!(
            box_v2_only.open(&sealed_v1).unwrap_err(),
            CryptError::DecryptFailed
        );
        assert_eq!(box_v2_only.open(&sealed_v2).unwrap(), "kredensial-rotasi");
    }

    #[test]
    fn debug_formatting_never_leaks_secrets() {
        let key = Encrypter::generate_key(Cipher::Aes256Gcm);
        let cbox = CredentialBox::from_key_ring(KeyRing::from_keys(&key, &[]).unwrap());
        let secret = "rahasia-sangat-rahasia-xyz";
        let sealed = cbox.seal(secret).unwrap();

        let box_dbg = format!("{cbox:?}");
        let sealed_dbg = format!("{sealed:?}");

        assert!(!box_dbg.contains(&key));
        assert!(!box_dbg.contains(secret));
        assert!(!sealed_dbg.contains(secret));
        assert!(sealed_dbg.contains(&sealed.key_version));
    }
}
