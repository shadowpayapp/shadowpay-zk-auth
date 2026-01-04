# Security Policy

## Supported Versions

We release patches for security vulnerabilities. Which versions are eligible for receiving such patches depends on the CVSS v3.0 Rating:

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

Please report (suspected) security vulnerabilities to security@shadowpay.app. You will receive a response within 48 hours. If the issue is confirmed, we will release a patch as soon as possible depending on complexity but historically within a few days.

## Security Best Practices

When using shadowpay-zk-auth:

- Never commit private keys or credentials to version control
- Always use zeroize for sensitive data structures
- Regularly update dependencies
- Monitor for security advisories
- Use secure random number generators
- Follow cryptographic best practices

## Cryptographic Considerations

- This library handles sensitive cryptographic material
- All private keys are zeroized on drop
- Credentials never expose user identity
- Proofs reveal only what is necessary

## Resources

- [ShadowPay Security Documentation](https://shadowpay.gitbook.io/spaydocs/)
- [ShadowPay Website](https://shadowpay.app/)
