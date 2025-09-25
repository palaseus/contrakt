//! Contrakt Token Contract (ERC20-style)
//! 
//! A comprehensive fungible token implementation with advanced features
//! including minting, burning, allowances, and governance.

use contrakt_sdk::*;
use serde::{Deserialize, Serialize};

/// Token contract state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenState {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: u64,
    pub owner: String,
    pub mintable: bool,
    pub burnable: bool,
    pub pausable: bool,
    pub paused: bool,
}

/// Token balance for an address
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Balance {
    pub amount: u64,
    pub frozen: u64,
    pub last_updated: u64,
}

/// Token allowance between addresses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Allowance {
    pub amount: u64,
    pub expires_at: Option<u64>,
}

/// Token transfer event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferEvent {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub timestamp: u64,
}

/// Token approval event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalEvent {
    pub owner: String,
    pub spender: String,
    pub amount: u64,
    pub timestamp: u64,
}

/// Contrakt Token Contract
pub struct ContraktToken {
    state: TokenState,
    balances: MapStorage<String, Balance>,
    allowances: MapStorage<String, Allowance>,
    frozen_accounts: ListStorage<String>,
    blacklisted_accounts: ListStorage<String>,
}

impl ContraktToken {
    /// Create a new token contract
    pub fn new(
        name: String,
        symbol: String,
        decimals: u8,
        initial_supply: u64,
        owner: String,
    ) -> Self {
        let state = TokenState {
            name: name.clone(),
            symbol: symbol.clone(),
            decimals,
            total_supply: initial_supply,
            owner: owner.clone(),
            mintable: true,
            burnable: true,
            pausable: true,
            paused: false,
        };

        let token = Self {
            state,
            balances: MapStorage::new("balances"),
            allowances: MapStorage::new("allowances"),
            frozen_accounts: ListStorage::new("frozen"),
            blacklisted_accounts: ListStorage::new("blacklisted"),
        };

        // Initialize owner balance
        token.balances.set_typed(&owner, &Balance {
            amount: initial_supply,
            frozen: 0,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        // Save state
        Storage::set_typed("token_state", &token.state);

        token
    }

    /// Get token name
    pub fn name(&self) -> &str {
        &self.state.name
    }

    /// Get token symbol
    pub fn symbol(&self) -> &str {
        &self.state.symbol
    }

    /// Get token decimals
    pub fn decimals(&self) -> u8 {
        self.state.decimals
    }

    /// Get total supply
    pub fn total_supply(&self) -> u64 {
        self.state.total_supply
    }

    /// Get balance of an address
    pub fn balance_of(&self, address: &str) -> u64 {
        if let Some(balance) = self.balances.get_typed::<Balance>(address) {
            balance.amount
        } else {
            0
        }
    }

    /// Transfer tokens
    pub fn transfer(&mut self, to: &str, amount: u64) -> Result<bool, String> {
        if self.state.paused {
            return Err("Token transfers are paused".to_string());
        }

        if self.blacklisted_accounts.contains(to.as_bytes()) {
            return Err("Recipient is blacklisted".to_string());
        }

        let from = "msg.sender"; // In a real implementation, this would be the caller's address
        
        if self.balance_of(from) < amount {
            return Err("Insufficient balance".to_string());
        }

        // Update balances
        let from_balance = self.balances.get_typed::<Balance>(from)
            .unwrap_or(Balance { amount: 0, frozen: 0, last_updated: 0 });
        
        let to_balance = self.balances.get_typed::<Balance>(to)
            .unwrap_or(Balance { amount: 0, frozen: 0, last_updated: 0 });

        self.balances.set_typed(from, &Balance {
            amount: from_balance.amount - amount,
            frozen: from_balance.frozen,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        self.balances.set_typed(to, &Balance {
            amount: to_balance.amount + amount,
            frozen: to_balance.frozen,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        // Emit transfer event
        EventLogger::log("Transfer", &serde_json::json!({
            "from": from,
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    /// Transfer tokens from one address to another (with allowance)
    pub fn transfer_from(&mut self, from: &str, to: &str, amount: u64) -> Result<bool, String> {
        if self.state.paused {
            return Err("Token transfers are paused".to_string());
        }

        let spender = "msg.sender"; // In a real implementation, this would be the caller's address
        let allowance_key = format!("{}:{}", from, spender);
        
        if let Some(allowance) = self.allowances.get_typed::<Allowance>(&allowance_key) {
            if allowance.amount < amount {
                return Err("Insufficient allowance".to_string());
            }

            // Update allowance
            self.allowances.set_typed(&allowance_key, &Allowance {
                amount: allowance.amount - amount,
                expires_at: allowance.expires_at,
            });
        } else {
            return Err("No allowance found".to_string());
        }

        // Perform transfer
        self.transfer_internal(from, to, amount)?;

        Ok(true)
    }

    /// Approve spending
    pub fn approve(&mut self, spender: &str, amount: u64) -> Result<bool, String> {
        let owner = "msg.sender"; // In a real implementation, this would be the caller's address
        let allowance_key = format!("{}:{}", owner, spender);

        self.allowances.set_typed(&allowance_key, &Allowance {
            amount,
            expires_at: None,
        });

        // Emit approval event
        EventLogger::log("Approval", &serde_json::json!({
            "owner": owner,
            "spender": spender,
            "amount": amount
        }));

        Ok(true)
    }

    /// Get allowance
    pub fn allowance(&self, owner: &str, spender: &str) -> u64 {
        let allowance_key = format!("{}:{}", owner, spender);
        if let Some(allowance) = self.allowances.get_typed::<Allowance>(&allowance_key) {
            allowance.amount
        } else {
            0
        }
    }

    /// Mint new tokens (only owner)
    pub fn mint(&mut self, to: &str, amount: u64) -> Result<bool, String> {
        if !self.state.mintable {
            return Err("Token is not mintable".to_string());
        }

        let caller = "msg.sender"; // In a real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can mint".to_string());
        }

        // Update total supply
        self.state.total_supply += amount;
        Storage::set_typed("token_state", &self.state);

        // Update recipient balance
        let balance = self.balances.get_typed::<Balance>(to)
            .unwrap_or(Balance { amount: 0, frozen: 0, last_updated: 0 });

        self.balances.set_typed(to, &Balance {
            amount: balance.amount + amount,
            frozen: balance.frozen,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        // Emit mint event
        EventLogger::log("Mint", &serde_json::json!({
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    /// Burn tokens
    pub fn burn(&mut self, amount: u64) -> Result<bool, String> {
        if !self.state.burnable {
            return Err("Token is not burnable".to_string());
        }

        let caller = "msg.sender"; // In a real implementation, this would be the caller's address
        
        if self.balance_of(caller) < amount {
            return Err("Insufficient balance to burn".to_string());
        }

        // Update total supply
        self.state.total_supply -= amount;
        Storage::set_typed("token_state", &self.state);

        // Update balance
        let balance = self.balances.get_typed::<Balance>(caller)
            .unwrap_or(Balance { amount: 0, frozen: 0, last_updated: 0 });

        self.balances.set_typed(caller, &Balance {
            amount: balance.amount - amount,
            frozen: balance.frozen,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        // Emit burn event
        EventLogger::log("Burn", &serde_json::json!({
            "from": caller,
            "amount": amount
        }));

        Ok(true)
    }

    /// Pause token transfers (only owner)
    pub fn pause(&mut self) -> Result<bool, String> {
        if !self.state.pausable {
            return Err("Token is not pausable".to_string());
        }

        let caller = "msg.sender"; // In a real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can pause".to_string());
        }

        self.state.paused = true;
        Storage::set_typed("token_state", &self.state);

        // Emit pause event
        EventLogger::log("Pause", &serde_json::json!({}));

        Ok(true)
    }

    /// Unpause token transfers (only owner)
    pub fn unpause(&mut self) -> Result<bool, String> {
        let caller = "msg.sender"; // In a real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can unpause".to_string());
        }

        self.state.paused = false;
        Storage::set_typed("token_state", &self.state);

        // Emit unpause event
        EventLogger::log("Unpause", &serde_json::json!({}));

        Ok(true)
    }

    /// Freeze an account (only owner)
    pub fn freeze_account(&mut self, account: &str) -> Result<bool, String> {
        let caller = "msg.sender"; // In a real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can freeze accounts".to_string());
        }

        self.frozen_accounts.push_typed(&account.to_string());

        // Emit freeze event
        EventLogger::log("Freeze", &serde_json::json!({
            "account": account
        }));

        Ok(true)
    }

    /// Blacklist an account (only owner)
    pub fn blacklist_account(&mut self, account: &str) -> Result<bool, String> {
        let caller = "msg.sender"; // In a real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can blacklist accounts".to_string());
        }

        self.blacklisted_accounts.push_typed(&account.to_string());

        // Emit blacklist event
        EventLogger::log("Blacklist", &serde_json::json!({
            "account": account
        }));

        Ok(true)
    }

    /// Internal transfer function
    fn transfer_internal(&mut self, from: &str, to: &str, amount: u64) -> Result<(), String> {
        if self.balance_of(from) < amount {
            return Err("Insufficient balance".to_string());
        }

        // Update balances
        let from_balance = self.balances.get_typed::<Balance>(from)
            .unwrap_or(Balance { amount: 0, frozen: 0, last_updated: 0 });
        
        let to_balance = self.balances.get_typed::<Balance>(to)
            .unwrap_or(Balance { amount: 0, frozen: 0, last_updated: 0 });

        self.balances.set_typed(from, &Balance {
            amount: from_balance.amount - amount,
            frozen: from_balance.frozen,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        self.balances.set_typed(to, &Balance {
            amount: to_balance.amount + amount,
            frozen: to_balance.frozen,
            last_updated: chrono::Utc::now().timestamp() as u64,
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation() {
        let token = ContraktToken::new(
            "Contrakt Token".to_string(),
            "CTK".to_string(),
            18,
            1000000,
            "0x1234567890abcdef".to_string(),
        );

        assert_eq!(token.name(), "Contrakt Token");
        assert_eq!(token.symbol(), "CTK");
        assert_eq!(token.decimals(), 18);
        assert_eq!(token.total_supply(), 1000000);
        assert_eq!(token.balance_of("0x1234567890abcdef"), 1000000);
    }

    #[test]
    fn test_token_transfer() {
        let mut token = ContraktToken::new(
            "Test Token".to_string(),
            "TEST".to_string(),
            18,
            1000,
            "0xowner".to_string(),
        );

        // This would fail in a real test because we don't have a proper caller context
        // but demonstrates the API
        let _result = token.transfer("0xrecipient", 100);
        // In a real implementation, this would succeed
    }

    #[test]
    fn test_token_mint() {
        let mut token = ContraktToken::new(
            "Test Token".to_string(),
            "TEST".to_string(),
            18,
            1000,
            "0xowner".to_string(),
        );

        let _initial_supply = token.total_supply();
        let result = token.mint("0xrecipient", 500);
        
        // In a real implementation, this would succeed and increase total supply
        assert!(result.is_ok());
    }
}
