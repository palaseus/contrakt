//! ERC-20 Token Contract - Rust

use contrakt_sdk::*;
use std::collections::HashMap;

/// ERC-20 Token contract
pub struct Token {
    name: String,
    symbol: String,
    decimals: u8,
    total_supply: u64,
    balances: HashMap<String, u64>,
    allowances: HashMap<(String, String), u64>,
    owner: String,
}

impl Token {
    /// Create a new token contract
    pub fn new(name: String, symbol: String, decimals: u8, initial_supply: u64) -> Self {
        let mut balances = HashMap::new();
        let owner = "0x1234567890abcdef".to_string();
        balances.insert(owner.clone(), initial_supply);
        
        Self {
            name,
            symbol,
            decimals,
            total_supply: initial_supply,
            balances,
            allowances: HashMap::new(),
            owner,
        }
    }
    
    /// Get token name
    pub fn name(&self) -> &str {
        &self.name
    }
    
    /// Get token symbol
    pub fn symbol(&self) -> &str {
        &self.symbol
    }
    
    /// Get token decimals
    pub fn decimals(&self) -> u8 {
        self.decimals
    }
    
    /// Get total supply
    pub fn total_supply(&self) -> u64 {
        self.total_supply
    }
    
    /// Get balance of an account
    pub fn balance_of(&self, account: &str) -> u64 {
        self.balances.get(account).copied().unwrap_or(0)
    }
    
    /// Transfer tokens
    pub fn transfer(&mut self, to: &str, amount: u64) -> bool {
        let from = &self.owner; // Simplified: always transfer from owner
        let from_balance = self.balance_of(from);
        
        if from_balance >= amount {
            self.balances.insert(from.clone(), from_balance - amount);
            let to_balance = self.balance_of(to);
            self.balances.insert(to.to_string(), to_balance + amount);
            true
        } else {
            false
        }
    }
    
    /// Transfer from (with allowance)
    pub fn transfer_from(&mut self, from: &str, to: &str, amount: u64) -> bool {
        let allowance_key = (from.to_string(), self.owner.clone());
        let allowance = self.allowances.get(&allowance_key).copied().unwrap_or(0);
        
        if allowance >= amount {
            let from_balance = self.balance_of(from);
            if from_balance >= amount {
                self.balances.insert(from.to_string(), from_balance - amount);
                let to_balance = self.balance_of(to);
                self.balances.insert(to.to_string(), to_balance + amount);
                self.allowances.insert(allowance_key, allowance - amount);
                true
            } else {
                false
            }
        } else {
            false
        }
    }
    
    /// Approve spending
    pub fn approve(&mut self, spender: &str, amount: u64) -> bool {
        let allowance_key = (self.owner.clone(), spender.to_string());
        self.allowances.insert(allowance_key, amount);
        true
    }
    
    /// Get allowance
    pub fn allowance(&self, owner: &str, spender: &str) -> u64 {
        let allowance_key = (owner.to_string(), spender.to_string());
        self.allowances.get(&allowance_key).copied().unwrap_or(0)
    }
    
    /// Mint new tokens
    pub fn mint(&mut self, to: &str, amount: u64) -> bool {
        let to_balance = self.balance_of(to);
        self.balances.insert(to.to_string(), to_balance + amount);
        self.total_supply += amount;
        true
    }
    
    /// Burn tokens
    pub fn burn(&mut self, from: &str, amount: u64) -> bool {
        let from_balance = self.balance_of(from);
        if from_balance >= amount {
            self.balances.insert(from.to_string(), from_balance - amount);
            self.total_supply -= amount;
            true
        } else {
            false
        }
    }
}

// Global contract instance
static mut CONTRACT: Option<Token> = None;

// C-style exports for WASM
#[no_mangle]
pub extern "C" fn get_name() -> *const u8 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        CONTRACT.as_ref().unwrap().name().as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn get_symbol() -> *const u8 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        CONTRACT.as_ref().unwrap().symbol().as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn get_decimals() -> u8 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        CONTRACT.as_ref().unwrap().decimals()
    }
}

#[no_mangle]
pub extern "C" fn get_total_supply() -> u64 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        CONTRACT.as_ref().unwrap().total_supply()
    }
}

#[no_mangle]
pub extern "C" fn balance_of(account: *const u8, len: usize) -> u64 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        let account_str = std::str::from_utf8_unchecked(std::slice::from_raw_parts(account, len));
        CONTRACT.as_ref().unwrap().balance_of(account_str)
    }
}

#[no_mangle]
pub extern "C" fn transfer(to: *const u8, to_len: usize, amount: u64) -> bool {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        let to_str = std::str::from_utf8_unchecked(std::slice::from_raw_parts(to, to_len));
        CONTRACT.as_mut().unwrap().transfer(to_str, amount)
    }
}

#[no_mangle]
pub extern "C" fn mint(to: *const u8, to_len: usize, amount: u64) -> bool {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(Token::new(
                "Contrakt Token".to_string(),
                "CTK".to_string(),
                18,
                1000000,
            ));
        }
        let to_str = std::str::from_utf8_unchecked(std::slice::from_raw_parts(to, to_len));
        CONTRACT.as_mut().unwrap().mint(to_str, amount)
    }
}
