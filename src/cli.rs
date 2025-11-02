use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "securewallet")]
#[command(about = "A secure command-line wallet manager with encryption and key generation", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new encrypted wallet
    Init,
    
    /// Deposit funds to the wallet
    Deposit {
        /// Amount to deposit
        amount: f64,
    },
    
    /// Withdraw funds from the wallet
    Withdraw {
        /// Amount to withdraw
        amount: f64,
    },
    
    /// Show current wallet balance
    Balance,
}

