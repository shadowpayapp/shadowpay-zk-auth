use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};
use shadowpay_zk_auth::crypto::{SigningKeyPair, CommitmentNonce};
use shadowpay_zk_auth::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CredentialType {
    KYC,
    Device,
    Session,
    Policy,
    Composite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialData {
    pub credential_type: CredentialType,
    pub user_id_hash: [u8; 32], // Hash of user ID, not the ID itself
    pub issued_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attributes: Vec<CredentialAttribute>,
    pub commitments: Vec<[u8; 32]>, // Cryptographic commitments
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialAttribute {
    pub name: String,
    pub value_hash: [u8; 32], // Hash of value, not the value itself
    pub commitment: [u8; 32],
}

/// A ShadowPay credential
#[derive(Clone, ZeroizeOnDrop)]
pub struct Credential {
    #[zeroize(on_drop)]
    signing_key: SigningKeyPair,
    data: CredentialData,
    nonce: CommitmentNonce,
}

impl Credential {
    /// Create a new credential
    pub fn new(
        credential_type: CredentialType,
        user_id_hash: [u8; 32],
        attributes: Vec<CredentialAttribute>,
        expiration: Option<DateTime<Utc>>,
    ) -> Result<Self> {
        let signing_key = SigningKeyPair::generate();
        let nonce = CommitmentNonce::generate();

        let data = CredentialData {
            credential_type,
            user_id_hash,
            issued_at: Utc::now(),
            expires_at: expiration,
            attributes,
            commitments: vec![],
        };

        Ok(Self {
            signing_key,
            data,
            nonce,
        })
    }

    /// Create a KYC credential
    pub fn new_kyc_credential(
        user_id_hash: [u8; 32],
        kyc_attributes: Vec<CredentialAttribute>,
        expiration: Option<DateTime<Utc>>,
    ) -> Result<Self> {
        Self::new(CredentialType::KYC, user_id_hash, kyc_attributes, expiration)
    }

    /// Check if credential is expired
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.data.expires_at {
            Utc::now() > expires_at
        } else {
            false
        }
    }

    /// Get the credential data (public part)
    pub fn data(&self) -> &CredentialData {
        &self.data
    }

    /// Get the verifying key
    pub fn verifying_key(&self) -> ed25519_dalek::VerifyingKey {
        self.signing_key.verifying_key()
    }

    /// Sign a message with this credential
    pub fn sign(&self, message: &[u8]) -> ed25519_dalek::Signature {
        self.signing_key.sign(message)
    }

    /// Get the commitment nonce
    pub fn nonce(&self) -> &CommitmentNonce {
        &self.nonce
    }

    /// Validate the credential
    pub fn validate(&self) -> Result<()> {
        if self.is_expired() {
            return Err(Error::CredentialExpired);
        }
        Ok(())
    }
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credential")
            .field("data", &self.data)
            .finish()
    }
}
