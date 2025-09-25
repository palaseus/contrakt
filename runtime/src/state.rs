//! Blockchain state management

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;

/// Account in the blockchain state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub address: String,
    pub balance: u64,
    pub nonce: u64,
    pub code: Option<Vec<u8>>,
}

impl Account {
    pub fn new(address: String) -> Self {
        Self {
            address,
            balance: 0,
            nonce: 0,
            code: None,
        }
    }
    
    pub fn is_contract(&self) -> bool {
        self.code.is_some()
    }
}

/// Storage for contract state
#[derive(Debug, Clone, Default)]
pub struct Storage {
    data: HashMap<String, Vec<u8>>,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }
    
    pub fn get(&self, key: &str) -> Option<&Vec<u8>> {
        self.data.get(key)
    }
    
    pub fn set(&mut self, key: String, value: Vec<u8>) {
        self.data.insert(key, value);
    }
    
    pub fn remove(&mut self, key: &str) -> Option<Vec<u8>> {
        self.data.remove(key)
    }
    
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }
}

/// Blockchain state
#[derive(Debug, Clone)]
pub struct State {
    accounts: HashMap<String, Account>,
    storage: HashMap<String, Storage>, // contract_id -> storage
    events: Vec<Event>,
}

/// Event emitted by contracts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub contract_id: String,
    pub event_type: String,
    pub data: serde_json::Value,
    pub block_number: u64,
    pub transaction_index: u32,
}

impl State {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
            storage: HashMap::new(),
            events: Vec::new(),
        }
    }
    
    /// Get or create an account
    pub fn get_or_create_account(&mut self, address: &str) -> &mut Account {
        if !self.accounts.contains_key(address) {
            self.accounts.insert(address.to_string(), Account::new(address.to_string()));
        }
        self.accounts.get_mut(address).unwrap()
    }
    
    /// Get account by address
    pub fn get_account(&self, address: &str) -> Option<&Account> {
        self.accounts.get(address)
    }
    
    /// Deploy a contract
    pub fn deploy_contract(&mut self, address: &str, code: Vec<u8>) -> Result<()> {
        let account = self.get_or_create_account(address);
        account.code = Some(code);
        self.storage.insert(address.to_string(), Storage::new());
        Ok(())
    }
    
    /// Get contract storage
    pub fn get_storage(&self, contract_id: &str) -> Option<&Storage> {
        self.storage.get(contract_id)
    }
    
    /// Get mutable contract storage
    pub fn get_storage_mut(&mut self, contract_id: &str) -> Option<&mut Storage> {
        self.storage.get_mut(contract_id)
    }
    
    /// Add an event
    pub fn add_event(&mut self, event: Event) {
        self.events.push(event);
    }
    
    /// Get all events
    pub fn get_events(&self) -> &[Event] {
        &self.events
    }
    
    /// Get events for a specific contract
    pub fn get_contract_events(&self, contract_id: &str) -> Vec<&Event> {
        self.events
            .iter()
            .filter(|e| e.contract_id == contract_id)
            .collect()
    }
}
