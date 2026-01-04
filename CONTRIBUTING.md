# Contributing to shadowpay-zk-auth

Thank you for your interest in contributing to ShadowPay ZK Auth! This document provides guidelines and instructions for contributing.

## Getting Started

1. Fork the repository on [GitHub](https://github.com/shadowpayapp/shadowpay-zk-auth)
2. Clone your fork locally
3. Create a new branch for your changes
4. Make your changes
5. Write or update tests
6. Ensure all tests pass
7. Submit a pull request

## Development Setup

```bash
# Clone the repository
git clone https://github.com/shadowpayapp/shadowpay-zk-auth.git
cd shadowpay-zk-auth

# Install dependencies and build
cargo build

# Run tests
cargo test

# Run linter
cargo clippy

# Format code
cargo fmt
```

## Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Use `cargo clippy` to catch common issues
- Write meaningful commit messages
- Add tests for new features
- Update documentation as needed
- Always zeroize sensitive data

## Security Considerations

- Never log or expose private keys or credentials
- Use zeroize for sensitive data structures
- Follow cryptographic best practices
- Review security implications of changes

## Pull Request Process

1. Update documentation if needed
2. Add tests for new functionality
3. Ensure all tests pass
4. Update CHANGELOG.md if applicable
5. Request review from maintainers

## Resources

- [ShadowPay Documentation](https://shadowpay.gitbook.io/spaydocs/)
- [ShadowPay Website](https://shadowpay.app/)
- [GitHub Issues](https://github.com/shadowpayapp/shadowpay-zk-auth/issues)

## Questions?

Open an issue or reach out on [Twitter](https://x.com/shadowpayapp)!
