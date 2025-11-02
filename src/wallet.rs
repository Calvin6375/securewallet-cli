use crate::crypto::{generate_keypair, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wallet {
    pub public_key: String,
    #[serde(skip_serializing)]
    pub private_key: Option<String>,
    pub balance: f64,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub transaction_type: TransactionType,
    pub amount: f64,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionType {
    Deposit,
    Withdrawal,
}

impl Wallet {
    /// Create a new wallet with generated key pair
    pub fn new() -> Result<(Self, SigningKey, VerifyingKey), WalletError> {
        let (signing_key, verifying_key) = generate_keypair();
        
        let public_key = hex::encode(verifying_key.to_bytes());
        let private_key = hex::encode(signing_key.to_bytes());
        
        Ok((
            Self {
                public_key,
                private_key: Some(private_key),
                balance: 0.0,
                transactions: Vec::new(),
            },
            signing_key,
            verifying_key,
        ))
    }

    /// Deposit funds to the wallet
    pub fn deposit(&mut self, amount: f64) -> Result<(), WalletError> {
        if amount <= 0.0 {
            return Err(WalletError::InvalidAmount);
        }
        
        self.balance += amount;
        self.add_transaction(TransactionType::Deposit, amount);
        Ok(())
    }

    /// Withdraw funds from the wallet
    pub fn withdraw(&mut self, amount: f64) -> Result<(), WalletError> {
        if amount <= 0.0 {
            return Err(WalletError::InvalidAmount);
        }
        
        if self.balance < amount {
            return Err(WalletError::InsufficientFunds);
        }
        
        self.balance -= amount;
        self.add_transaction(TransactionType::Withdrawal, amount);
        Ok(())
    }

    /// Get current balance
    pub fn get_balance(&self) -> f64 {
        self.balance
    }

    /// Add a transaction to the wallet history
    fn add_transaction(&mut self, transaction_type: TransactionType, amount: f64) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let id = format!(
            "{}-{}",
            match transaction_type {
                TransactionType::Deposit => "DEP",
                TransactionType::Withdrawal => "WDL",
            },
            timestamp
        );
        
        self.transactions.push(Transaction {
            id,
            transaction_type,
            amount,
            timestamp,
        });
    }

    /// Get transaction history
    pub fn get_transactions(&self) -> &[Transaction] {
        &self.transactions
    }
}

impl Default for Wallet {
    fn default() -> Self {
        Self {
            public_key: String::new(),
            private_key: None,
            balance: 0.0,
            transactions: Vec::new(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WalletError {
    #[error("Invalid amount: must be greater than zero")]
    InvalidAmount,
    #[error("Insufficient funds")]
    InsufficientFunds,
    #[error("Wallet initialization failed")]
    InitializationFailed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_creation() {
        let (wallet, _, _) = Wallet::new().unwrap();
        assert_eq!(wallet.balance, 0.0);
        assert!(!wallet.public_key.is_empty());
    }

    #[test]
    fn test_deposit() {
        let (mut wallet, _, _) = Wallet::new().unwrap();
        wallet.deposit(100.0).unwrap();
        assert_eq!(wallet.balance, 100.0);
        assert_eq!(wallet.transactions.len(), 1);
    }

    #[test]
    fn test_withdraw() {
        let (mut wallet, _, _) = Wallet::new().unwrap();
        wallet.deposit(100.0).unwrap();
        wallet.withdraw(50.0).unwrap();
        assert_eq!(wallet.balance, 50.0);
        assert_eq!(wallet.transactions.len(), 2);
    }

    #[test]
    fn test_withdraw_insufficient_funds() {
        let (mut wallet, _, _) = Wallet::new().unwrap();
        wallet.deposit(50.0).unwrap();
        let result = wallet.withdraw(100.0);
        assert!(result.is_err());
        assert_eq!(wallet.balance, 50.0);
    }

    #[test]
    fn test_invalid_amount() {
        let (mut wallet, _, _) = Wallet::new().unwrap();
        assert!(wallet.deposit(-10.0).is_err());
        assert!(wallet.withdraw(0.0).is_err());
    }
}

