use chrono::{DateTime, Utc};
use shadowpay_zk_auth::credential::types::{Credential, CredentialType, CredentialAttribute};
use shadowpay_zk_auth::crypto::hash;
use shadowpay_zk_auth::error::Result;

pub struct CredentialBuilder {
    credential_type: Option<CredentialType>,
    user_id_hash: Option<[u8; 32]>,
    attributes: Vec<CredentialAttribute>,
    expiration: Option<DateTime<Utc>>,
}

impl CredentialBuilder {
    pub fn new() -> Self {
        Self {
            credential_type: None,
            user_id_hash: None,
            attributes: vec![],
            expiration: None,
        }
    }

    pub fn with_type(mut self, credential_type: CredentialType) -> Self {
        self.credential_type = Some(credential_type);
        self
    }

    pub fn with_user_id(mut self, user_id: &str) -> Self {
        self.user_id_hash = Some(hash::sha256(user_id.as_bytes()));
        self
    }

    pub fn with_user_id_hash(mut self, user_id_hash: [u8; 32]) -> Self {
        self.user_id_hash = Some(user_id_hash);
        self
    }

    pub fn with_attribute(mut self, name: &str, value: &str) -> Self {
        let value_hash = hash::sha256(value.as_bytes());
        let commitment = hash::sha256(&[value_hash.as_slice(), b"commitment"].concat());
        
        self.attributes.push(CredentialAttribute {
            name: name.to_string(),
            value_hash,
            commitment,
        });
        self
    }

    pub fn with_kyc_data(mut self, kyc_info: &[(&str, &str)]) -> Self {
        self.credential_type = Some(CredentialType::KYC);
        for (name, value) in kyc_info {
            self = self.with_attribute(name, value);
        }
        self
    }

    pub fn with_device_id(mut self, device_id: &str) -> Self {
        self = self.with_attribute("device_id", device_id);
        self
    }

    pub fn with_policy_constraints(mut self, constraints: &[(&str, &str)]) -> Self {
        for (name, value) in constraints {
            self = self.with_attribute(name, value);
        }
        self
    }

    pub fn with_expiration(mut self, expiration: DateTime<Utc>) -> Self {
        self.expiration = Some(expiration);
        self
    }

    pub fn build(self) -> Result<Credential> {
        let credential_type = self.credential_type
            .ok_or_else(|| shadowpay_zk_auth::error::Error::InvalidCredential("Missing credential type".to_string()))?;
        
        let user_id_hash = self.user_id_hash
            .ok_or_else(|| shadowpay_zk_auth::error::Error::InvalidCredential("Missing user ID".to_string()))?;

        Credential::new(
            credential_type,
            user_id_hash,
            self.attributes,
            self.expiration,
        )
    }
}

impl Default for CredentialBuilder {
    fn default() -> Self {
        Self::new()
    }
}
