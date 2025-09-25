//! Modular consensus framework for Contrakt

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use rand::Rng;
use sha2::{Sha256, Digest};

/// Consensus trait for different consensus algorithms
pub trait ConsensusAlgorithm: Send + Sync {
    /// Initialize the consensus algorithm
    fn initialize(&mut self, config: ConsensusConfig) -> Result<()>;
    
    /// Propose a new block
    fn propose_block(&mut self, transactions: Vec<Transaction>) -> Result<Block>;
    
    /// Validate a block
    fn validate_block(&self, block: &Block) -> Result<bool>;
    
    /// Get the current validator set
    fn get_validators(&self) -> Vec<Validator>;
    
    /// Add a validator
    fn add_validator(&mut self, validator: Validator) -> Result<()>;
    
    /// Remove a validator
    fn remove_validator(&mut self, validator_id: &str) -> Result<()>;
    
    /// Get consensus status
    fn get_status(&self) -> ConsensusStatus;
}

/// Consensus configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusConfig {
    pub algorithm: ConsensusType,
    pub block_time_ms: u64,
    pub max_validators: usize,
    pub min_validators: usize,
    pub stake_required: u64,
    pub slashing_penalty: u64,
}

/// Consensus algorithm types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusType {
    ProofOfAuthority,
    ProofOfStake,
    ProofOfWork,
    DelegatedProofOfStake,
}

/// Validator information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    pub id: String,
    pub public_key: Vec<u8>,
    pub stake: u64,
    pub reputation: f64,
    pub is_active: bool,
    pub last_activity: u64,
}

/// Block structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub number: u64,
    pub hash: String,
    pub previous_hash: String,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub validator: String,
    pub signature: Vec<u8>,
    pub state_root: String,
}

/// Transaction structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub gas_limit: u64,
    pub gas_price: u64,
    pub data: Vec<u8>,
    pub signature: Vec<u8>,
    pub timestamp: u64,
}

/// Consensus status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusStatus {
    pub current_block: u64,
    pub active_validators: usize,
    pub total_stake: u64,
    pub consensus_reached: bool,
    pub last_block_time: u64,
    pub next_block_time: u64,
}

/// Proof of Authority consensus
pub struct ProofOfAuthority {
    validators: Vec<Validator>,
    current_validator_index: usize,
    config: ConsensusConfig,
    status: ConsensusStatus,
}

impl ProofOfAuthority {
    pub fn new() -> Self {
        Self {
            validators: Vec::new(),
            current_validator_index: 0,
            config: ConsensusConfig::default_poa(),
            status: ConsensusStatus::default(),
        }
    }
}

impl ConsensusAlgorithm for ProofOfAuthority {
    fn initialize(&mut self, config: ConsensusConfig) -> Result<()> {
        self.config = config;
        self.status = ConsensusStatus::default();
        Ok(())
    }
    
    fn propose_block(&mut self, transactions: Vec<Transaction>) -> Result<Block> {
        if self.validators.is_empty() {
            return Err(anyhow::anyhow!("No validators available"));
        }
        
        let validator = &self.validators[self.current_validator_index];
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let block = Block {
            number: self.status.current_block + 1,
            hash: String::new(), // Will be calculated
            previous_hash: String::new(), // Will be set
            timestamp,
            transactions,
            validator: validator.id.clone(),
            signature: Vec::new(), // Will be calculated
            state_root: String::new(), // Will be calculated
        };
        
        // Rotate to next validator
        self.current_validator_index = (self.current_validator_index + 1) % self.validators.len();
        
        Ok(block)
    }
    
    fn validate_block(&self, block: &Block) -> Result<bool> {
        // Check if validator is authorized
        let validator = self.validators.iter()
            .find(|v| v.id == block.validator)
            .ok_or_else(|| anyhow::anyhow!("Unknown validator"))?;
        
        if !validator.is_active {
            return Ok(false);
        }
        
        // Check timestamp (within reasonable bounds)
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        if block.timestamp > current_time + 10 || block.timestamp < current_time - 10 {
            return Ok(false);
        }
        
        // Validate transactions
        for tx in &block.transactions {
            if !self.validate_transaction(tx)? {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
    
    fn get_validators(&self) -> Vec<Validator> {
        self.validators.clone()
    }
    
    fn add_validator(&mut self, validator: Validator) -> Result<()> {
        if self.validators.len() >= self.config.max_validators {
            return Err(anyhow::anyhow!("Maximum validators reached"));
        }
        
        self.validators.push(validator);
        Ok(())
    }
    
    fn remove_validator(&mut self, validator_id: &str) -> Result<()> {
        if self.validators.len() <= self.config.min_validators {
            return Err(anyhow::anyhow!("Cannot remove validator: minimum validators required"));
        }
        
        self.validators.retain(|v| v.id != validator_id);
        Ok(())
    }
    
    fn get_status(&self) -> ConsensusStatus {
        self.status.clone()
    }
}

impl ProofOfAuthority {
    fn validate_transaction(&self, tx: &Transaction) -> Result<bool> {
        // Basic transaction validation
        if tx.amount == 0 {
            return Ok(false);
        }
        
        if tx.gas_limit == 0 {
            return Ok(false);
        }
        
        // Check signature (simplified)
        if tx.signature.is_empty() {
            return Ok(false);
        }
        
        Ok(true)
    }
}

/// Proof of Stake consensus
pub struct ProofOfStake {
    validators: Vec<Validator>,
    stakes: HashMap<String, u64>,
    config: ConsensusConfig,
    status: ConsensusStatus,
}

impl ProofOfStake {
    pub fn new() -> Self {
        Self {
            validators: Vec::new(),
            stakes: HashMap::new(),
            config: ConsensusConfig::default_pos(),
            status: ConsensusStatus::default(),
        }
    }
    
    fn select_validator(&self) -> Option<&Validator> {
        if self.validators.is_empty() {
            return None;
        }
        
        let total_stake: u64 = self.validators.iter()
            .map(|v| v.stake)
            .sum();
        
        if total_stake == 0 {
            return None;
        }
        
        let mut rng = rand::thread_rng();
        let random_stake = rng.gen_range(0..total_stake);
        
        let mut current_stake = 0;
        for validator in &self.validators {
            current_stake += validator.stake;
            if random_stake < current_stake {
                return Some(validator);
            }
        }
        
        self.validators.last()
    }
}

impl ConsensusAlgorithm for ProofOfStake {
    fn initialize(&mut self, config: ConsensusConfig) -> Result<()> {
        self.config = config;
        self.status = ConsensusStatus::default();
        Ok(())
    }
    
    fn propose_block(&mut self, transactions: Vec<Transaction>) -> Result<Block> {
        let validator = self.select_validator()
            .ok_or_else(|| anyhow::anyhow!("No validators available"))?;
        
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let block = Block {
            number: self.status.current_block + 1,
            hash: String::new(),
            previous_hash: String::new(),
            timestamp,
            transactions,
            validator: validator.id.clone(),
            signature: Vec::new(),
            state_root: String::new(),
        };
        
        Ok(block)
    }
    
    fn validate_block(&self, block: &Block) -> Result<bool> {
        let validator = self.validators.iter()
            .find(|v| v.id == block.validator)
            .ok_or_else(|| anyhow::anyhow!("Unknown validator"))?;
        
        if !validator.is_active {
            return Ok(false);
        }
        
        if validator.stake < self.config.stake_required {
            return Ok(false);
        }
        
        // Validate transactions
        for tx in &block.transactions {
            if !self.validate_transaction(tx)? {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
    
    fn get_validators(&self) -> Vec<Validator> {
        self.validators.clone()
    }
    
    fn add_validator(&mut self, validator: Validator) -> Result<()> {
        if validator.stake < self.config.stake_required {
            return Err(anyhow::anyhow!("Insufficient stake"));
        }
        
        if self.validators.len() >= self.config.max_validators {
            return Err(anyhow::anyhow!("Maximum validators reached"));
        }
        
        self.validators.push(validator);
        Ok(())
    }
    
    fn remove_validator(&mut self, validator_id: &str) -> Result<()> {
        if self.validators.len() <= self.config.min_validators {
            return Err(anyhow::anyhow!("Cannot remove validator: minimum validators required"));
        }
        
        self.validators.retain(|v| v.id != validator_id);
        self.stakes.remove(validator_id);
        Ok(())
    }
    
    fn get_status(&self) -> ConsensusStatus {
        self.status.clone()
    }
}

impl ProofOfStake {
    fn validate_transaction(&self, tx: &Transaction) -> Result<bool> {
        if tx.amount == 0 {
            return Ok(false);
        }
        
        if tx.gas_limit == 0 {
            return Ok(false);
        }
        
        if tx.signature.is_empty() {
            return Ok(false);
        }
        
        Ok(true)
    }
}

/// Proof of Work consensus
pub struct ProofOfWork {
    validators: Vec<Validator>,
    difficulty: u32,
    config: ConsensusConfig,
    status: ConsensusStatus,
}

impl ProofOfWork {
    pub fn new() -> Self {
        Self {
            validators: Vec::new(),
            difficulty: 4, // Number of leading zeros required
            config: ConsensusConfig::default_pow(),
            status: ConsensusStatus::default(),
        }
    }
    
    fn mine_block(&self, block: &mut Block) -> Result<()> {
        let mut nonce = 0u64;
        let target = "0".repeat(self.difficulty as usize);
        
        loop {
            let data = format!("{}{}{}{}", 
                block.number, 
                block.previous_hash, 
                block.timestamp, 
                nonce
            );
            
            let mut hasher = Sha256::new();
            hasher.update(data.as_bytes());
            let hash = hasher.finalize();
            let hash_hex = hex::encode(hash);
            
            if hash_hex.starts_with(&target) {
                block.hash = hash_hex;
                break;
            }
            
            nonce += 1;
            if nonce % 100000 == 0 {
                // Check if we should stop mining (timeout)
                return Err(anyhow::anyhow!("Mining timeout"));
            }
        }
        
        Ok(())
    }
}

impl ConsensusAlgorithm for ProofOfWork {
    fn initialize(&mut self, config: ConsensusConfig) -> Result<()> {
        self.config = config;
        self.status = ConsensusStatus::default();
        Ok(())
    }
    
    fn propose_block(&mut self, transactions: Vec<Transaction>) -> Result<Block> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let mut block = Block {
            number: self.status.current_block + 1,
            hash: String::new(),
            previous_hash: String::new(),
            timestamp,
            transactions,
            validator: "miner".to_string(),
            signature: Vec::new(),
            state_root: String::new(),
        };
        
        self.mine_block(&mut block)?;
        
        Ok(block)
    }
    
    fn validate_block(&self, block: &Block) -> Result<bool> {
        // Verify proof of work
        let data = format!("{}{}{}{}", 
            block.number, 
            block.previous_hash, 
            block.timestamp, 
            0 // Nonce would be extracted from block
        );
        
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        let hash = hasher.finalize();
        let hash_hex = hex::encode(hash);
        let target = "0".repeat(self.difficulty as usize);
        
        if !hash_hex.starts_with(&target) {
            return Ok(false);
        }
        
        // Validate transactions
        for tx in &block.transactions {
            if !self.validate_transaction(tx)? {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
    
    fn get_validators(&self) -> Vec<Validator> {
        self.validators.clone()
    }
    
    fn add_validator(&mut self, validator: Validator) -> Result<()> {
        self.validators.push(validator);
        Ok(())
    }
    
    fn remove_validator(&mut self, validator_id: &str) -> Result<()> {
        self.validators.retain(|v| v.id != validator_id);
        Ok(())
    }
    
    fn get_status(&self) -> ConsensusStatus {
        self.status.clone()
    }
}

impl ProofOfWork {
    fn validate_transaction(&self, tx: &Transaction) -> Result<bool> {
        if tx.amount == 0 {
            return Ok(false);
        }
        
        if tx.gas_limit == 0 {
            return Ok(false);
        }
        
        if tx.signature.is_empty() {
            return Ok(false);
        }
        
        Ok(true)
    }
}

/// Consensus factory for creating consensus algorithms
pub struct ConsensusFactory;

impl ConsensusFactory {
    pub fn create_consensus(consensus_type: ConsensusType) -> Box<dyn ConsensusAlgorithm> {
        match consensus_type {
            ConsensusType::ProofOfAuthority => Box::new(ProofOfAuthority::new()),
            ConsensusType::ProofOfStake => Box::new(ProofOfStake::new()),
            ConsensusType::ProofOfWork => Box::new(ProofOfWork::new()),
            ConsensusType::DelegatedProofOfStake => Box::new(ProofOfStake::new()), // Simplified
        }
    }
}

impl Default for ConsensusConfig {
    fn default() -> Self {
        Self::default_poa()
    }
}

impl ConsensusConfig {
    pub fn default_poa() -> Self {
        Self {
            algorithm: ConsensusType::ProofOfAuthority,
            block_time_ms: 10000,
            max_validators: 21,
            min_validators: 3,
            stake_required: 0,
            slashing_penalty: 0,
        }
    }
    
    pub fn default_pos() -> Self {
        Self {
            algorithm: ConsensusType::ProofOfStake,
            block_time_ms: 15000,
            max_validators: 100,
            min_validators: 5,
            stake_required: 1000000,
            slashing_penalty: 100000,
        }
    }
    
    pub fn default_pow() -> Self {
        Self {
            algorithm: ConsensusType::ProofOfWork,
            block_time_ms: 60000,
            max_validators: 1000,
            min_validators: 1,
            stake_required: 0,
            slashing_penalty: 0,
        }
    }
}

impl Default for ConsensusStatus {
    fn default() -> Self {
        Self {
            current_block: 0,
            active_validators: 0,
            total_stake: 0,
            consensus_reached: false,
            last_block_time: 0,
            next_block_time: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_poa_consensus() {
        let mut poa = ProofOfAuthority::new();
        let config = ConsensusConfig::default_poa();
        assert!(poa.initialize(config).is_ok());
    }
    
    #[test]
    fn test_pos_consensus() {
        let mut pos = ProofOfStake::new();
        let config = ConsensusConfig::default_pos();
        assert!(pos.initialize(config).is_ok());
    }
    
    #[test]
    fn test_pow_consensus() {
        let mut pow = ProofOfWork::new();
        let config = ConsensusConfig::default_pow();
        assert!(pow.initialize(config).is_ok());
    }
    
    #[test]
    fn test_consensus_factory() {
        let poa = ConsensusFactory::create_consensus(ConsensusType::ProofOfAuthority);
        let pos = ConsensusFactory::create_consensus(ConsensusType::ProofOfStake);
        let pow = ConsensusFactory::create_consensus(ConsensusType::ProofOfWork);
        
        assert!(poa.get_validators().is_empty());
        assert!(pos.get_validators().is_empty());
        assert!(pow.get_validators().is_empty());
    }
}
