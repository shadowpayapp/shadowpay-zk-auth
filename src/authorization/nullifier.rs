use shadowpay_zk_auth::credential::Credential;
use shadowpay_zk_auth::crypto::hash;
use shadowpay_zk_auth::error::{Error, Result};
use serde::{Deserialize, Serialize};
use zeroize::ZeroizeOnDrop;

/// A nullifier for double-spend prevention
#[derive(Debug, Clone, Serialize, Deserialize, ZeroizeOnDrop)]
pub struct Nullifier {
    /// The nullifier value (hash of credential + amount + recipient + nonce)
    pub value: [u8; 32],
    /// Timestamp when generated
    pub timestamp: i64,
}

impl Nullifier {
    /// Generate a nullifier for a spending authorization
    pub fn generate(
        credential: &Credential,
        amount: u64,
        recipient: &str,
    ) -> Result<Self> {
        // Create nullifier input: credential_id + amount + recipient + timestamp
        let verifying_key = credential.verifying_key().to_bytes();
        let amount_bytes = amount.to_le_bytes();
        let recipient_hash = hash::sha256(recipient.as_bytes());
        let timestamp = chrono::Utc::now().timestamp();

        // Hash all inputs together
        let mut input = Vec::new();
        input.extend_from_slice(&verifying_key);
        input.extend_from_slice(&amount_bytes);
        input.extend_from_slice(&recipient_hash);
        input.extend_from_slice(&timestamp.to_le_bytes());

        let value = hash::sha256(&input);

        Ok(Self {
            value,
            timestamp,
        })
    }

    /// Verify nullifier structure
    pub fn verify(&self) -> Result<()> {
        // Basic validation - in production, would check against spent nullifiers
        if self.value == [0u8; 32] {
            return Err(Error::InvalidNullifier);
        }
        Ok(())
    }

    /// Check if this nullifier has been used (would query database in production)
    pub fn is_spent(&self) -> bool {
        // Placeholder - in production, this would check a database
        false
    }
}
