use crate::domain::errors::DomainError;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm,
};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use rand::rngs::OsRng;
use rand::RngCore;

const NONCE_LEN: usize = 12;
const SALT_LEN: usize = 16;
const KEY_LEN: usize = 32;
const ARCHIVE_MAGIC: &[u8] = b"APPBK\x01";
const FORMAT_VERSION: u32 = 1;

/// Derive a 256-bit key from a passphrase using Argon2id.
fn derive_key(passphrase: &str, salt: &[u8; SALT_LEN]) -> Vec<u8> {
    let mut out = [0u8; KEY_LEN];
    Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut out)
        .expect("argon2 is infallible with valid params");
    out.to_vec()
}

/// Encrypt a payload into the `.appbk` archive format.
///
/// Format:
///   MAGIC[6] | VERSION u32 | SALT[16] | NONCE[12] | ciphertext | TAG[16]
pub fn encrypt_payload(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, DomainError> {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);

    let key = derive_key(passphrase, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| DomainError::Crypto(e.to_string()))?;

    let ciphertext = cipher
        .encrypt(&nonce.into(), plaintext)
        .map_err(|e| DomainError::Crypto(e.to_string()))?;

    let mut out = Vec::new();
    out.extend_from_slice(ARCHIVE_MAGIC);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypt an `.appbk` archive back to plaintext.
pub fn decrypt_payload(archive: &[u8], passphrase: &str) -> Result<Vec<u8>, DomainError> {
    if archive.len() < ARCHIVE_MAGIC.len() + 4 + SALT_LEN + NONCE_LEN {
        return Err(DomainError::Crypto("Archive too short".into()));
    }
    if &archive[..ARCHIVE_MAGIC.len()] != ARCHIVE_MAGIC {
        return Err(DomainError::Crypto("Invalid archive magic".into()));
    }
    let _version = u32::from_le_bytes(archive[6..10].try_into().unwrap());
    let salt: [u8; SALT_LEN] = archive[10..26].try_into().unwrap();
    let nonce: [u8; NONCE_LEN] = archive[26..38].try_into().unwrap();
    let ciphertext = &archive[38..];

    let key = derive_key(passphrase, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| DomainError::Crypto(e.to_string()))?;

    cipher
        .decrypt(&nonce.into(), ciphertext)
        .map_err(|e| DomainError::Crypto(format!("Decryption failed: {e}")))
}

/// Hash a passphrase for storage/verification (e.g. backup password hint).
pub fn hash_passphrase(passphrase: &str) -> Result<String, DomainError> {
    let salt = argon2::password_hash::SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(passphrase.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| DomainError::Crypto(e.to_string()))
}

pub fn verify_passphrase(passphrase: &str, hash: &str) -> Result<bool, DomainError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| DomainError::Crypto(e.to_string()))?;
    Ok(Argon2::default()
        .verify_password(passphrase.as_bytes(), &parsed)
        .is_ok())
}
