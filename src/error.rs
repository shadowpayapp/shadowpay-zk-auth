use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid credential: {0}")]
    InvalidCredential(String),

    #[error("Credential expired")]
    CredentialExpired,

    #[error("Credential revoked")]
    CredentialRevoked,

    #[error("Invalid proof: {0}")]
    InvalidProof(String),

    #[error("Proof verification failed: {0}")]
    ProofVerificationFailed(String),

    #[error("Spending limit exceeded")]
    SpendingLimitExceeded,

    #[error("Double spend detected")]
    DoubleSpend,

    #[error("Invalid nullifier")]
    InvalidNullifier,

    #[error("Cryptographic error: {0}")]
    Cryptographic(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Storage error: {0}")]
    Storage(String),

    #[error("Recovery failed: {0}")]
    RecoveryFailed(String),

    #[error("Invalid challenge")]
    InvalidChallenge,

    #[error("Session expired")]
    SessionExpired,
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Serialization(e.to_string())
    }
}

impl From<bincode::Error> for Error {
    fn from(e: bincode::Error) -> Self {
        Error::Serialization(e.to_string())
    }
}
