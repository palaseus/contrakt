//! Advanced cryptographic functions for smart contracts

use sha2::{Sha256, Sha512, Digest};
use sha3::{Keccak256, Keccak512};
use blake2::{Blake2b, Blake2s};
use ripemd::Ripemd160;
use anyhow::Result;

/// Advanced cryptographic functions for smart contracts
pub struct Crypto;

impl Crypto {
    /// Compute SHA256 hash of input data
    pub fn sha256(input: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute SHA512 hash of input data
    pub fn sha512(input: &[u8]) -> [u8; 64] {
        let mut hasher = Sha512::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute Keccak256 hash of input data (Ethereum-style)
    pub fn keccak256(input: &[u8]) -> [u8; 32] {
        let mut hasher = Keccak256::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute Keccak512 hash of input data
    pub fn keccak512(input: &[u8]) -> [u8; 64] {
        let mut hasher = Keccak512::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute Blake2b hash of input data
    pub fn blake2b(input: &[u8]) -> [u8; 64] {
        let mut hasher = Blake2b::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute Blake2s hash of input data
    pub fn blake2s(input: &[u8]) -> [u8; 32] {
        let mut hasher = Blake2s::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute RIPEMD160 hash of input data
    pub fn ripemd160(input: &[u8]) -> [u8; 20] {
        let mut hasher = Ripemd160::new();
        hasher.update(input);
        hasher.finalize().into()
    }
    
    /// Compute double SHA256 hash (Bitcoin-style)
    pub fn double_sha256(input: &[u8]) -> [u8; 32] {
        let first_hash = Crypto::sha256(input);
        Crypto::sha256(&first_hash)
    }
    
    /// Compute hash160 (RIPEMD160 of SHA256)
    pub fn hash160(input: &[u8]) -> [u8; 20] {
        let sha256_hash = Crypto::sha256(input);
        Crypto::ripemd160(&sha256_hash)
    }
    
    /// Generate a random 32-byte value
    pub fn random_bytes() -> [u8; 32] {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let mut bytes = [0u8; 32];
        rng.fill(&mut bytes);
        bytes
    }
    
    /// Generate a random 64-byte value
    pub fn random_bytes_64() -> [u8; 64] {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let mut bytes = [0u8; 64];
        rng.fill(&mut bytes);
        bytes
    }
    
    /// Compute Merkle root from a list of hashes
    pub fn merkle_root(hashes: &[[u8; 32]]) -> [u8; 32] {
        if hashes.is_empty() {
            return [0u8; 32];
        }
        if hashes.len() == 1 {
            return hashes[0];
        }
        
        let mut current_level = hashes.to_vec();
        
        while current_level.len() > 1 {
            let mut next_level = Vec::new();
            
            for i in (0..current_level.len()).step_by(2) {
                let left = &current_level[i];
                let right = if i + 1 < current_level.len() {
                    &current_level[i + 1]
                } else {
                    &current_level[i]
                };
                
                let mut combined = Vec::new();
                combined.extend_from_slice(left);
                combined.extend_from_slice(right);
                
                let hash = Crypto::sha256(&combined);
                next_level.push(hash);
            }
            
            current_level = next_level;
        }
        
        current_level[0]
    }
    
    /// Verify a Merkle proof
    pub fn verify_merkle_proof(
        leaf: &[u8; 32],
        proof: &[[u8; 32]],
        root: &[u8; 32],
        index: usize,
    ) -> bool {
        let mut current = *leaf;
        let mut current_index = index;
        
        for sibling in proof {
            let mut combined = Vec::new();
            if current_index % 2 == 0 {
                combined.extend_from_slice(&current);
                combined.extend_from_slice(sibling);
            } else {
                combined.extend_from_slice(sibling);
                combined.extend_from_slice(&current);
            }
            
            current = Crypto::sha256(&combined);
            current_index /= 2;
        }
        
        current == *root
    }
}

/// Digital signature functionality
pub struct Signature;

impl Signature {
    /// Sign data with a private key (simplified implementation)
    pub fn sign(private_key: &[u8], data: &[u8]) -> Result<[u8; 64]> {
        // This is a simplified implementation
        // In a real system, you would use proper cryptographic libraries
        let mut signature = [0u8; 64];
        let hash = Crypto::sha256(data);
        
        // Simple XOR-based "signature" for demonstration
        for i in 0..32 {
            signature[i] = private_key[i % private_key.len()] ^ hash[i];
        }
        for i in 32..64 {
            signature[i] = private_key[i % private_key.len()] ^ hash[i - 32];
        }
        
        Ok(signature)
    }
    
    /// Verify a signature
    pub fn verify(public_key: &[u8], data: &[u8], signature: &[u8; 64]) -> bool {
        // This is a simplified implementation
        // In a real system, you would use proper cryptographic libraries
        let hash = Crypto::sha256(data);
        
        // Simple verification for demonstration
        for i in 0..32 {
            if signature[i] != (public_key[i % public_key.len()] ^ hash[i]) {
                return false;
            }
        }
        for i in 32..64 {
            if signature[i] != (public_key[i % public_key.len()] ^ hash[i - 32]) {
                return false;
            }
        }
        
        true
    }
}

/// Key pair generation and management
pub struct KeyPair {
    pub private_key: [u8; 32],
    pub public_key: [u8; 32],
}

impl KeyPair {
    /// Generate a new key pair
    pub fn new() -> Self {
        let private_key = Crypto::random_bytes();
        let public_key = Crypto::sha256(&private_key);
        
        Self {
            private_key,
            public_key,
        }
    }
    
    /// Create a key pair from a private key
    pub fn from_private_key(private_key: [u8; 32]) -> Self {
        let public_key = Crypto::sha256(&private_key);
        
        Self {
            private_key,
            public_key,
        }
    }
    
    /// Sign data with this key pair
    pub fn sign(&self, data: &[u8]) -> Result<[u8; 64]> {
        Signature::sign(&self.private_key, data)
    }
    
    /// Verify a signature with this key pair
    pub fn verify(&self, data: &[u8], signature: &[u8; 64]) -> bool {
        Signature::verify(&self.public_key, data, signature)
    }
}

/// Address generation and validation
pub struct Address;

impl Address {
    /// Generate an address from a public key
    pub fn from_public_key(public_key: &[u8; 32]) -> String {
        let hash = Crypto::hash160(public_key);
        format!("0x{}", hex::encode(hash))
    }
    
    /// Validate an address format
    pub fn is_valid(address: &str) -> bool {
        if !address.starts_with("0x") {
            return false;
        }
        
        let hex_part = &address[2..];
        if hex_part.len() != 40 {
            return false;
        }
        
        hex_part.chars().all(|c| c.is_ascii_hexdigit())
    }
    
    /// Generate a checksum address
    pub fn with_checksum(public_key: &[u8; 32]) -> String {
        let hash = Crypto::hash160(public_key);
        let address = format!("0x{}", hex::encode(hash));
        
        // Simple checksum implementation
        let checksum = Crypto::sha256(address.as_bytes());
        let checksum_hex = hex::encode(&checksum[..4]);
        
        format!("0x{}{}", hex::encode(hash), checksum_hex)
    }
}

/// Cryptographic utilities
pub struct CryptoUtils;

impl CryptoUtils {
    /// Convert bytes to hex string
    pub fn to_hex(bytes: &[u8]) -> String {
        hex::encode(bytes)
    }
    
    /// Convert hex string to bytes
    pub fn from_hex(hex: &str) -> Result<Vec<u8>> {
        hex::decode(hex).map_err(|e| anyhow::anyhow!("Invalid hex: {}", e))
    }
    
    /// Compare two byte arrays in constant time
    pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        
        let mut result = 0u8;
        for (x, y) in a.iter().zip(b.iter()) {
            result |= x ^ y;
        }
        
        result == 0
    }
    
    /// Generate a secure random seed
    pub fn secure_random_seed() -> [u8; 32] {
        Crypto::random_bytes()
    }
    
    /// Derive a key from a password using PBKDF2
    pub fn derive_key(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
        // Simplified key derivation for demonstration
        let mut key = [0u8; 32];
        let mut hash = Crypto::sha256(password);
        
        for _ in 0..iterations {
            let mut combined = Vec::new();
            combined.extend_from_slice(&hash);
            combined.extend_from_slice(salt);
            hash = Crypto::sha256(&combined);
        }
        
        key.copy_from_slice(&hash);
        key
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sha256() {
        let input = b"hello world";
        let hash = Crypto::sha256(input);
        assert_eq!(hash.len(), 32);
        
        // Test that same input produces same hash
        let hash2 = Crypto::sha256(input);
        assert_eq!(hash, hash2);
    }
    
    #[test]
    fn test_keccak256() {
        let input = b"hello world";
        let hash = Crypto::keccak256(input);
        assert_eq!(hash.len(), 32);
    }
    
    #[test]
    fn test_blake2b() {
        let input = b"hello world";
        let hash = Crypto::blake2b(input);
        assert_eq!(hash.len(), 64);
    }
    
    #[test]
    fn test_double_sha256() {
        let input = b"hello world";
        let hash = Crypto::double_sha256(input);
        assert_eq!(hash.len(), 32);
    }
    
    #[test]
    fn test_hash160() {
        let input = b"hello world";
        let hash = Crypto::hash160(input);
        assert_eq!(hash.len(), 20);
    }
    
    #[test]
    fn test_merkle_root() {
        let hashes = vec![
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            [4u8; 32],
        ];
        let root = Crypto::merkle_root(&hashes);
        assert_eq!(root.len(), 32);
    }
    
    #[test]
    fn test_key_pair() {
        let keypair = KeyPair::new();
        assert_eq!(keypair.private_key.len(), 32);
        assert_eq!(keypair.public_key.len(), 32);
        
        let data = b"test data";
        let signature = keypair.sign(data).unwrap();
        assert!(keypair.verify(data, &signature));
    }
    
    #[test]
    fn test_address_generation() {
        let keypair = KeyPair::new();
        let address = Address::from_public_key(&keypair.public_key);
        assert!(address.starts_with("0x"));
        assert_eq!(address.len(), 42);
        
        assert!(Address::is_valid(&address));
        assert!(!Address::is_valid("invalid"));
    }
    
    #[test]
    fn test_crypto_utils() {
        let bytes = b"hello world";
        let hex = CryptoUtils::to_hex(bytes);
        let decoded = CryptoUtils::from_hex(&hex).unwrap();
        assert_eq!(bytes, decoded.as_slice());
        
        assert!(CryptoUtils::constant_time_eq(b"hello", b"hello"));
        assert!(!CryptoUtils::constant_time_eq(b"hello", b"world"));
    }
}