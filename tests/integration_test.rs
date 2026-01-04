// Integration tests for shadowpay-zk-auth

#[cfg(test)]
mod tests {
    use shadowpay_zk_auth::{
        CredentialBuilder, CredentialType, LoginProof, LoginSession, AuthorizationProof,
    };

    #[test]
    fn test_credential_creation() {
        let credential = CredentialBuilder::new()
            .with_type(CredentialType::KYC)
            .with_user_id("test_user")
            .with_kyc_data(&[("verified", "true")])
            .build()
            .unwrap();

        assert!(!credential.is_expired());
        credential.validate().unwrap();
    }

    #[test]
    fn test_login_flow() {
        let credential = CredentialBuilder::new()
            .with_type(CredentialType::KYC)
            .with_user_id("test_user")
            .build()
            .unwrap();

        let challenge = LoginSession::generate_challenge();
        challenge.verify().unwrap();

        let proof = LoginProof::generate(&credential, &challenge).unwrap();
        proof.verify(&challenge).unwrap();
    }

    #[test]
    fn test_authorization() {
        let credential = CredentialBuilder::new()
            .with_type(CredentialType::KYC)
            .with_user_id("test_user")
            .build()
            .unwrap();

        let auth = AuthorizationProof::generate(&credential, 100, 1000, "recipient").unwrap();
        assert_eq!(auth.amount(), 100);
        auth.verify().unwrap();
    }

    #[test]
    fn test_spending_limit() {
        let credential = CredentialBuilder::new()
            .with_type(CredentialType::KYC)
            .with_user_id("test_user")
            .build()
            .unwrap();

        // Should fail when amount exceeds limit
        let result = AuthorizationProof::generate(&credential, 2000, 1000, "recipient");
        assert!(result.is_err());
    }
}
