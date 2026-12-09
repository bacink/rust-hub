//! Token JWT HS256 untuk autentikasi aplikasi konsumen (`typ = "app"`).

use std::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

/// Masa berlaku token aplikasi dalam detik (Bagian J.3).
pub const APP_TOKEN_TTL_SECS: i64 = 3600;

const JWT_DOMAIN_PREFIX: &[u8] = b"bkpsdm-hub:jwt:v1:";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppTokenClaims {
    pub typ: String,
    pub sub: String,
    pub app_id: Uuid,
    pub app_code: String,
    pub cred_id: Uuid,
    pub scope: String,
    pub token_version: i32,
    pub iat: i64,
    pub exp: i64,
}

impl AppTokenClaims {
    /// Daftar scope yang ada di token.
    #[must_use]
    pub fn scopes(&self) -> Vec<String> {
        self.scope
            .split_ascii_whitespace()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// Periksa apakah token memiliki `required` (atau wildcard `*`).
    #[must_use]
    pub fn has_scope(&self, required: &str) -> bool {
        self.scope
            .split_ascii_whitespace()
            .any(|s| s == required || s == "*")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JwtError {
    Config(String),
    Malformed,
    UnsupportedAlgorithm,
    InvalidSignature,
    Expired,
    WrongType,
}

impl fmt::Display for JwtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg) => write!(f, "konfigurasi kunci JWT tidak valid: {msg}"),
            Self::Malformed => f.write_str("format token JWT tidak valid"),
            Self::UnsupportedAlgorithm => f.write_str("algoritma JWT tidak didukung"),
            Self::InvalidSignature => f.write_str("tanda tangan JWT tidak valid"),
            Self::Expired => f.write_str("token JWT telah kedaluwarsa"),
            Self::WrongType => f.write_str("tipe token JWT tidak sesuai"),
        }
    }
}

impl std::error::Error for JwtError {}

#[derive(Serialize, Deserialize)]
struct JwtHeader {
    alg: String,
    #[serde(default)]
    typ: Option<String>,
}

type HmacSha256 = Hmac<Sha256>;

fn derive_key(raw: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(JWT_DOMAIN_PREFIX);
    hasher.update(raw);
    hasher.finalize().into()
}

fn signing_keys() -> Result<Vec<[u8; 32]>, JwtError> {
    if let Ok(secret) = std::env::var("APP_JWT_SECRET") {
        let trimmed = secret.trim();
        if !trimmed.is_empty() {
            return Ok(vec![derive_key(trimmed.as_bytes())]);
        }
    }

    let encrypter = laravel::crypt::Encrypter::from_config(&laravel::config().app)
        .map_err(|err| JwtError::Config(err.to_string()))?;
    let keys: Vec<[u8; 32]> = encrypter.keys().map(derive_key).collect();
    if keys.is_empty() {
        return Err(JwtError::Config("tidak ada kunci aktif".to_owned()));
    }
    Ok(keys)
}

/// Terbitkan token JWT HS256 memakai kunci aktif dari konfigurasi aplikasi.
pub fn encode_app_token(claims: &AppTokenClaims) -> Result<String, JwtError> {
    let keys = signing_keys()?;
    encode_app_token_with_key(claims, &keys[0])
}

/// Verifikasi dan decode token JWT HS256 memakai key ring konfigurasi aplikasi.
pub fn decode_app_token(token: &str, now_epoch_secs: i64) -> Result<AppTokenClaims, JwtError> {
    let keys = signing_keys()?;
    decode_app_token_with_keys(token, &keys, now_epoch_secs)
}

/// Terbitkan token JWT HS256 dengan kunci 32-byte eksplisit.
pub fn encode_app_token_with_key(
    claims: &AppTokenClaims,
    key: &[u8; 32],
) -> Result<String, JwtError> {
    let header = JwtHeader {
        alg: "HS256".to_owned(),
        typ: Some("JWT".to_owned()),
    };
    let header_json = serde_json::to_vec(&header).map_err(|_| JwtError::Malformed)?;
    let payload_json = serde_json::to_vec(claims).map_err(|_| JwtError::Malformed)?;

    let header_b64 = URL_SAFE_NO_PAD.encode(header_json);
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_json);
    let signing_input = format!("{header_b64}.{payload_b64}");

    let mut mac =
        HmacSha256::new_from_slice(key).map_err(|_| JwtError::Config("panjang kunci".to_owned()))?;
    mac.update(signing_input.as_bytes());
    let sig = mac.finalize().into_bytes();
    let sig_b64 = URL_SAFE_NO_PAD.encode(sig);

    Ok(format!("{signing_input}.{sig_b64}"))
}

/// Verifikasi dan decode token JWT HS256 terhadap daftar kunci kandidat (aktif lalu kunci lama).
pub fn decode_app_token_with_keys(
    token: &str,
    keys: &[[u8; 32]],
    now_epoch_secs: i64,
) -> Result<AppTokenClaims, JwtError> {
    if keys.is_empty() {
        return Err(JwtError::Config("tidak ada kunci verifikasi".to_owned()));
    }

    let mut parts = token.split('.');
    let header_b64 = parts.next().ok_or(JwtError::Malformed)?;
    let payload_b64 = parts.next().ok_or(JwtError::Malformed)?;
    let sig_b64 = parts.next().ok_or(JwtError::Malformed)?;
    if parts.next().is_some() || header_b64.is_empty() || payload_b64.is_empty() {
        return Err(JwtError::Malformed);
    }

    let header_bytes = URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|_| JwtError::Malformed)?;
    let header: JwtHeader =
        serde_json::from_slice(&header_bytes).map_err(|_| JwtError::Malformed)?;
    if header.alg != "HS256" {
        return Err(JwtError::UnsupportedAlgorithm);
    }
    if let Some(typ) = header.typ.as_deref()
        && !typ.eq_ignore_ascii_case("JWT")
    {
        return Err(JwtError::Malformed);
    }

    let sig_bytes = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| JwtError::InvalidSignature)?;
    let signing_input = format!("{header_b64}.{payload_b64}");

    let mut verified = false;
    for key in keys {
        let mut mac = HmacSha256::new_from_slice(key)
            .map_err(|_| JwtError::Config("panjang kunci".to_owned()))?;
        mac.update(signing_input.as_bytes());
        if mac.verify_slice(&sig_bytes).is_ok() {
            verified = true;
            break;
        }
    }
    if !verified {
        return Err(JwtError::InvalidSignature);
    }

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| JwtError::Malformed)?;
    let claims: AppTokenClaims =
        serde_json::from_slice(&payload_bytes).map_err(|_| JwtError::Malformed)?;

    if claims.typ != "app" {
        return Err(JwtError::WrongType);
    }
    if claims.exp <= now_epoch_secs {
        return Err(JwtError::Expired);
    }

    Ok(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_claims(exp: i64) -> AppTokenClaims {
        AppTokenClaims {
            typ: "app".to_owned(),
            sub: "hub_corpu_1234".to_owned(),
            app_id: Uuid::now_v7(),
            app_code: "corpu".to_owned(),
            cred_id: Uuid::now_v7(),
            scope: "sim-asn:read integration:sync".to_owned(),
            token_version: 1,
            iat: 1_700_000_000,
            exp,
        }
    }

    #[test]
    fn round_trip_encode_and_decode() {
        let key = derive_key(b"test-master-key");
        let claims = sample_claims(1_700_003_600);

        let token = encode_app_token_with_key(&claims, &key).expect("encode harus sukses");
        let decoded = decode_app_token_with_keys(&token, &[key], 1_700_000_100)
            .expect("decode harus sukses");

        assert_eq!(decoded, claims);
        assert!(decoded.has_scope("sim-asn:read"));
        assert!(decoded.has_scope("integration:sync"));
        assert!(!decoded.has_scope("integration:write"));
    }

    #[test]
    fn tampered_payload_is_rejected() {
        let key = derive_key(b"test-master-key");
        let claims = sample_claims(1_700_003_600);
        let token = encode_app_token_with_key(&claims, &key).unwrap();

        let mut parts: Vec<String> = token.split('.').map(str::to_owned).collect();
        let mut fake_claims = claims;
        fake_claims.scope = "*".to_owned();
        parts[1] = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&fake_claims).unwrap());
        let tampered = parts.join(".");

        let err = decode_app_token_with_keys(&tampered, &[key], 1_700_000_100).unwrap_err();
        assert_eq!(err, JwtError::InvalidSignature);
    }

    #[test]
    fn alg_none_is_rejected() {
        let key = derive_key(b"test-master-key");
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"none","typ":"JWT"}"#);
        let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&sample_claims(1_700_003_600)).unwrap());
        let token = format!("{header}.{payload}.");

        let err = decode_app_token_with_keys(&token, &[key], 1_700_000_100).unwrap_err();
        assert_eq!(err, JwtError::UnsupportedAlgorithm);
    }

    #[test]
    fn expired_token_is_rejected() {
        let key = derive_key(b"test-master-key");
        let claims = sample_claims(1_700_000_000);
        let token = encode_app_token_with_key(&claims, &key).unwrap();

        let err = decode_app_token_with_keys(&token, &[key], 1_700_000_000).unwrap_err();
        assert_eq!(err, JwtError::Expired);
    }

    #[test]
    fn wrong_token_type_is_rejected() {
        let key = derive_key(b"test-master-key");
        let mut claims = sample_claims(1_700_003_600);
        claims.typ = "identity".to_owned();
        let token = encode_app_token_with_key(&claims, &key).unwrap();

        let err = decode_app_token_with_keys(&token, &[key], 1_700_000_100).unwrap_err();
        assert_eq!(err, JwtError::WrongType);
    }

    #[test]
    fn previous_key_in_ring_verifies_existing_token() {
        let old_key = derive_key(b"old-key");
        let new_key = derive_key(b"new-key");
        let claims = sample_claims(1_700_003_600);

        let token = encode_app_token_with_key(&claims, &old_key).unwrap();
        let decoded = decode_app_token_with_keys(&token, &[new_key, old_key], 1_700_000_100)
            .expect("kunci lama di key ring harus tetap memverifikasi");
        assert_eq!(decoded, claims);
    }
}
