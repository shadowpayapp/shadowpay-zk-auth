# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure
- Credential issuance and management
- Login proof generation and verification
- Spending authorization proofs
- Nullifier-based double-spend prevention
- Social recovery mechanisms
- Hardware key backup
- Cryptographic primitives (hashing, signatures, commitments)
- Zero-knowledge proof circuit placeholders

### Security
- Zeroize for sensitive data structures
- No PII storage in credentials
- Privacy-preserving proof generation

## [0.1.0] - 2026-01-XX

### Added
- Initial release
- MVP implementation of ZK authentication
- Basic credential issuance
- Simple login proof generation
- Spending authorization with limits
- Nullifier-based double-spend prevention
- Local credential storage support

[Unreleased]: https://github.com/shadowpayapp/shadowpay-zk-auth/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/shadowpayapp/shadowpay-zk-auth/releases/tag/v0.1.0
