use sha2::{Digest, Sha256};
use zeroize::ZeroizeOnDrop;

/// Generate a commitment to a value
/// commitment = H(value || nonce)
pub fn commit(value: &[u8], nonce: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(value);
    hasher.update(nonce);
    hasher.finalize().into()
}

/// Verify a commitment
pub fn verify_commitment(value: &[u8], nonce: &[u8], commitment: &[u8; 32]) -> bool {
    let computed = commit(value, nonce);
    computed == *commitment
}

/// Commitment nonce (zeroized on drop)
#[derive(Clone, ZeroizeOnDrop)]
pub struct CommitmentNonce(pub [u8; 32]);

impl CommitmentNonce {
    /// Generate a random nonce
    pub fn generate() -> Self {
        use rand::RngCore;
        let mut nonce = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut nonce);
        Self(nonce)
    }

    /// Create from bytes
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Get the nonce bytes
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
