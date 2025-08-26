use sha2::Sha256;
use hmac::{Hmac, Mac};
use hkdf::Hkdf;

/// Simulate adapter output using deterministic hashing.
pub fn mock_adapter_output(nonce: &[u8], label: &str) -> Vec<u8> {
        use sha2::Digest;
        let mut hasher = Sha256::new();
        hasher.update(nonce);
        hasher.update(label.as_bytes());
        hasher.finalize().to_vec()
}

/// Derive a 32-byte session key from embeddings + salt.
pub fn derive_key(e1: &[u8], e2: &[u8], salt: &[u8]) -> Vec<u8> {
        let mut combined = Vec::new();
        combined.extend_from_slice(e1);
        combined.extend_from_slice(e2);

        let hk = Hkdf::<Sha256>::new(Some(salt), &combined);
        let mut okm = [0u8; 32];
        hk.expand(b"auth-key", &mut okm).expect("HKDF expand failed");
        okm.to_vec()
}

/// Generate a HMAC tag for proof of knowledge.
pub fn generate_hmac(key: &[u8], message: &[u8]) -> Vec<u8> {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).unwrap();
        mac.update(message);
        mac.finalize().into_bytes().to_vec()
}