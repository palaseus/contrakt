//! Rust Multi-Signature Wallet Contract - A secure multi-sig implementation
//! This contract demonstrates:
//! - Multi-signature validation
//! - Transaction approval workflow
//! - Owner management
//! - Security features
//! - Event emission

use contrakt_sdk::{storage::Storage, events::EventLogger};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: u64,
    pub to: String,
    pub value: u64,
    pub data: Vec<u8>,
    pub executed: bool,
    pub confirmations: u64,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Owner {
    pub address: String,
    pub added_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Confirmation {
    pub owner: String,
    pub transaction_id: u64,
    pub confirmed_at: u64,
}

pub struct MultiSigWallet {
    owners: Vec<String>,
    required_confirmations: u64,
    transaction_count: u64,
    transactions: HashMap<u64, Transaction>,
    confirmations: HashMap<String, Confirmation>,
    is_owner: HashMap<String, bool>,
}

impl MultiSigWallet {
    pub fn new() -> Self {
        Self {
            owners: Vec::new(),
            required_confirmations: 0,
            transaction_count: 0,
            transactions: HashMap::new(),
            confirmations: HashMap::new(),
            is_owner: HashMap::new(),
        }
    }

    pub fn init(owners: Vec<String>, required_confirmations: u64) -> Result<Self, String> {
        if owners.is_empty() {
            return Err("At least one owner required".to_string());
        }
        if required_confirmations == 0 || required_confirmations > owners.len() as u64 {
            return Err("Invalid required confirmations".to_string());
        }

        let mut wallet = Self::new();
        wallet.owners = owners.clone();
        wallet.required_confirmations = required_confirmations;

        for owner in &owners {
            wallet.is_owner.insert(owner.clone(), true);
        }

        EventLogger::log("WalletInitialized", &serde_json::json!({
            "owners": owners,
            "required_confirmations": required_confirmations
        }));

        Ok(wallet)
    }

    pub fn submit_transaction(&mut self, to: String, value: u64, data: Vec<u8>) -> Result<u64, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can submit transactions".to_string());
        }

        let transaction_id = self.transaction_count;
        let transaction = Transaction {
            id: transaction_id,
            to,
            value,
            data,
            executed: false,
            confirmations: 0,
            created_at: chrono::Utc::now().timestamp() as u64,
        };

        self.transactions.insert(transaction_id, transaction);
        self.transaction_count += 1;

        // Auto-confirm by submitter
        self.confirm_transaction(transaction_id)?;

        EventLogger::log("TransactionSubmitted", &serde_json::json!({
            "transaction_id": transaction_id,
            "to": transaction.to,
            "value": transaction.value
        }));

        Ok(transaction_id)
    }

    pub fn confirm_transaction(&mut self, transaction_id: u64) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can confirm transactions".to_string());
        }

        let transaction = self.transactions.get_mut(&transaction_id)
            .ok_or("Transaction not found")?;

        if transaction.executed {
            return Err("Transaction already executed".to_string());
        }

        let confirmation_key = format!("{}:{}", caller, transaction_id);
        if self.confirmations.contains_key(&confirmation_key) {
            return Err("Transaction already confirmed by this owner".to_string());
        }

        let confirmation = Confirmation {
            owner: caller.clone(),
            transaction_id,
            confirmed_at: chrono::Utc::now().timestamp() as u64,
        };

        self.confirmations.insert(confirmation_key, confirmation);
        transaction.confirmations += 1;

        EventLogger::log("TransactionConfirmed", &serde_json::json!({
            "transaction_id": transaction_id,
            "owner": caller,
            "confirmations": transaction.confirmations
        }));

        Ok(true)
    }

    pub fn revoke_confirmation(&mut self, transaction_id: u64) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can revoke confirmations".to_string());
        }

        let transaction = self.transactions.get_mut(&transaction_id)
            .ok_or("Transaction not found")?;

        if transaction.executed {
            return Err("Transaction already executed".to_string());
        }

        let confirmation_key = format!("{}:{}", caller, transaction_id);
        if !self.confirmations.contains_key(&confirmation_key) {
            return Err("Transaction not confirmed by this owner".to_string());
        }

        self.confirmations.remove(&confirmation_key);
        transaction.confirmations -= 1;

        EventLogger::log("ConfirmationRevoked", &serde_json::json!({
            "transaction_id": transaction_id,
            "owner": caller
        }));

        Ok(true)
    }

    pub fn execute_transaction(&mut self, transaction_id: u64) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can execute transactions".to_string());
        }

        let transaction = self.transactions.get_mut(&transaction_id)
            .ok_or("Transaction not found")?;

        if transaction.executed {
            return Err("Transaction already executed".to_string());
        }

        if transaction.confirmations < self.required_confirmations {
            return Err("Insufficient confirmations".to_string());
        }

        // In a real implementation, this would execute the actual transaction
        transaction.executed = true;

        EventLogger::log("TransactionExecuted", &serde_json::json!({
            "transaction_id": transaction_id,
            "to": transaction.to,
            "value": transaction.value
        }));

        Ok(true)
    }

    pub fn add_owner(&mut self, new_owner: String) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can add new owners".to_string());
        }

        if self.is_owner.get(&new_owner).unwrap_or(&false) {
            return Err("Address is already an owner".to_string());
        }

        self.owners.push(new_owner.clone());
        self.is_owner.insert(new_owner.clone(), true);

        EventLogger::log("OwnerAdded", &serde_json::json!({
            "new_owner": new_owner
        }));

        Ok(true)
    }

    pub fn remove_owner(&mut self, owner_to_remove: String) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can remove owners".to_string());
        }

        if !self.is_owner.get(&owner_to_remove).unwrap_or(&false) {
            return Err("Address is not an owner".to_string());
        }

        if self.owners.len() <= 1 {
            return Err("Cannot remove the last owner".to_string());
        }

        if self.required_confirmations > (self.owners.len() - 1) as u64 {
            return Err("Cannot remove owner: would violate required confirmations".to_string());
        }

        self.owners.retain(|owner| owner != &owner_to_remove);
        self.is_owner.insert(owner_to_remove.clone(), false);

        EventLogger::log("OwnerRemoved", &serde_json::json!({
            "removed_owner": owner_to_remove
        }));

        Ok(true)
    }

    pub fn change_required_confirmations(&mut self, new_required: u64) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if !self.is_owner.get(&caller).unwrap_or(&false) {
            return Err("Only owners can change required confirmations".to_string());
        }

        if new_required == 0 || new_required > self.owners.len() as u64 {
            return Err("Invalid required confirmations".to_string());
        }

        self.required_confirmations = new_required;

        EventLogger::log("RequiredConfirmationsChanged", &serde_json::json!({
            "new_required": new_required
        }));

        Ok(true)
    }

    pub fn get_owners(&self) -> Vec<String> {
        self.owners.clone()
    }

    pub fn get_required_confirmations(&self) -> u64 {
        self.required_confirmations
    }

    pub fn get_transaction_count(&self) -> u64 {
        self.transaction_count
    }

    pub fn get_transaction(&self, transaction_id: u64) -> Option<Transaction> {
        self.transactions.get(&transaction_id).cloned()
    }

    pub fn get_confirmations(&self, transaction_id: u64) -> u64 {
        self.transactions.get(&transaction_id)
            .map(|t| t.confirmations)
            .unwrap_or(0)
    }

    pub fn is_confirmed(&self, transaction_id: u64) -> bool {
        self.get_confirmations(transaction_id) >= self.required_confirmations
    }

    pub fn is_owner_address(&self, address: String) -> bool {
        self.is_owner.get(&address).unwrap_or(&false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_creation() {
        let owners = vec!["0xowner1".to_string(), "0xowner2".to_string(), "0xowner3".to_string()];
        let wallet = MultiSigWallet::init(owners.clone(), 2).unwrap();
        
        assert_eq!(wallet.get_owners(), owners);
        assert_eq!(wallet.get_required_confirmations(), 2);
        assert_eq!(wallet.get_transaction_count(), 0);
    }

    #[test]
    fn test_add_owner() {
        let owners = vec!["0xowner1".to_string()];
        let mut wallet = MultiSigWallet::init(owners, 1).unwrap();
        
        let result = wallet.add_owner("0xowner2".to_string());
        assert!(result.is_ok());
        assert_eq!(wallet.get_owners().len(), 2);
    }

    #[test]
    fn test_submit_transaction() {
        let owners = vec!["0xowner1".to_string()];
        let mut wallet = MultiSigWallet::init(owners, 1).unwrap();
        
        let result = wallet.submit_transaction("0xrecipient".to_string(), 1000, vec![1, 2, 3]);
        assert!(result.is_ok());
        assert_eq!(wallet.get_transaction_count(), 1);
    }
}
