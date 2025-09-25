//! Rust ERC20 Token Contract - A comprehensive token implementation
//! This contract demonstrates:
//! - Token economics
//! - Transfer mechanics
//! - Approval system
//! - Minting and burning
//! - Access control
//! - Event emission

use contrakt_sdk::{storage::Storage, events::EventLogger};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenState {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: u64,
    pub owner: String,
    pub paused: bool,
    pub minting_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Balance {
    pub amount: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Allowance {
    pub amount: u64,
}

pub struct TokenContract {
    state: TokenState,
    balances: HashMap<String, Balance>,
    allowances: HashMap<String, Allowance>,
    frozen_accounts: Vec<String>,
    blacklisted_accounts: Vec<String>,
}

impl TokenContract {
    pub fn new() -> Self {
        let state = Storage::get_typed::<TokenState>("token_state")
            .unwrap_or(TokenState {
                name: "".to_string(),
                symbol: "".to_string(),
                decimals: 18,
                total_supply: 0,
                owner: "".to_string(),
                paused: false,
                minting_enabled: false,
            });

        Self {
            state,
            balances: HashMap::new(),
            allowances: HashMap::new(),
            frozen_accounts: Vec::new(),
            blacklisted_accounts: Vec::new(),
        }
    }

    pub fn init(
        name: String,
        symbol: String,
        decimals: u8,
        initial_supply: u64,
        owner: String,
    ) -> Result<Self, String> {
        let mut token = Self::new();
        
        if token.state.owner != "" {
            return Err("Token already initialized".to_string());
        }

        token.state.name = name.clone();
        token.state.symbol = symbol.clone();
        token.state.decimals = decimals;
        token.state.total_supply = initial_supply;
        token.state.owner = owner.clone();
        token.state.minting_enabled = true;

        // Mint initial supply to owner
        token.balances.insert(owner.clone(), Balance { amount: initial_supply });

        Storage::set_typed("token_state", &token.state);

        EventLogger::log("TokenInitialized", &serde_json::json!({
            "name": name,
            "symbol": symbol,
            "decimals": decimals,
            "initial_supply": initial_supply,
            "owner": owner
        }));

        Ok(token)
    }

    pub fn transfer(&mut self, to: String, amount: u64) -> Result<bool, String> {
        if self.state.paused {
            return Err("Token transfers are paused".to_string());
        }

        let from = "msg.sender".to_string(); // In real implementation, get from context
        
        if self.blacklisted_accounts.contains(&from) {
            return Err("Sender is blacklisted".to_string());
        }
        if self.blacklisted_accounts.contains(&to) {
            return Err("Recipient is blacklisted".to_string());
        }
        if self.frozen_accounts.contains(&from) {
            return Err("Sender account is frozen".to_string());
        }

        let from_balance = self.balances.get(&from)
            .map(|b| b.amount)
            .unwrap_or(0);
        
        if from_balance < amount {
            return Err("Insufficient balance".to_string());
        }

        let to_balance = self.balances.get(&to)
            .map(|b| b.amount)
            .unwrap_or(0);

        self.balances.insert(from.clone(), Balance { amount: from_balance - amount });
        self.balances.insert(to.clone(), Balance { amount: to_balance + amount });

        EventLogger::log("Transfer", &serde_json::json!({
            "from": from,
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn approve(&mut self, spender: String, amount: u64) -> Result<bool, String> {
        let owner = "msg.sender".to_string();
        let key = format!("{}:{}", owner, spender);
        
        self.allowances.insert(key.clone(), Allowance { amount });

        EventLogger::log("Approval", &serde_json::json!({
            "owner": owner,
            "spender": spender,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn transfer_from(&mut self, from: String, to: String, amount: u64) -> Result<bool, String> {
        if self.state.paused {
            return Err("Token transfers are paused".to_string());
        }

        let caller = "msg.sender".to_string();
        let allowance_key = format!("{}:{}", from, caller);
        
        let current_allowance = self.allowances.get(&allowance_key)
            .map(|a| a.amount)
            .unwrap_or(0);

        if current_allowance < amount {
            return Err("Insufficient allowance".to_string());
        }

        let from_balance = self.balances.get(&from)
            .map(|b| b.amount)
            .unwrap_or(0);
        
        if from_balance < amount {
            return Err("Insufficient balance".to_string());
        }

        let to_balance = self.balances.get(&to)
            .map(|b| b.amount)
            .unwrap_or(0);

        self.balances.insert(from.clone(), Balance { amount: from_balance - amount });
        self.balances.insert(to.clone(), Balance { amount: to_balance + amount });
        self.allowances.insert(allowance_key, Allowance { amount: current_allowance - amount });

        EventLogger::log("TransferFrom", &serde_json::json!({
            "caller": caller,
            "from": from,
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn balance_of(&self, owner: String) -> u64 {
        self.balances.get(&owner)
            .map(|b| b.amount)
            .unwrap_or(0)
    }

    pub fn allowance(&self, owner: String, spender: String) -> u64 {
        let key = format!("{}:{}", owner, spender);
        self.allowances.get(&key)
            .map(|a| a.amount)
            .unwrap_or(0)
    }

    pub fn mint(&mut self, to: String, amount: u64) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if caller != self.state.owner {
            return Err("Only owner can mint".to_string());
        }
        if !self.state.minting_enabled {
            return Err("Minting is disabled".to_string());
        }

        let to_balance = self.balances.get(&to)
            .map(|b| b.amount)
            .unwrap_or(0);

        self.balances.insert(to.clone(), Balance { amount: to_balance + amount });
        self.state.total_supply += amount;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Mint", &serde_json::json!({
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn burn(&mut self, from: String, amount: u64) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if caller != self.state.owner {
            return Err("Only owner can burn".to_string());
        }

        let from_balance = self.balances.get(&from)
            .map(|b| b.amount)
            .unwrap_or(0);
        
        if from_balance < amount {
            return Err("Insufficient balance to burn".to_string());
        }

        self.balances.insert(from.clone(), Balance { amount: from_balance - amount });
        self.state.total_supply -= amount;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Burn", &serde_json::json!({
            "from": from,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn pause(&mut self) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if caller != self.state.owner {
            return Err("Only owner can pause".to_string());
        }
        
        self.state.paused = true;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Paused", &serde_json::json!({
            "paused": true
        }));

        Ok(true)
    }

    pub fn unpause(&mut self) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if caller != self.state.owner {
            return Err("Only owner can unpause".to_string());
        }
        
        self.state.paused = false;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Unpaused", &serde_json::json!({
            "paused": false
        }));

        Ok(true)
    }

    pub fn freeze_account(&mut self, account: String) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if caller != self.state.owner {
            return Err("Only owner can freeze accounts".to_string());
        }

        if !self.frozen_accounts.contains(&account) {
            self.frozen_accounts.push(account.clone());
        }

        EventLogger::log("Freeze", &serde_json::json!({
            "account": account
        }));

        Ok(true)
    }

    pub fn unfreeze_account(&mut self, account: String) -> Result<bool, String> {
        let caller = "msg.sender".to_string();
        if caller != self.state.owner {
            return Err("Only owner can unfreeze accounts".to_string());
        }

        self.frozen_accounts.retain(|a| a != &account);

        EventLogger::log("Unfreeze", &serde_json::json!({
            "account": account
        }));

        Ok(true)
    }

    pub fn get_total_supply(&self) -> u64 {
        self.state.total_supply
    }

    pub fn get_name(&self) -> String {
        self.state.name.clone()
    }

    pub fn get_symbol(&self) -> String {
        self.state.symbol.clone()
    }

    pub fn get_decimals(&self) -> u8 {
        self.state.decimals
    }

    pub fn is_paused(&self) -> bool {
        self.state.paused
    }

    pub fn is_frozen(&self, account: String) -> bool {
        self.frozen_accounts.contains(&account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation() {
        let token = TokenContract::init(
            "Test Token".to_string(),
            "TEST".to_string(),
            18,
            1000000,
            "0xowner".to_string(),
        ).unwrap();
        
        assert_eq!(token.get_name(), "Test Token");
        assert_eq!(token.get_symbol(), "TEST");
        assert_eq!(token.get_total_supply(), 1000000);
        assert_eq!(token.balance_of("0xowner".to_string()), 1000000);
    }

    #[test]
    fn test_token_transfer() {
        let mut token = TokenContract::init(
            "Test Token".to_string(),
            "TEST".to_string(),
            18,
            1000,
            "0xowner".to_string(),
        ).unwrap();

        // This would work in a real implementation with proper caller context
        let result = token.transfer("0xrecipient".to_string(), 100);
        assert!(result.is_ok());
    }

    #[test]
    fn test_token_mint() {
        let mut token = TokenContract::init(
            "Test Token".to_string(),
            "TEST".to_string(),
            18,
            1000,
            "0xowner".to_string(),
        ).unwrap();

        let result = token.mint("0xrecipient".to_string(), 500);
        assert!(result.is_ok());
        assert_eq!(token.get_total_supply(), 1500);
    }
}
