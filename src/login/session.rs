use chrono::{DateTime, Utc, Duration};
use shadowpay_zk_auth::crypto::hash;
use shadowpay_zk_auth::error::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Challenge {
    pub value: [u8; 32],
    pub timestamp: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl Challenge {
    /// Generate a new challenge
    pub fn generate() -> Self {
        let value = hash::generate_nonce();
        let timestamp = Utc::now();
        let expires_at = timestamp + Duration::minutes(5); // 5 minute expiry

        Self {
            value,
            timestamp,
            expires_at,
        }
    }

    /// Verify challenge is valid
    pub fn verify(&self) -> Result<()> {
        if Utc::now() > self.expires_at {
            return Err(Error::InvalidChallenge);
        }
        Ok(())
    }
}

impl LoginSession {
    /// Generate a challenge for login
    pub fn generate_challenge() -> Challenge {
        Challenge::generate()
    }
}

/// A login session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginSession {
    pub session_id: [u8; 32],
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub verifying_key: [u8; 32], // Public key, not identity
}

impl LoginSession {
    /// Create a new session from a verified proof
    pub fn new(verifying_key: [u8; 32]) -> Self {
        let session_id = hash::generate_nonce();
        let created_at = Utc::now();
        let expires_at = created_at + chrono::Duration::hours(24); // 24 hour session

        Self {
            session_id,
            created_at,
            expires_at,
            verifying_key,
        }
    }

    /// Check if session is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Verify session is valid
    pub fn verify(&self) -> Result<()> {
        if self.is_expired() {
            return Err(Error::SessionExpired);
        }
        Ok(())
    }
}
