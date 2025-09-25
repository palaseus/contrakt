# Contrakt SDK Reference

The Contrakt SDK provides a comprehensive set of tools and libraries for smart contract development across multiple programming languages.

## Overview

The SDK is designed to provide a consistent development experience across all supported languages while leveraging the unique strengths of each language. It includes storage primitives, cryptographic functions, cross-contract communication, and event logging.

## Core Modules

### Storage Module

The storage module provides persistent data storage for smart contracts.

#### Basic Storage

```rust
use contrakt_sdk::storage::Storage;

// Store a value
Storage::set("key", "value");

// Retrieve a value
let value = Storage::get("key");

// Store typed data
Storage::set_typed("user_id", &12345u64);

// Retrieve typed data
let user_id: Option<u64> = Storage::get_typed("user_id");
```

#### Map Storage

```rust
use contrakt_sdk::storage::MapStorage;

let mut balances = MapStorage::new("balances");

// Set a balance
balances.set("0x123...", &1000u64);

// Get a balance
let balance = balances.get::<u64>("0x123...");

// Check if key exists
let exists = balances.contains("0x123...");

// Remove a key
balances.remove("0x123...");
```

#### List Storage

```rust
use contrakt_sdk::storage::ListStorage;

let mut items = ListStorage::new("items");

// Add items
items.push("item1");
items.push("item2");

// Get item at index
let item = items.get(0);

// Get all items
let all_items = items.get_all();

// Remove item
items.remove(0);
```

#### Struct Storage

```rust
use contrakt_sdk::storage::StructStorage;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
    email: String,
}

let mut users = StructStorage::new("users");

// Store a user
let user = User {
    id: 1,
    name: "Alice".to_string(),
    email: "alice@example.com".to_string(),
};
users.set("user_1", &user);

// Retrieve a user
let retrieved_user: Option<User> = users.get("user_1");
```

### Events Module

The events module provides event logging and emission capabilities.

```rust
use contrakt_sdk::events::EventLogger;
use serde_json;

// Log a simple event
EventLogger::log("Transfer", &serde_json::json!({
    "from": "0x123...",
    "to": "0x456...",
    "amount": 1000
}));

// Log a complex event
EventLogger::log("ContractDeployed", &serde_json::json!({
    "contract_address": "0x789...",
    "deployer": "0xabc...",
    "timestamp": 1234567890,
    "gas_used": 50000
}));
```

### Cryptography Module

The cryptography module provides cryptographic functions for smart contracts.

```rust
use contrakt_sdk::crypto::{hash, verify_signature, sign};

// Hash data
let data = "Hello, World!";
let hash_result = hash(data);

// Sign data
let private_key = "0x123...";
let signature = sign(data, private_key);

// Verify signature
let public_key = "0x456...";
let is_valid = verify_signature(data, signature, public_key);
```

### Cross-Contract Communication

The cross-contract communication module enables contracts to interact with each other.

```rust
use contrakt_sdk::cross_contract::CrossContract;

// Call another contract
let result = CrossContract::call(
    "0xcontract_address",
    "function_name",
    &serde_json::json!({"arg1": "value1"})
);

// Delegate call to another contract
let delegate_result = CrossContract::delegate_call(
    "0xcontract_address",
    "function_name",
    &serde_json::json!({"arg1": "value1"})
);
```

## Language-Specific Implementations

### Rust SDK

The Rust SDK provides type-safe, high-performance contract development.

```rust
use contrakt_sdk::*;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct TokenState {
    pub total_supply: u64,
    pub balances: std::collections::HashMap<String, u64>,
}

pub struct Token {
    state: TokenState,
}

impl Token {
    pub fn new() -> Self {
        let state = Storage::get_typed::<TokenState>("token_state")
            .unwrap_or(TokenState {
                total_supply: 0,
                balances: std::collections::HashMap::new(),
            });
        
        Self { state }
    }
    
    pub fn mint(&mut self, to: String, amount: u64) -> Result<(), String> {
        self.state.total_supply += amount;
        *self.state.balances.entry(to).or_insert(0) += amount;
        Storage::set_typed("token_state", &self.state);
        Ok(())
    }
}
```

### Go SDK

The Go SDK provides concurrent programming capabilities for complex business logic.

```go
package main

import "C"
import "github.com/contrakt/sdk"

//export transfer
func transfer(to *C.char, amount C.ulong) C.int {
    from := sdk.GetCaller()
    fromBalance := sdk.StorageGetUint64(from)
    toBalance := sdk.StorageGetUint64(C.GoString(to))
    
    if fromBalance < uint64(amount) {
        return 0
    }
    
    sdk.StorageSetUint64(from, fromBalance - uint64(amount))
    sdk.StorageSetUint64(C.GoString(to), toBalance + uint64(amount))
    
    sdk.EmitEvent("Transfer", map[string]interface{}{
        "from": from,
        "to": C.GoString(to),
        "amount": amount,
    })
    
    return 1
}

func main() {}
```

### Python SDK

The Python SDK provides rapid prototyping and data science capabilities.

```python
from contrakt_sdk import Storage, EventLogger, CrossContract
from typing import Dict, List, Optional
import json

class Token:
    def __init__(self):
        self.total_supply = Storage.get_uint64("total_supply", 0)
        self.balances = Storage.get_map("balances", {})
    
    def mint(self, to: str, amount: int) -> bool:
        self.total_supply += amount
        self.balances[to] = self.balances.get(to, 0) + amount
        Storage.set_uint64("total_supply", self.total_supply)
        Storage.set_map("balances", self.balances)
        
        EventLogger.log("Mint", {
            "to": to,
            "amount": amount
        })
        
        return True
    
    def transfer(self, to: str, amount: int) -> bool:
        from_addr = "msg.sender"  # In real implementation
        
        if self.balances.get(from_addr, 0) < amount:
            return False
        
        self.balances[from_addr] -= amount
        self.balances[to] = self.balances.get(to, 0) + amount
        
        Storage.set_map("balances", self.balances)
        
        EventLogger.log("Transfer", {
            "from": from_addr,
            "to": to,
            "amount": amount
        })
        
        return True
```

### C++ SDK

The C++ SDK provides system-level programming and performance-critical applications.

```cpp
#include <contrakt_sdk.hpp>
#include <string>
#include <map>
#include <cstdint>

class Token {
private:
    uint64_t total_supply;
    std::map<std::string, uint64_t> balances;

public:
    Token() : total_supply(0) {
        // Load from storage
        total_supply = Storage::get_uint64("total_supply", 0);
        balances = Storage::get_map<std::string, uint64_t>("balances");
    }
    
    bool mint(const std::string& to, uint64_t amount) {
        total_supply += amount;
        balances[to] += amount;
        
        Storage::set_uint64("total_supply", total_supply);
        Storage::set_map("balances", balances);
        
        EventLogger::log("Mint", {
            {"to", to},
            {"amount", std::to_string(amount)}
        });
        
        return true;
    }
    
    bool transfer(const std::string& to, uint64_t amount) {
        std::string from = "msg.sender"; // In real implementation
        
        if (balances[from] < amount) {
            return false;
        }
        
        balances[from] -= amount;
        balances[to] += amount;
        
        Storage::set_map("balances", balances);
        
        EventLogger::log("Transfer", {
            {"from", from},
            {"to", to},
            {"amount", std::to_string(amount)}
        });
        
        return true;
    }
};
```

## Advanced Features

### Gas Metering

The SDK provides gas metering capabilities to track and limit resource consumption.

```rust
use contrakt_sdk::gas::GasMeter;

// Create a gas meter with limit
let mut gas_meter = GasMeter::new(1000000);

// Consume gas for operations
gas_meter.consume(1000); // Storage operation
gas_meter.consume(500);  // Computation

// Check remaining gas
let remaining = gas_meter.remaining();

// Check if gas limit exceeded
if gas_meter.exceeded() {
    panic!("Gas limit exceeded");
}
```

### Access Control

The SDK provides access control mechanisms for secure contract interactions.

```rust
use contrakt_sdk::access_control::{AccessControl, Role};

// Define roles
const ADMIN_ROLE: Role = Role::new("ADMIN");
const USER_ROLE: Role = Role::new("USER");

// Create access control
let mut access_control = AccessControl::new();

// Grant roles
access_control.grant_role(ADMIN_ROLE, "0xadmin");
access_control.grant_role(USER_ROLE, "0xuser");

// Check permissions
if access_control.has_role(ADMIN_ROLE, "0xadmin") {
    // Admin-only operation
}
```

### Error Handling

The SDK provides comprehensive error handling mechanisms.

```rust
use contrakt_sdk::errors::{ContractError, Result};

fn transfer(to: String, amount: u64) -> Result<()> {
    if amount == 0 {
        return Err(ContractError::InvalidAmount("Amount must be greater than 0"));
    }
    
    if amount > self.balance {
        return Err(ContractError::InsufficientBalance("Insufficient balance"));
    }
    
    // Transfer logic
    Ok(())
}
```

## Best Practices

### Storage Optimization

- Use appropriate storage types for your data
- Minimize storage operations to reduce gas costs
- Use batch operations when possible
- Consider data compression for large datasets

### Event Design

- Use descriptive event names
- Include all relevant data in events
- Consider event indexing for efficient querying
- Use consistent event schemas across contracts

### Security Considerations

- Validate all inputs
- Use access control mechanisms
- Implement proper error handling
- Consider reentrancy attacks
- Use secure random number generation

### Performance Optimization

- Minimize cross-contract calls
- Use efficient data structures
- Consider gas costs in algorithm design
- Profile and optimize critical paths

## Testing

The SDK includes comprehensive testing utilities.

```rust
use contrakt_sdk::testing::{MockRuntime, TestContext};

#[test]
fn test_contract_functionality() {
    let mut runtime = MockRuntime::new();
    let result = runtime.execute_contract(|ctx| {
        let mut contract = MyContract::new();
        contract.init(ctx.caller());
        contract.some_function();
        contract
    });
    
    assert!(result.is_ok());
}
```

## Migration and Upgrades

The SDK provides mechanisms for contract upgrades and data migration.

```rust
use contrakt_sdk::migration::{Migration, Version};

struct MyContractMigration {
    version: Version,
}

impl Migration for MyContractMigration {
    fn from_version(&self) -> Version {
        Version::new(1, 0, 0)
    }
    
    fn to_version(&self) -> Version {
        Version::new(2, 0, 0)
    }
    
    fn migrate(&self, data: &mut Storage) -> Result<(), String> {
        // Migration logic
        Ok(())
    }
}
```

This comprehensive SDK reference provides the foundation for building sophisticated smart contracts across multiple programming languages while maintaining consistency and security.
