use crate::crypto::{decrypt, encrypt, Key};
use crate::wallet::Wallet;
use anyhow::{Context, Result};
use serde_json;
use std::fs;
use std::path::PathBuf;

const WALLET_FILE: &str = "wallet.encrypted";
const KEY_FILE: &str = "wallet.key";

pub struct Storage {
    wallet_path: PathBuf,
    key_path: PathBuf,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            wallet_path: PathBuf::from(WALLET_FILE),
            key_path: PathBuf::from(KEY_FILE),
        }
    }

    /// Save wallet with encryption
    pub fn save_wallet(&self, wallet: &Wallet, encryption_key: &Key) -> Result<()> {
        // Serialize wallet to JSON
        let json_data = serde_json::to_string(wallet)
            .context("Failed to serialize wallet")?;
        
        // Encrypt the JSON data
        let encrypted = encrypt(json_data.as_bytes(), encryption_key)
            .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;
        
        // Save encrypted wallet
        fs::write(&self.wallet_path, encrypted)
            .context("Failed to write wallet file")?;
        
        // Save encryption key (in production, this should be derived from a password)
        fs::write(&self.key_path, hex::encode(encryption_key))
            .context("Failed to write key file")?;
        
        Ok(())
    }

    /// Load wallet from encrypted file
    pub fn load_wallet(&self) -> Result<(Wallet, Key)> {
        // Load encryption key
        let key_hex = fs::read_to_string(&self.key_path)
            .context("Failed to read key file. Wallet may not be initialized.")?;
        let encryption_key = hex::decode(key_hex.trim())
            .context("Invalid key format")?;
        
        if encryption_key.len() != 32 {
            return Err(anyhow::anyhow!("Invalid key length"));
        }
        
        let mut key_array = [0u8; 32];
        key_array.copy_from_slice(&encryption_key);
        
        // Load encrypted wallet
        let encrypted = fs::read(&self.wallet_path)
            .context("Failed to read wallet file")?;
        
        // Decrypt the data
        let decrypted = decrypt(&encrypted, &key_array)
            .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))?;
        
        // Deserialize wallet from JSON
        let wallet: Wallet = serde_json::from_slice(&decrypted)
            .context("Failed to deserialize wallet")?;
        
        Ok((wallet, key_array))
    }

    /// Check if wallet exists
    pub fn wallet_exists(&self) -> bool {
        self.wallet_path.exists() && self.key_path.exists()
    }

    /// Get wallet file path (for display purposes)
    pub fn get_wallet_path(&self) -> &PathBuf {
        &self.wallet_path
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wallet::Wallet;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_save_and_load_wallet() {
        let temp_dir = TempDir::new().unwrap();
        let wallet_path = temp_dir.path().join("wallet.encrypted");
        let key_path = temp_dir.path().join("wallet.key");
        
        let storage = Storage {
            wallet_path: wallet_path.clone(),
            key_path: key_path.clone(),
        };

        // Create and save wallet
        let (mut wallet, _, _) = Wallet::new().unwrap();
        wallet.deposit(100.0).unwrap();
        let encryption_key = crate::crypto::generate_encryption_key();
        
        storage.save_wallet(&wallet, &encryption_key).unwrap();
        assert!(storage.wallet_exists());

        // Load wallet
        let (loaded_wallet, loaded_key) = storage.load_wallet().unwrap();
        assert_eq!(wallet.balance, loaded_wallet.balance);
        assert_eq!(wallet.public_key, loaded_wallet.public_key);
        assert_eq!(encryption_key, loaded_key);
    }
}

