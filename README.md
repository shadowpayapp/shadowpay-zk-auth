# shadowpay-zk-auth

A Rust library for implementing ShadowPay's zero-knowledge authentication and credential management system. This enables wallet-less authentication where users prove possession of credentials without revealing identity or wallet addresses.

## Overview

`shadowpay-zk-auth` provides the cryptographic foundation for ShadowPay's privacy-first authentication model. Users authenticate by generating zero-knowledge proofs tied to verified credentials, eliminating the need for public wallet addresses or persistent identifiers.

## Features

### Core Functionality

- **Credential Issuance**
  - Generate ZK-compatible identity credentials
  - Support for multiple credential types (KYC, device, session)
  - Credential signing and verification
  - Off-chain credential storage (encrypted)

- **ZK Login Flow**
  - Generate login proofs from credentials
  - Verify proofs without revealing identity
  - Session management with ephemeral keys
  - Device binding and recovery flows

- **Authorization Proofs**
  - Generate spending authorization proofs
  - Enforce spending limits via ZK constraints
  - Nullifier generation for double-spend prevention
  - Policy compliance proofs

### Advanced Features

- **Multi-Credential Support**: Composite credentials (KYC + device + policy)
- **Recovery Mechanisms**: Social recovery, hardware key backup, biometric integration
- **Privacy Enhancements**: Unlinkable session tokens, forward secrecy, credential rotation

## Documentation

For more information about ShadowPay, visit:
- **Website**: https://shadowpay.app/
- **Documentation**: https://shadowpay.gitbook.io/spaydocs/
- **Twitter**: https://x.com/shadowpayapp
- **GitHub**: https://github.com/shadowpayapp

## Quick Start

### Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
shadowpay-zk-auth = { version = "0.1", features = ["zk-arkworks", "storage-sled"] }
```

### Basic Usage

```rust
use shadowpay_zk_auth::{Credential, LoginProof, AuthorizationProof};

// Create a credential
let credential = Credential::new_kyc_credential(
    user_id,
    kyc_data,
    expiration,
)?;

// Generate a login proof
let login_proof = LoginProof::generate(&credential, &challenge)?;

// Verify the login proof (without revealing identity)
let is_valid = login_proof.verify(&challenge)?;

// Generate spending authorization proof
let auth_proof = AuthorizationProof::generate(
    &credential,
    amount,
    spending_limit,
)?;
```

## Project Structure

```
shadowpay-zk-auth/
├── src/
│   ├── credential/       # Credential issuance & management
│   ├── proof/            # ZK proof generation
│   ├── login/            # Login flow implementation
│   ├── authorization/    # Spending authorization
│   ├── recovery/         # Account recovery
│   └── crypto/           # Cryptographic primitives
├── circuits/              # ZK circuit definitions
│   ├── login/            # Login proof circuit
│   ├── spending/         # Spending authorization circuit
│   └── compliance/       # Policy compliance circuit
├── bindings/             # FFI/WASM bindings
├── examples/             # Usage examples
└── docs/                 # API documentation
```

## Features

### Zero-Knowledge Frameworks

Choose your ZK framework:

```toml
# Using Arkworks
shadowpay-zk-auth = { version = "0.1", features = ["zk-arkworks"] }

# Using Halo2
shadowpay-zk-auth = { version = "0.1", features = ["zk-halo2"] }
```

### Storage Backends

```toml
# Using Sled (embedded database)
shadowpay-zk-auth = { version = "0.1", features = ["storage-sled"] }

# Using SQLx (PostgreSQL)
shadowpay-zk-auth = { version = "0.1", features = ["storage-sqlx"] }
```

### Platform Support

```toml
# WebAssembly support
shadowpay-zk-auth = { version = "0.1", features = ["wasm"] }

# FFI bindings for mobile
shadowpay-zk-auth = { version = "0.1", features = ["ffi"] }
```

## Examples

### Credential Creation

```rust
use shadowpay_zk_auth::credential::CredentialBuilder;

let credential = CredentialBuilder::new()
    .with_kyc_data(kyc_info)
    .with_device_id(device_id)
    .with_policy_constraints(policy)
    .build()?;
```

### Login Flow

```rust
use shadowpay_zk_auth::login::LoginSession;

// Server generates challenge
let challenge = LoginSession::generate_challenge()?;

// Client generates proof
let proof = credential.generate_login_proof(&challenge)?;

// Server verifies proof
let session = LoginSession::verify(&proof, &challenge)?;
```

### Spending Authorization

```rust
use shadowpay_zk_auth::authorization::SpendingAuthorization;

let auth = SpendingAuthorization::new()
    .with_amount(1000)
    .with_limit(5000)
    .with_nullifier(nullifier)
    .generate_proof(&credential)?;
```

## Security

- **Memory Safety**: Sensitive data is zeroized on drop
- **No PII Storage**: Credentials are encrypted and never expose identity
- **Forward Secrecy**: Session keys are ephemeral
- **Double-Spend Prevention**: Nullifier-based protection

## Development

### Building

```bash
# Standard build
cargo build --release

# With specific ZK framework
cargo build --release --features zk-arkworks

# WASM build
wasm-pack build --target web
```

### Testing

```bash
# Run all tests
cargo test

# Run with specific features
cargo test --features zk-arkworks,storage-sled
```

### Documentation

```bash
cargo doc --open
```

## Contributing

Contributions are welcome! Please see our [contributing guidelines](CONTRIBUTING.md) for details.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Security

Security issues should be reported privately. Please see [SECURITY.md](SECURITY.md) for details.

## Status

🚧 **Early Development** - This project is in active development. APIs may change.

## Related Projects

- [ShadowPay Documentation](https://shadowpay.gitbook.io/spaydocs/)
- [ShadowPay Relayer](https://github.com/shadowpayapp/shadowpay-relayer-rs)
- [ShadowPay Web](https://github.com/shadowpayapp/shadowpay-web)

## Support

For questions and support:
- Open an issue on [GitHub](https://github.com/shadowpayapp/shadowpay-zk-auth/issues)
- Visit our [documentation](https://shadowpay.gitbook.io/spaydocs/)
- Follow us on [Twitter](https://x.com/shadowpayapp)
