# PROMPTX Token - Solana Program

[![Built with Anchor](https://img.shields.io/badge/Built%20with-Anchor-blueviolet)](https://www.anchor-lang.com/)
[![Solana](https://img.shields.io/badge/Solana-Mainnet-green)](https://solana.com/)

Open-source Solana token program for PROMPTX. This repository is made public for transparency and trust.

## 🔑 Token Information

| Property | Value |
|----------|-------|
| **Program ID** | `FH3SsCcUzgB7pA3Sw9fmnfCjD6YrGNRujwSkkh7gijfC` |
| **Token Mint** | `n3VZZn8w461jaAsv2GcyHDbSgzBaHwDGvHaVkSq8kaT` |
| **Network** | Solana Mainnet |
| **Framework** | Anchor 0.32.1 |

## ✅ Verify the Code

You can verify this source code matches the deployed program:

### 1. View on Solana Explorer
- [View Program on Solscan](https://solscan.io/account/FH3SsCcUzgB7pA3Sw9fmnfCjD6YrGNRujwSkkh7gijfC)
- [View Token on Solscan](https://solscan.io/token/n3VZZn8w461jaAsv2GcyHDbSgzBaHwDGvHaVkSq8kaT)

### 2. Build Locally
```bash
# Install dependencies
yarn install

# Build the program
anchor build

# The compiled program will be in target/deploy/
```

### 3. Compare Program Hash
```bash
# Get the hash of the deployed program
solana program dump FH3SsCcUzgB7pA3Sw9fmnfCjD6YrGNRujwSkkh7gijfC deployed.so

# Compare with your local build
sha256sum deployed.so
sha256sum target/deploy/promptx_solana.so
```

## 📁 Project Structure

```
promptx-token-public/
├── Anchor.toml          # Anchor configuration
├── Cargo.toml           # Rust workspace configuration
├── rust-toolchain.toml  # Rust version specification
└── programs/
    └── promptx-solana/
        ├── Cargo.toml   # Program dependencies
        └── src/
            └── lib.rs   # Main program code
```

## 🔧 Prerequisites

- [Rust](https://rustup.rs/) (see rust-toolchain.toml for version)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Anchor](https://www.anchor-lang.com/docs/installation) 0.32.1
- [Yarn](https://yarnpkg.com/)

## 🛡️ Security

This token program uses the standard Anchor framework with no custom fee mechanisms or hidden functionality. The code is intentionally simple and auditable.

## 📄 License

MIT License - See [LICENSE](LICENSE) for details.

---

**PROMPTX** - Building trust through transparency 🚀
