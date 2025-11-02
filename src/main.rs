use anyhow::{Context, Result};
use securewallet_cli::cli::{Cli, Commands};
use securewallet_cli::crypto::generate_encryption_key;
use securewallet_cli::storage::Storage;
use securewallet_cli::wallet::Wallet;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let storage = Storage::new();

    match cli.command {
        Commands::Init => {
            if storage.wallet_exists() {
                eprintln!("⚠️  Wallet already exists at {:?}", storage.get_wallet_path());
                eprintln!("   Use 'balance' to view your wallet or delete the existing wallet file to create a new one.");
                return Ok(());
            }

            println!("🔐 Initializing new secure wallet...");
            
            let (wallet, _, _) = Wallet::new()
                .context("Failed to generate wallet")?;
            
            let encryption_key = generate_encryption_key();
            storage.save_wallet(&wallet, &encryption_key)
                .context("Failed to save wallet")?;
            
            println!("✅ Wallet created successfully!");
            println!("   Public Key: {}", wallet.public_key);
            println!("   Balance: {:.2}", wallet.balance);
            println!("\n⚠️  Keep your wallet files secure:");
            println!("   - {:?}", storage.get_wallet_path());
            println!("   - wallet.key");
        }

        Commands::Deposit { amount } => {
            if !storage.wallet_exists() {
                eprintln!("❌ Wallet not found. Please run 'init' first.");
                return Ok(());
            }

            let (mut wallet, encryption_key) = storage.load_wallet()
                .context("Failed to load wallet")?;
            
            wallet.deposit(amount)
                .map_err(|e| anyhow::anyhow!("{}", e))?;
            
            storage.save_wallet(&wallet, &encryption_key)
                .context("Failed to save wallet")?;
            
            println!("✅ Deposited {:.2}", amount);
            println!("   New Balance: {:.2}", wallet.balance);
        }

        Commands::Withdraw { amount } => {
            if !storage.wallet_exists() {
                eprintln!("❌ Wallet not found. Please run 'init' first.");
                return Ok(());
            }

            let (mut wallet, encryption_key) = storage.load_wallet()
                .context("Failed to load wallet")?;
            
            wallet.withdraw(amount)
                .map_err(|e| anyhow::anyhow!("{}", e))?;
            
            storage.save_wallet(&wallet, &encryption_key)
                .context("Failed to save wallet")?;
            
            println!("✅ Withdrew {:.2}", amount);
            println!("   New Balance: {:.2}", wallet.balance);
        }

        Commands::Balance => {
            if !storage.wallet_exists() {
                eprintln!("❌ Wallet not found. Please run 'init' first.");
                return Ok(());
            }

            let (wallet, _) = storage.load_wallet()
                .context("Failed to load wallet")?;
            
            println!("📊 Wallet Information");
            println!("   Public Key: {}", wallet.public_key);
            println!("   Balance: {:.2}", wallet.balance);
            println!("   Transactions: {}", wallet.transactions.len());
            
            if !wallet.transactions.is_empty() {
                println!("\n   Recent Transactions:");
                let recent = wallet.transactions.iter()
                    .rev()
                    .take(5)
                    .collect::<Vec<_>>();
                
                for tx in recent {
                    let tx_type = match tx.transaction_type {
                        securewallet_cli::wallet::TransactionType::Deposit => "Deposit",
                        securewallet_cli::wallet::TransactionType::Withdrawal => "Withdrawal",
                    };
                    println!("   - {}: {} {:.2}", tx.id, tx_type, tx.amount);
                }
            }
        }
    }

    Ok(())
}

