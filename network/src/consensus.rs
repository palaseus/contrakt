//! Proof-of-Authority consensus mechanism

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use anyhow::Result;
use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use crate::messages::*;

/// Proof-of-Authority consensus implementation
pub struct PoAConsensus {
    /// Validator set (authorized block producers)
    validators: HashMap<String, VerifyingKey>,
    /// Current validator index for round-robin selection
    current_validator_index: usize,
    /// Block time in seconds
    block_time: u64,
    /// Last block timestamp
    last_block_time: u64,
}

impl PoAConsensus {
    /// Create a new PoA consensus instance
    pub fn new(validators: Vec<(String, VerifyingKey)>, block_time: u64) -> Self {
        let validators_map: HashMap<String, VerifyingKey> = validators.into_iter().collect();
        
        Self {
            validators: validators_map,
            current_validator_index: 0,
            block_time,
            last_block_time: 0,
        }
    }
    
    /// Add a new validator
    pub fn add_validator(&mut self, id: String, public_key: VerifyingKey) {
        self.validators.insert(id, public_key);
    }
    
    /// Remove a validator
    pub fn remove_validator(&mut self, id: &str) -> bool {
        self.validators.remove(id).is_some()
    }
    
    /// Get the current validator for the next block
    pub fn get_current_validator(&self) -> Option<&String> {
        let validator_ids: Vec<&String> = self.validators.keys().collect();
        if validator_ids.is_empty() {
            return None;
        }
        
        let index = self.current_validator_index % validator_ids.len();
        Some(validator_ids[index])
    }
    
    /// Check if it's time to produce a new block
    pub fn should_produce_block(&self) -> bool {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        current_time >= self.last_block_time + self.block_time
    }
    
    /// Update the last block time
    pub fn update_last_block_time(&mut self) {
        self.last_block_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }
    
    /// Move to the next validator (round-robin)
    pub fn next_validator(&mut self) {
        if !self.validators.is_empty() {
            self.current_validator_index = (self.current_validator_index + 1) % self.validators.len();
        }
    }
    
    /// Create a new block proposal
    pub fn propose_block(
        &mut self,
        transactions: Vec<Transaction>,
        parent_hash: String,
        state_root: String,
        proposer_id: String,
        proposer_key: &SigningKey,
    ) -> Result<Block> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // Create block header
        let header = BlockHeader {
            number: 0, // TODO: Get from blockchain state
            parent_hash,
            state_root,
            transactions_root: self.calculate_transactions_root(&transactions),
            events_root: "".to_string(), // TODO: Calculate events root
            timestamp: current_time,
            validator: proposer_id.clone(),
            signature: "".to_string(), // Will be set after signing
        };
        
        // Create block
        let mut block = Block {
            header,
            transactions,
            events: Vec::new(), // TODO: Collect events from transactions
        };
        
        // Sign the block
        let block_hash = self.calculate_block_hash(&block);
        let signature = proposer_key.sign(&block_hash.as_bytes());
        block.header.signature = hex::encode(signature.to_bytes());
        
        // Update validator rotation
        self.next_validator();
        self.update_last_block_time();
        
        Ok(block)
    }
    
    /// Verify a block's signature
    pub fn verify_block(&self, block: &Block) -> Result<bool> {
        // Get the validator's public key
        let validator_key = self.validators.get(&block.header.validator)
            .ok_or_else(|| anyhow::anyhow!("Unknown validator: {}", block.header.validator))?;
        
        // Calculate block hash
        let block_hash = self.calculate_block_hash(block);
        
        // Verify signature
        let signature_bytes = hex::decode(&block.header.signature)
            .map_err(|e| anyhow::anyhow!("Invalid signature hex: {}", e))?;
        
        if signature_bytes.len() != 64 {
            return Err(anyhow::anyhow!("Invalid signature length"));
        }
        
        let mut signature_array = [0u8; 64];
        signature_array.copy_from_slice(&signature_bytes);
        let signature = Signature::from_bytes(&signature_array);
        
        Ok(validator_key.verify(&block_hash.as_bytes(), &signature).is_ok())
    }
    
    /// Calculate transactions root (simplified)
    fn calculate_transactions_root(&self, transactions: &[Transaction]) -> String {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        for tx in transactions {
            hasher.update(tx.id.as_bytes());
        }
        hex::encode(hasher.finalize())
    }
    
    /// Calculate block hash
    fn calculate_block_hash(&self, block: &Block) -> String {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        hasher.update(block.header.number.to_le_bytes());
        hasher.update(block.header.parent_hash.as_bytes());
        hasher.update(block.header.state_root.as_bytes());
        hasher.update(block.header.transactions_root.as_bytes());
        hasher.update(block.header.timestamp.to_le_bytes());
        hasher.update(block.header.validator.as_bytes());
        
        hex::encode(hasher.finalize())
    }
    
    /// Get validator set
    pub fn get_validators(&self) -> &HashMap<String, VerifyingKey> {
        &self.validators
    }
    
    /// Check if a peer is a validator
    pub fn is_validator(&self, peer_id: &str) -> bool {
        self.validators.contains_key(peer_id)
    }
    
    /// Get consensus statistics
    pub fn get_stats(&self) -> ConsensusStats {
        ConsensusStats {
            total_validators: self.validators.len(),
            current_validator: self.get_current_validator().cloned(),
            block_time: self.block_time,
            last_block_time: self.last_block_time,
        }
    }
}

/// Consensus statistics
#[derive(Debug, Clone)]
pub struct ConsensusStats {
    pub total_validators: usize,
    pub current_validator: Option<String>,
    pub block_time: u64,
    pub last_block_time: u64,
}

/// Consensus event types
#[derive(Debug, Clone)]
pub enum ConsensusEvent {
    /// New block proposed
    BlockProposed {
        block: Block,
        proposer: String,
    },
    /// Block validated
    BlockValidated {
        block_hash: String,
        validator: String,
    },
    /// Validator added
    ValidatorAdded {
        validator_id: String,
        public_key: String,
    },
    /// Validator removed
    ValidatorRemoved {
        validator_id: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_consensus_creation() {
        let validators = vec![
            ("validator1".to_string(), {
                let signing_key = SigningKey::from_bytes(&[0u8; 32]);
                VerifyingKey::from(&signing_key)
            }),
            ("validator2".to_string(), {
                let signing_key = SigningKey::from_bytes(&[1u8; 32]);
                VerifyingKey::from(&signing_key)
            }),
        ];
        
        let consensus = PoAConsensus::new(validators, 10);
        assert_eq!(consensus.get_validators().len(), 2);
    }
    
    #[test]
    fn test_validator_rotation() {
        let validators = vec![
            ("validator1".to_string(), {
                let signing_key = SigningKey::from_bytes(&[0u8; 32]);
                VerifyingKey::from(&signing_key)
            }),
            ("validator2".to_string(), {
                let signing_key = SigningKey::from_bytes(&[1u8; 32]);
                VerifyingKey::from(&signing_key)
            }),
        ];
        
        let mut consensus = PoAConsensus::new(validators, 10);
        
        let first_validator = consensus.get_current_validator().unwrap().clone();
        consensus.next_validator();
        let second_validator = consensus.get_current_validator().unwrap().clone();
        
        assert_ne!(first_validator, second_validator);
    }
}