use securewallet_cli::crypto::{decrypt, encrypt, generate_encryption_key, generate_keypair, sign, verify};
use securewallet_cli::storage::Storage;
use securewallet_cli::wallet::{TransactionType, Wallet};

#[test]
fn test_full_wallet_workflow() {
    // Create wallet
    let (mut wallet, _, _) = Wallet::new().unwrap();
    assert_eq!(wallet.balance, 0.0);

    // Make transactions
    wallet.deposit(100.0).unwrap();
    wallet.deposit(50.0).unwrap();
    wallet.withdraw(30.0).unwrap();

    assert_eq!(wallet.balance, 120.0);
    assert_eq!(wallet.transactions.len(), 3);
}

#[test]
fn test_encryption_roundtrip() {
    let key = generate_encryption_key();
    let sensitive_data = b"Wallet private key data";
    
    let encrypted = encrypt(sensitive_data, &key).unwrap();
    let decrypted = decrypt(&encrypted, &key).unwrap();
    
    assert_eq!(sensitive_data, decrypted.as_slice());
}

#[test]
fn test_keypair_signature() {
    let (signing_key, verifying_key) = generate_keypair();
    let transaction_data = b"Deposit: 100.0";
    
    let signature = sign(transaction_data, &signing_key);
    assert!(verify(transaction_data, &signature, &verifying_key));
    
    // Verify that wrong data fails
    let wrong_data = b"Deposit: 50.0";
    assert!(!verify(wrong_data, &signature, &verifying_key));
}

#[test]
fn test_transaction_types() {
    let (mut wallet, _, _) = Wallet::new().unwrap();
    
    wallet.deposit(100.0).unwrap();
    assert!(matches!(
        wallet.transactions[0].transaction_type,
        TransactionType::Deposit
    ));
    
    wallet.withdraw(50.0).unwrap();
    assert!(matches!(
        wallet.transactions[1].transaction_type,
        TransactionType::Withdrawal
    ));
}

