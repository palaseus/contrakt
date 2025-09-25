# Getting Started with Contrakt

This guide will help you create your first smart contract using the Contrakt platform.

## Prerequisites

Before you begin, ensure you have the following installed:

- Rust 1.70 or later
- Node.js 16 or later (for web components)
- Python 3.8 or later (for Python contracts)
- Go 1.19 or later (for Go contracts)
- LLVM 14 or later (for C++ contracts)

## Installation

### 1. Clone the Repository

```bash
git clone https://github.com/contrakt/contrakt.git
cd contrakt
```

### 2. Build the Project

```bash
cargo build --release
```

### 3. Verify Installation

```bash
contrakt --version
```

## Your First Contract

Let's create a simple counter contract in Rust to get started.

### 1. Create the Contract File

Create a new file `contracts/counter.rs`:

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

### 2. Compile the Contract

```bash
contrakt compile --lang rust --file contracts/counter.rs --output counter.wasm
```

### 3. Deploy the Contract

```bash
contrakt deploy --contract counter.wasm --name "MyCounter" --args '{"owner": "0x1234567890abcdef"}'
```

### 4. Interact with the Contract

```bash
# Get the contract address from deployment output
CONTRACT_ADDRESS="0x..."

# Increment the counter
contrakt call --contract $CONTRACT_ADDRESS --function increment --args '{"amount": 5}'

# Get the current count
contrakt call --contract $CONTRACT_ADDRESS --function get_count

# Decrement the counter
contrakt call --contract $CONTRACT_ADDRESS --function decrement --args '{"amount": 2}'
```

## Testing Your Contract

### 1. Create a Test File

Create `tests/counter_test.rs`:

```rust
use contrakt_sdk::mock_runtime::MockRuntime;
use contrakt_counter::Counter;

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
fn test_counter_decrement() {
    let mut runtime = MockRuntime::new();
    let mut counter = runtime.execute_contract(|_| {
        let mut counter = Counter::new();
        counter.init("0xowner".to_string()).unwrap();
        counter.increment(10).unwrap();
        counter
    });

    let result = counter.decrement(3);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 7);
    assert_eq!(counter.get_count(), 7);
}
```

### 2. Run the Tests

```bash
contrakt test --lang rust --file contracts/counter.rs
```

## Multi-Language Example

Let's create the same counter contract in different languages to demonstrate Contrakt's multi-language support.

### Go Version

Create `contracts/counter.go`:

```go
package main

import "C"

//export init_counter
func init_counter(owner *C.char) C.int {
    // Counter initialization logic
    return 1
}

//export increment
func increment(amount C.ulong) C.ulong {
    // Increment logic
    return amount
}

//export decrement
func decrement(amount C.ulong) C.ulong {
    // Decrement logic
    return amount
}

//export get_count
func get_count() C.ulong {
    // Get current count
    return 0
}

func main() {}
```

### Python Version

Create `contracts/counter.py`:

```python
import time
from typing import Optional

class Counter:
    def __init__(self):
        self.count = 0
        self.owner = ""
        self.initialized = False
    
    def init(self, owner: str) -> bool:
        if self.initialized:
            return False
        
        self.owner = owner
        self.initialized = True
        return True
    
    def increment(self, amount: int) -> int:
        self.count += amount
        return self.count
    
    def decrement(self, amount: int) -> Optional[int]:
        if self.count < amount:
            return None
        
        self.count -= amount
        return self.count
    
    def get_count(self) -> int:
        return self.count
    
    def get_owner(self) -> str:
        return self.owner
```

### C++ Version

Create `contracts/counter.cpp`:

```cpp
#include <string>
#include <cstdint>

class Counter {
private:
    uint64_t count;
    std::string owner;
    bool initialized;

public:
    Counter() : count(0), owner(""), initialized(false) {}
    
    bool init(const std::string& owner) {
        if (initialized) {
            return false;
        }
        
        this->owner = owner;
        initialized = true;
        return true;
    }
    
    uint64_t increment(uint64_t amount) {
        count += amount;
        return count;
    }
    
    uint64_t decrement(uint64_t amount) {
        if (count < amount) {
            return 0; // Error case
        }
        
        count -= amount;
        return count;
    }
    
    uint64_t get_count() const {
        return count;
    }
    
    std::string get_owner() const {
        return owner;
    }
};
```

## Compiling Multi-Language Contracts

```bash
# Compile Rust contract
contrakt compile --lang rust --file contracts/counter.rs --output counter_rust.wasm

# Compile Go contract
contrakt compile --lang go --file contracts/counter.go --output counter_go.wasm

# Compile Python contract
contrakt compile --lang python --file contracts/counter.py --output counter_python.wasm

# Compile C++ contract
contrakt compile --lang cpp --file contracts/counter.cpp --output counter_cpp.wasm
```

## Next Steps

Now that you've created your first contract, you can:

1. **Explore the SDK**: Learn about advanced storage, cryptography, and cross-contract calls
2. **Build Complex Contracts**: Create tokens, DAOs, and DeFi protocols
3. **Test Thoroughly**: Use the testing framework to ensure your contracts work correctly
4. **Deploy to Production**: Learn about production deployment and security considerations

## Additional Resources

- [SDK Reference](sdk.md) - Complete SDK documentation
- [Testing Guide](testing.md) - Advanced testing techniques
- [Deployment Guide](deployment.md) - Production deployment
- [Security Best Practices](security.md) - Security guidelines
