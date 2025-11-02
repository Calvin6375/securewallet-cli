use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng as Ed25519OsRng;
use std::str;

pub type Key = [u8; 32];
pub type NonceType = [u8; 12];

/// Generate a random encryption key
pub fn generate_encryption_key() -> Key {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    key
}

/// Encrypt data using AES-256-GCM
pub fn encrypt(data: &[u8], key: &Key) -> Result<Vec<u8>, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| CryptoError::KeyInvalid)?;
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    
    let ciphertext = cipher
        .encrypt(&nonce.into(), data)
        .map_err(|_| CryptoError::EncryptionFailed)?;
    
    // Prepend nonce to ciphertext
    let mut result = nonce.to_vec();
    result.extend_from_slice(&ciphertext);
    Ok(result)
}

/// Decrypt data using AES-256-GCM
pub fn decrypt(encrypted: &[u8], key: &Key) -> Result<Vec<u8>, CryptoError> {
    if encrypted.len() < 12 {
        return Err(CryptoError::DecryptionFailed);
    }
    
    let nonce = Nonce::from_slice(&encrypted[0..12]);
    let ciphertext = &encrypted[12..];
    
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| CryptoError::KeyInvalid)?;
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| CryptoError::DecryptionFailed)?;
    
    Ok(plaintext)
}

/// Generate an Ed25519 key pair
pub fn generate_keypair() -> (SigningKey, VerifyingKey) {
    let mut csprng = Ed25519OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = signing_key.verifying_key();
    (signing_key, verifying_key)
}

/// Sign data with Ed25519 private key
pub fn sign(data: &[u8], signing_key: &SigningKey) -> Signature {
    signing_key.sign(data)
}

/// Verify signature with Ed25519 public key
pub fn verify(data: &[u8], signature: &Signature, verifying_key: &VerifyingKey) -> bool {
    verifying_key.verify_strict(data, signature).is_ok()
}

#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("Invalid key")]
    KeyInvalid,
    #[error("Encryption failed")]
    EncryptionFailed,
    #[error("Decryption failed")]
    DecryptionFailed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encryption_decryption() {
        let key = generate_encryption_key();
        let data = b"Hello, Secure Wallet!";
        
        let encrypted = encrypt(data, &key).unwrap();
        let decrypted = decrypt(&encrypted, &key).unwrap();
        
        assert_eq!(data, decrypted.as_slice());
    }

    #[test]
    fn test_keypair_generation() {
        let (signing_key, verifying_key) = generate_keypair();
        let data = b"Test transaction data";
        
        let signature = sign(data, &signing_key);
        assert!(verify(data, &signature, &verifying_key));
    }

    #[test]
    fn test_wrong_key_decryption_fails() {
        let key1 = generate_encryption_key();
        let key2 = generate_encryption_key();
        let data = b"Secret data";
        
        let encrypted = encrypt(data, &key1).unwrap();
        let result = decrypt(&encrypted, &key2);
        
        assert!(result.is_err());
    }
}

