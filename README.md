# SecureWallet CLI

A secure command-line wallet manager demonstrating encryption, key generation, and simulated wallet transactions — ideal for fintech and blockchain use cases.

## Features

- 🔐 **AES-256-GCM Encryption** — Your wallet data is encrypted at rest
- 🔑 **Ed25519 Key Pairs** — Secure public/private key generation
- 💰 **Transaction Management** — Deposit and withdraw funds
- 📊 **Balance Tracking** — View current balance and transaction history
- 🛡️ **Secure Storage** — Encrypted JSON-based storage

## Prerequisites

- Rust 1.70+ ([Install Rust](https://www.rust-lang.org/tools/install))

## Installation

1. Clone or navigate to the project directory:
```bash
cd securewallet-cli
```

2. Build the project:
```bash
cargo build --release
```

3. Run the application:
```bash
# Using cargo run
cargo run -- <command>

# Or run the built binary
./target/release/securewallet <command>
```

## Usage

### Initialize a New Wallet

Create a new encrypted wallet with a generated key pair:

```bash
cargo run -- init
```

This creates:
- `wallet.encrypted` — Your encrypted wallet data
- `wallet.key` — The encryption key (keep this secure!)

### Deposit Funds

Add funds to your wallet:

```bash
cargo run -- deposit 50
cargo run -- deposit 100.50
```

### Withdraw Funds

Remove funds from your wallet:

```bash
cargo run -- withdraw 25
cargo run -- withdraw 75.25
```

**Note:** Withdrawals will fail if you have insufficient funds.

### Check Balance

View your current balance and transaction history:

```bash
cargo run -- balance
```

## Example Session

```bash
# Initialize wallet
$ cargo run -- init
🔐 Initializing new secure wallet...
✅ Wallet created successfully!
   Public Key: a1b2c3d4e5f6...
   Balance: 0.00

# Deposit funds
$ cargo run -- deposit 100
✅ Deposited 100.00
   New Balance: 100.00

# Check balance
$ cargo run -- balance
📊 Wallet Information
   Public Key: a1b2c3d4e5f6...
   Balance: 100.00
   Transactions: 1

   Recent Transactions:
   - DEP-1234567890: Deposit 100.00

# Withdraw funds
$ cargo run -- withdraw 25
✅ Withdrew 25.00
   New Balance: 75.00
```

## Architecture

The project follows a modular architecture:

```
src/
├── main.rs      # CLI entry point and command routing
├── cli.rs       # Command-line interface definitions (clap)
├── crypto.rs    # Encryption (AES-GCM) and key generation (Ed25519)
├── wallet.rs    # Wallet logic and transaction management
└── storage.rs   # Encrypted file persistence
```

### Security Features

- **AES-256-GCM Encryption**: Industry-standard symmetric encryption for wallet data
- **Ed25519 Digital Signatures**: Elliptic curve cryptography for key pairs
- **Encrypted Storage**: Wallet data is never stored in plaintext
- **Secure Key Generation**: Cryptographically secure random number generation

## Testing

Run the test suite:

```bash
cargo test
```

The project includes unit tests for:
- Encryption/decryption operations
- Wallet transaction logic
- Storage persistence

## Security Considerations

⚠️ **Important Security Notes:**

1. **Key File Security**: The `wallet.key` file contains your encryption key. Protect it like a password!
2. **Production Use**: This is a demonstration project. For production use:
   - Derive encryption keys from user passwords using a key derivation function (PBKDF2, Argon2, etc.)
   - Implement secure key management
   - Add additional security measures as needed

## Dependencies

- `aes-gcm` — AES-256-GCM encryption
- `chacha20poly1305` — Alternative encryption option
- `serde` / `serde_json` — JSON serialization
- `clap` — Command-line argument parsing
- `tokio` — Async runtime
- `rand` — Random number generation
- `ed25519-dalek` — Ed25519 signature scheme
- `anyhow` / `thiserror` — Error handling

## License

This project is provided as-is for educational and demonstration purposes.

---

**SecureWallet** — Secure key storage, encryption, and lightweight transaction management for fintech and blockchain systems.

