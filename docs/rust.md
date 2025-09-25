# Rust Smart Contract Development

This guide covers developing smart contracts in Rust using the Contrakt platform.

## Overview

Rust provides excellent performance, memory safety, and type safety for smart contract development. The Contrakt platform leverages Rust's strengths to provide high-performance, secure smart contracts.

## Getting Started

### Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)
- Contrakt CLI tools

### Project Setup

```bash
# Create a new Rust contract project
contrakt new --lang rust --name my-contract
cd my-contract

# Build the project
cargo build

# Run tests
cargo test
```

## Basic Contract Structure

### Simple Counter Contract

```rust
use contrakt_sdk::{storage::Storage, events::EventLogger};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CounterState {
    pub count: u64,
    pub owner: String,
}

pub struct Counter {
    state: CounterState,
}

impl Counter {
    pub fn new() -> Self {
        let state = Storage::get_typed::<CounterState>("counter_state")
            .unwrap_or(CounterState {
                count: 0,
                owner: "".to_string(),
            });

        Self { state }
    }

    pub fn init(&mut self, owner: String) -> Result<(), String> {
        if self.state.owner != "" {
            return Err("Counter already initialized".to_string());
        }

        self.state.owner = owner;
        Storage::set_typed("counter_state", &self.state);

        EventLogger::log("CounterInitialized", &serde_json::json!({
            "owner": self.state.owner
        }));

        Ok(())
    }

    pub fn increment(&mut self, amount: u64) -> Result<u64, String> {
        self.state.count += amount;
        Storage::set_typed("counter_state", &self.state);

        EventLogger::log("CounterIncremented", &serde_json::json!({
            "amount": amount,
            "new_count": self.state.count
        }));

        Ok(self.state.count)
    }

    pub fn decrement(&mut self, amount: u64) -> Result<u64, String> {
        if self.state.count < amount {
            return Err("Insufficient count".to_string());
        }

        self.state.count -= amount;
        Storage::set_typed("counter_state", &self.state);

        EventLogger::log("CounterDecremented", &serde_json::json!({
            "amount": amount,
            "new_count": self.state.count
        }));

        Ok(self.state.count)
    }

    pub fn get_count(&self) -> u64 {
        self.state.count
    }

    pub fn get_owner(&self) -> String {
        self.state.owner.clone()
    }
}
```

## Advanced Features

### Token Contract

```rust
use contrakt_sdk::{storage::{Storage, MapStorage}, events::EventLogger, access_control::AccessControl};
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
}

pub struct Token {
    state: TokenState,
    balances: MapStorage<String, u64>,
    allowances: MapStorage<String, HashMap<String, u64>>,
    access_control: AccessControl,
}

impl Token {
    pub fn new() -> Self {
        let state = Storage::get_typed::<TokenState>("token_state")
            .unwrap_or(TokenState {
                name: "".to_string(),
                symbol: "".to_string(),
                decimals: 18,
                total_supply: 0,
                owner: "".to_string(),
                paused: false,
            });

        let mut access_control = AccessControl::new();
        if state.owner != "" {
            access_control.grant_role("ADMIN", &state.owner);
            access_control.grant_role("MINTER", &state.owner);
        }

        Self {
            state,
            balances: MapStorage::new("balances"),
            allowances: MapStorage::new("allowances"),
            access_control,
        }
    }

    pub fn init(&mut self, name: String, symbol: String, decimals: u8, initial_supply: u64, owner: String) -> Result<(), String> {
        if self.state.owner != "" {
            return Err("Token already initialized".to_string());
        }

        self.state.name = name.clone();
        self.state.symbol = symbol.clone();
        self.state.decimals = decimals;
        self.state.total_supply = initial_supply;
        self.state.owner = owner.clone();

        // Grant roles to owner
        self.access_control.grant_role("ADMIN", &owner);
        self.access_control.grant_role("MINTER", &owner);

        // Mint initial supply to owner
        self.balances.set(&owner, &initial_supply);

        Storage::set_typed("token_state", &self.state);

        EventLogger::log("TokenInitialized", &serde_json::json!({
            "name": name,
            "symbol": symbol,
            "decimals": decimals,
            "initial_supply": initial_supply,
            "owner": owner
        }));

        Ok(())
    }

    pub fn transfer(&mut self, to: String, amount: u64) -> Result<bool, String> {
        if self.state.paused {
            return Err("Token transfers are paused".to_string());
        }

        let from = "msg.sender";
        let from_balance = self.balances.get(&from).unwrap_or(&0);
        
        if *from_balance < amount {
            return Err("Insufficient balance".to_string());
        }

        let to_balance = self.balances.get(&to).unwrap_or(&0);

        self.balances.set(&from, &(from_balance - amount));
        self.balances.set(&to, &(to_balance + amount));

        EventLogger::log("Transfer", &serde_json::json!({
            "from": from,
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn approve(&mut self, spender: String, amount: u64) -> Result<bool, String> {
        let owner = "msg.sender";
        let mut allowance_map = self.allowances.get(&owner).unwrap_or(HashMap::new());
        allowance_map.insert(spender.clone(), amount);
        self.allowances.set(&owner, &allowance_map);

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

        let caller = "msg.sender";
        let allowance_map = self.allowances.get(&from).unwrap_or(HashMap::new());
        let allowance = allowance_map.get(&caller).unwrap_or(&0);

        if *allowance < amount {
            return Err("Insufficient allowance".to_string());
        }

        let from_balance = self.balances.get(&from).unwrap_or(&0);
        if *from_balance < amount {
            return Err("Insufficient balance".to_string());
        }

        let to_balance = self.balances.get(&to).unwrap_or(&0);

        self.balances.set(&from, &(from_balance - amount));
        self.balances.set(&to, &(to_balance + amount));

        let mut new_allowance_map = allowance_map.clone();
        new_allowance_map.insert(caller.clone(), allowance - amount);
        self.allowances.set(&from, &new_allowance_map);

        EventLogger::log("TransferFrom", &serde_json::json!({
            "caller": caller,
            "from": from,
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn mint(&mut self, to: String, amount: u64) -> Result<bool, String> {
        if !self.access_control.has_role("MINTER", "msg.sender") {
            return Err("Unauthorized: Minter role required".to_string());
        }

        let to_balance = self.balances.get(&to).unwrap_or(&0);
        self.balances.set(&to, &(to_balance + amount));
        self.state.total_supply += amount;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Mint", &serde_json::json!({
            "to": to,
            "amount": amount
        }));

        Ok(true)
    }

    pub fn pause(&mut self) -> Result<bool, String> {
        if !self.access_control.has_role("ADMIN", "msg.sender") {
            return Err("Unauthorized: Admin role required".to_string());
        }

        self.state.paused = true;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Paused", &serde_json::json!({
            "paused": true
        }));

        Ok(true)
    }

    pub fn unpause(&mut self) -> Result<bool, String> {
        if !self.access_control.has_role("ADMIN", "msg.sender") {
            return Err("Unauthorized: Admin role required".to_string());
        }

        self.state.paused = false;
        Storage::set_typed("token_state", &self.state);

        EventLogger::log("Unpaused", &serde_json::json!({
            "paused": false
        }));

        Ok(true)
    }

    pub fn balance_of(&self, owner: String) -> u64 {
        self.balances.get(&owner).unwrap_or(&0).clone()
    }

    pub fn allowance(&self, owner: String, spender: String) -> u64 {
        let allowance_map = self.allowances.get(&owner).unwrap_or(HashMap::new());
        allowance_map.get(&spender).unwrap_or(&0).clone()
    }

    pub fn total_supply(&self) -> u64 {
        self.state.total_supply
    }

    pub fn name(&self) -> String {
        self.state.name.clone()
    }

    pub fn symbol(&self) -> String {
        self.state.symbol.clone()
    }

    pub fn decimals(&self) -> u8 {
        self.state.decimals
    }
}
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use contrakt_sdk::testing::MockRuntime;

    #[test]
    fn test_counter_initialization() {
        let mut runtime = MockRuntime::new();
        let mut counter = runtime.execute_contract(|_| {
            let mut counter = Counter::new();
            counter.init("0xowner".to_string()).unwrap();
            counter
        });

        assert_eq!(counter.get_owner(), "0xowner");
        assert_eq!(counter.get_count(), 0);
    }

    #[test]
    fn test_counter_increment() {
        let mut runtime = MockRuntime::new();
        let mut counter = runtime.execute_contract(|_| {
            let mut counter = Counter::new();
            counter.init("0xowner".to_string()).unwrap();
            counter
        });

        let result = counter.increment(5);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 5);
        assert_eq!(counter.get_count(), 5);
    }

    #[test]
    fn test_token_creation() {
        let mut runtime = MockRuntime::new();
        let token = runtime.execute_contract(|_| {
            let mut token = Token::new();
            token.init(
                "Test Token".to_string(),
                "TEST".to_string(),
                18,
                1000000,
                "0xowner".to_string()
            ).unwrap();
            token
        });

        assert_eq!(token.name(), "Test Token");
        assert_eq!(token.symbol(), "TEST");
        assert_eq!(token.total_supply(), 1000000);
        assert_eq!(token.balance_of("0xowner".to_string()), 1000000);
    }

    #[test]
    fn test_token_transfer() {
        let mut runtime = MockRuntime::new();
        let mut token = runtime.execute_contract(|_| {
            let mut token = Token::new();
            token.init(
                "Test Token".to_string(),
                "TEST".to_string(),
                18,
                1000,
                "0xowner".to_string()
            ).unwrap();
            token
        });

        let result = token.transfer("0xrecipient".to_string(), 100);
        assert!(result.is_ok());
        assert_eq!(token.balance_of("0xrecipient".to_string()), 100);
        assert_eq!(token.balance_of("0xowner".to_string()), 900);
    }
}
```

### Integration Tests

```rust
#[test]
fn test_token_and_counter_integration() {
    let mut runtime = MockRuntime::new();
    
    // Deploy token contract
    let token = runtime.deploy_contract(|_| {
        let mut token = Token::new();
        token.init(
            "Test Token".to_string(),
            "TEST".to_string(),
            18,
            1000000,
            "0xowner".to_string()
        ).unwrap();
        token
    });
    
    // Deploy counter contract
    let counter = runtime.deploy_contract(|_| {
        let mut counter = Counter::new();
        counter.init("0xowner".to_string()).unwrap();
        counter
    });
    
    // Test interaction
    let result = runtime.execute_contract(|ctx| {
        let mut counter = Counter::from_address(counter);
        counter.increment(100)
    });
    
    assert!(result.is_ok());
}
```

## Compilation and Deployment

### Compilation

```bash
# Compile Rust contract
contrakt compile --lang rust --file contracts/token.rs --output token.wasm

# Compile with optimizations
contrakt compile --lang rust --file contracts/token.rs --output token.wasm --optimize

# Compile with specific target
contrakt compile --lang rust --file contracts/token.rs --output token.wasm --target wasm32-unknown-unknown
```

### Deployment

```bash
# Deploy contract
contrakt deploy --contract token.wasm --name "MyToken" --args '{"name": "My Token", "symbol": "MTK", "decimals": 18, "initial_supply": 1000000, "owner": "0xowner"}'

# Deploy with gas limit
contrakt deploy --contract token.wasm --name "MyToken" --args '{"name": "My Token", "symbol": "MTK", "decimals": 18, "initial_supply": 1000000, "owner": "0xowner"}' --gas-limit 1000000
```

### Interaction

```bash
# Call contract function
contrakt call --contract 0x123... --function transfer --args '{"to": "0x456...", "amount": 100}'

# Get contract state
contrakt call --contract 0x123... --function balance_of --args '{"owner": "0xowner"}'
```

## Best Practices

### Error Handling

```rust
use contrakt_sdk::errors::{ContractError, Result};

fn transfer(to: String, amount: u64) -> Result<(), ContractError> {
    if amount == 0 {
        return Err(ContractError::InvalidInput("Amount must be greater than 0"));
    }
    
    if amount > self.balance {
        return Err(ContractError::InsufficientBalance("Insufficient balance"));
    }
    
    // Transfer logic
    Ok(())
}
```

### Gas Optimization

```rust
// Use efficient storage patterns
pub struct OptimizedToken {
    // Use packed structs to reduce storage slots
    balances: std::collections::HashMap<String, u64>,
    allowances: std::collections::HashMap<String, std::collections::HashMap<String, u64>>,
}

impl OptimizedToken {
    pub fn batch_transfer(&mut self, recipients: Vec<String>, amounts: Vec<u64>) -> Result<(), String> {
        if recipients.len() != amounts.len() {
            return Err("Recipients and amounts length mismatch".to_string());
        }
        
        // Batch operations to reduce gas costs
        for (recipient, amount) in recipients.iter().zip(amounts.iter()) {
            self.transfer(recipient.clone(), *amount)?;
        }
        
        Ok(())
    }
}
```

### Security

```rust
use contrakt_sdk::security::{ReentrancyGuard, AccessControl};

pub struct SecureToken {
    guard: ReentrancyGuard,
    access_control: AccessControl,
    // ... other fields
}

impl SecureToken {
    pub fn secure_transfer(&mut self, to: String, amount: u64) -> Result<(), String> {
        // Reentrancy guard
        if !self.guard.enter() {
            return Err("Reentrancy attack detected".to_string());
        }
        
        // Access control
        if !self.access_control.has_role("TRANSFER_ROLE", "msg.sender") {
            return Err("Unauthorized transfer".to_string());
        }
        
        // Transfer logic
        let result = self.transfer(to, amount);
        
        self.guard.exit();
        result
    }
}
```

## Performance Tips

### Memory Management

- Use `Box<T>` for large structs
- Avoid unnecessary cloning
- Use references where possible
- Consider using `Cow<T>` for borrowed or owned data

### Storage Optimization

- Use efficient data structures
- Minimize storage operations
- Consider data compression for large datasets
- Use batch operations when possible

### Gas Optimization

- Optimize hot paths
- Use efficient algorithms
- Minimize cross-contract calls
- Consider gas costs in design decisions

This guide provides the foundation for developing secure, efficient, and maintainable smart contracts in Rust using the Contrakt platform.
