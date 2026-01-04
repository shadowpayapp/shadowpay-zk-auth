use shadowpay_zk_auth::crypto::hash;
use shadowpay_zk_auth::error::{Error, Result};
use serde::{Deserialize, Serialize};

/// Hardware key backup for recovery
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareRecovery {
    /// Hardware key identifier hash
    pub hardware_key_hash: [u8; 32],
    /// Backup encrypted credential data
    pub encrypted_backup: Vec<u8>,
}

impl HardwareRecovery {
    /// Create a hardware recovery backup
    pub fn new(hardware_key_id: &str, encrypted_data: Vec<u8>) -> Self {
        Self {
            hardware_key_hash: hash::sha256(hardware_key_id.as_bytes()),
            encrypted_backup: encrypted_data,
        }
    }

    /// Verify hardware key matches
    pub fn verify_key(&self, hardware_key_id: &str) -> bool {
        let key_hash = hash::sha256(hardware_key_id.as_bytes());
        key_hash == self.hardware_key_hash
    }

    /// Recover credential from backup (would decrypt in production)
    pub fn recover(&self, hardware_key_id: &str) -> Result<Vec<u8>> {
        if !self.verify_key(hardware_key_id) {
            return Err(Error::RecoveryFailed("Invalid hardware key".to_string()));
        }

        // TODO: Decrypt encrypted_backup using hardware key
        // For now, return the encrypted data
        Ok(self.encrypted_backup.clone())
    }
}
