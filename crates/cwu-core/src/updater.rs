use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use num_bigint_dig::BigUint;
use rsa::pkcs8::DecodePublicKey;
use rsa::traits::PublicKeyParts;
use rsa::RsaPublicKey;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};
use sha3::Sha3_512;
use thiserror::Error;

/// Exact RSA-4096 public key extracted from v2.13.1 `index.js` module 6972.
pub const DEFAULT_UPDATE_PUBLIC_KEY_PEM: &str = "-----BEGIN PUBLIC KEY-----
MIICIjANBgkqhkiG9w0BAQEFAAOCAg8AMIICCgKCAgEAwUEiOy691MPQbgSUBNts
IQS/zTgfajUqubI9e/tkX7i9kiysxwaKbSUdQ80IeTgvzYjquzk8px3218bW83Gg
c4yYOjJ+1yEJ1vix8plgPpQ0ROkktfY4ncog1BrJDhXAb/+w7argTFAVdFsaZXiW
x5HITBS6NgaXkYiTa9VCmW6VlK419iOOJJxnHG3RF/FNUHYRH7N1Sqnh2X+NCTUi
RLsh86u4+lHA5QF20ol6Usi/LOgS2Srdxs686vlDaKx4cweTAwd+VZHL3FJ55YGT
kO5r+WslGqmKWSGd4x7i4Y5OFhdQ59m3IIYl7MDkBw6uKHOtux7Ewkqnzf/aqV+7
IBf5AmnGgyZa0b2ha8KA1pPPTtrO9it/lAheRmJ2FrEmtRlPHR9XIp1Cng+ZsyKC
HPf9f4b9DeIe+MCtONPZx3uafwUO978IekFYnd5c1GbTNnk93bASudw8aGqjOHGi
DDUc6gNRwGhwIsce+1YwTMxHREwk2A4HsSeqq5q9zXX1lan8/glX5hF9Qtwxws18
AyYivy6aDoUU8T1LYvcWj7954SDBxRmCpNMPcPP0lE1Wf9XeAf3FgTpCvNnrju0h
ITh8P0M+qW8lglAj5XkROJSs8ikO8fhuVpMWSyYpmNFh58KJO03r191/dBDzRxDq
iaAu5hFIFwlp4dOLwsrrPokCAwEAAQ==
-----END PUBLIC KEY-----";

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid RSA public key PEM: {0}")]
    InvalidKey(String),
    #[error("RSA PKCS#1 Type-1 padding verification failed")]
    InvalidPadding,
    #[error("invalid AES-256-GCM key or nonce length")]
    InvalidAesParams,
    #[error("AES-256-GCM authentication/decryption failed")]
    DecryptFailed,
}

#[derive(Debug, Deserialize)]
struct EncryptedEnvelope {
    key: String,
    nonce: String,
    tag: String,
    data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateVersion {
    pub number: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: UpdateVersion,
    #[serde(default)]
    pub change_log: String,
    #[serde(default)]
    pub sha3: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Replicates Node.js `crypto.publicDecrypt({ key, padding: RSA_PKCS1_PADDING }, ciphertext)`.
/// Validates PKCS#1 v1.5 block type 0x01 (`00 01 FF..FF 00 <payload>`).
pub fn rsa_public_decrypt_pkcs1(
    pub_key: &RsaPublicKey,
    ciphertext: &[u8],
) -> Result<Vec<u8>, UpdateError> {
    let k = pub_key.size();
    if ciphertext.len() != k || k < 11 {
        return Err(UpdateError::InvalidPadding);
    }
    let c = BigUint::from_bytes_be(ciphertext);
    let m = c.modpow(pub_key.e(), pub_key.n());
    let mut em = m.to_bytes_be();
    if em.len() < k {
        let mut padded = vec![0u8; k - em.len()];
        padded.extend_from_slice(&em);
        em = padded;
    }
    if em.len() != k || em[0] != 0x00 || em[1] != 0x01 {
        return Err(UpdateError::InvalidPadding);
    }
    let mut i = 2;
    while i < k && em[i] == 0xFF {
        i += 1;
    }
    // RFC 8017 requires at least 8 bytes of 0xFF padding followed by 0x00
    if i < 10 || i >= k || em[i] != 0x00 {
        return Err(UpdateError::InvalidPadding);
    }
    Ok(em[i + 1..].to_vec())
}

pub fn decrypt_update_info(info_b64: &str, pub_key_pem: &str) -> Result<UpdateInfo, UpdateError> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let envelope_bytes = b64.decode(info_b64.trim())?;
    let env: EncryptedEnvelope = serde_json::from_slice(&envelope_bytes)?;

    let pub_key = RsaPublicKey::from_public_key_pem(pub_key_pem)
        .map_err(|e| UpdateError::InvalidKey(e.to_string()))?;

    let enc_key = b64.decode(env.key.trim())?;
    let aes_key = rsa_public_decrypt_pkcs1(&pub_key, &enc_key)?;
    let nonce_bytes = b64.decode(env.nonce.trim())?;
    let tag_bytes = b64.decode(env.tag.trim())?;
    let data_bytes = b64.decode(env.data.trim())?;

    if aes_key.len() != 32 || nonce_bytes.len() != 12 || tag_bytes.len() != 16 {
        return Err(UpdateError::InvalidAesParams);
    }

    let cipher = Aes256Gcm::new_from_slice(&aes_key).map_err(|_| UpdateError::InvalidAesParams)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let mut combined = Vec::with_capacity(data_bytes.len() + tag_bytes.len());
    combined.extend_from_slice(&data_bytes);
    combined.extend_from_slice(&tag_bytes);

    let plaintext = cipher
        .decrypt(nonce, combined.as_slice())
        .map_err(|_| UpdateError::DecryptFailed)?;

    let info: UpdateInfo = serde_json::from_slice(&plaintext)?;
    Ok(info)
}

pub fn verify_sha3_512(data: &[u8], expected_hex: &str) -> bool {
    let mut hasher = Sha3_512::new();
    hasher.update(data);
    let digest = hex::encode(hasher.finalize());
    digest.eq_ignore_ascii_case(expected_hex.trim())
}

pub fn verify_sha256(data: &[u8], expected_hex: &str) -> bool {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hex::encode(hasher.finalize());
    digest.eq_ignore_ascii_case(expected_hex.trim())
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    let r = remote.trim().trim_start_matches('v');
    let c = current.trim().trim_start_matches('v');
    match (Version::parse(r), Version::parse(c)) {
        (Ok(rv), Ok(cv)) => rv > cv,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PUB_PEM: &str = "-----BEGIN PUBLIC KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEArNgMgczjcxBck3E8po7M
J4FpvNGIdPWV/r8xf58CF7kSGv4CWXQXVWfNCoMURe88jKSLuj5hZWaOwqhWZOPy
GgwWudZrcOudhxROQUSZS/wslB4klmsajTmUg3mxV+rbBBA6I5oRHUn489CtZ4at
6Z+QwXhtG6o07UFJtw3vALmricSl64gmTpf/o2gTdR43tgzNx6Jdeczz7BNUFLS4
jrlNO46dtkQUsNM4A5OzIC9QSduDpDKJ9Ny/Iv873h7bqBri6CNbbj63uh87x7YL
kK5oMjREw0lVoJWB6QY0Pc0Pbky5EWFML3+kvbcrLKNV8alfDAHYgNsv9zpgPxrm
bwIDAQAB
-----END PUBLIC KEY-----";

    const TEST_ENVELOPE_B64: &str = "eyJrZXkiOiJJL3NOYTM4VDNCelE4N0R2RTloc0tiN3JIZUpCSjlsUGFyK0E4dWJPWFptVkhqWkdnRjVjbzBhVU9XVElDYmU3Sjk4RG96ZEI2Q2x6Q1ltS2pPMm1pOHcrcG9zZ1hTMkZXeTROMW5veGpZRFIwcVRNWGRLK0tzTnNBRnpWQm02R0s5WWpTQTljRnV0OWFLU25OYVJPRDZsckprOVJ6elZMYm4yQTJ1alhPR0oxb1VmY0JlZ2x0SElBMk8xWmFNWEo3WGZuRENXWTNEUGp4bXVZS3lPYkluQVNWUENuaFZkMlFla21mWHYyc1Q4amhUM2hsTGRFOFJzMy81SDZGdmFNQWRyQmJKZnZYSnBXVzZLcWQ0MDcxblRHb05UNlA4QlRJdGVBYTF1Ty9JU3ZJbGlBSThDOXpvOXpySkJVc3plUit1TlpCVUlMS3pjZm85SnNQeHlCcnc9PSIsIm5vbmNlIjoiSExwa2U4UUlIYWFYZGhDLyIsInRhZyI6Ing5dm82TjJHblRxNFArTjh2Y0RJZHc9PSIsImRhdGEiOiJGS1pLSHNRSmVXZWdYMEUySDAvVnZzWkVhbVkvdFVMNDV3TUZud3hXTjJTSXR0eHZlb2hBdHFIMEpTeVRmV1ZZNEhmdktJazg3TmZQaG8rd0NiQ1h6R0M2WmdYbE81SENXVEhJMTlRTlBTUTNKc2oyN1pWU3g0V1l3dzU5Ym50bm5GTnJLTmtGY0lWYllnSXpjTUVTdktyVEdMcHF4TDlxcWd5MVgwOFdBR1VodkJhdVNNdHY4cFFMTnJUMzBMdzhDOFJpMjJJTnA1RXl6Q1VadENaSkhrSHVnS0FicWtlTGlBWDhud001UHBQZ1VYOGJzYWtDd0huWUk4L1IvelpvcGNQVEdveHk2MXhEci9ZZ296QlZiUlhMWEZSYldwY2gzOFFaOXpZPSJ9";

    const TEST_SHA3: &str = "dc2a3f7e87f943b6fce3103572ebafb530fa473725f8a66763154646f62f6ddb5d120933b676e676d86873fc2aa62b8e87736847745679800b70d84040fb00ef";

    #[test]
    fn embeds_valid_production_rsa4096_key() {
        let key = RsaPublicKey::from_public_key_pem(DEFAULT_UPDATE_PUBLIC_KEY_PEM).unwrap();
        assert_eq!(key.size(), 512); // 4096-bit
    }

    #[test]
    fn decrypts_nodejs_rsa_aes_gcm_envelope_and_verifies_hashes() {
        let info = decrypt_update_info(TEST_ENVELOPE_B64, TEST_PUB_PEM).unwrap();
        assert_eq!(info.version.number, "3.1.0");
        assert_eq!(info.version.text, "v3.1.0 测试版");
        assert_eq!(info.change_log, "优化性能");
        assert_eq!(info.sha3, TEST_SHA3);
        assert!(verify_sha3_512(b"cwu-test-payload", &info.sha3));
        assert!(!verify_sha3_512(b"tampered", &info.sha3));
        assert!(verify_sha256(
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
    }

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer_version("3.0.1", "3.0.0"));
        assert!(is_newer_version("v3.1.0", "3.0.9"));
        assert!(is_newer_version("3.0.0-beta.3", "3.0.0-beta.2"));
        assert!(is_newer_version("3.0.0", "3.0.0-beta.3"));
        assert!(!is_newer_version("3.0.0-beta.2", "3.0.0-beta.3"));
        assert!(!is_newer_version("3.0.0", "3.0.0"));
        assert!(!is_newer_version("2.13.1", "3.0.0"));
    }
}
