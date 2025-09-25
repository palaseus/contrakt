# Getting Started with Contrakt

## Prerequisites

Before using Contrakt, ensure you have the following installed:

### Required Dependencies

- **Rust**: Latest stable version
- **Cargo**: Rust package manager
- **wasm32-unknown-unknown target**: For Rust compilation
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

### Language-Specific Dependencies

#### For Rust Contracts
- Rust toolchain (already installed)
- wasm32-unknown-unknown target

#### For Go Contracts
- **TinyGo**: Install from [tinygo.org](https://tinygo.org/getting-started/)
- **Go**: Version 1.21 or later

#### For Python Contracts (Future)
- **Python**: Version 3.8 or later
- **Pyodide**: For WASM compilation

## Installation

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd contrakt
   ```

2. **Build the project**:
   ```bash
   cargo build
   ```

3. **Install the CLI**:
   ```bash
   cargo install --path cli
   ```

## Quick Start

### 1. Deploy a Rust Contract

Create a simple Rust contract:

```rust
// examples/rust/counter.rs
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Counter {
    value: u64,
}

impl Counter {
    pub fn new() -> Self {
        Self { value: 0 }
    }
    
    pub fn increment(&mut self) -> u64 {
        self.value += 1;
        self.value
    }
    
    pub fn get_value(&self) -> u64 {
        self.value
    }
}
```

Deploy the contract:
```bash
playground deploy --lang rust examples/rust/counter.rs
```

### 2. Deploy a Go Contract

Create a simple Go contract:

```go
// examples/go/counter.go
package main

import "encoding/json"

type Counter struct {
    Value uint64 `json:"value"`
}

func NewCounter() *Counter {
    return &Counter{Value: 0}
}

func (c *Counter) Increment() uint64 {
    c.Value++
    return c.Value
}

func (c *Counter) GetValue() uint64 {
    return c.Value
}
```

Deploy the contract:
```bash
playground deploy --lang go examples/go/counter.go
```

### 3. Call Contract Functions

```bash
# Call a function with arguments
playground call <contract_id> increment --args '{}'

# Call a function with specific arguments
playground call <contract_id> set_value --args '{"value": 42, "caller": "alice"}'
```

### 4. Interact with Storage

```bash
# Get storage value
playground storage <contract_id> counter

# Set storage value
playground set-storage <contract_id> counter "42"
```

### 5. View Events

```bash
# List all events
playground events

# List events for a specific contract
playground events <contract_id>
```

## Example Workflow

Here's a complete example of deploying and using a smart contract:

```bash
# 1. Deploy a Rust contract
playground deploy --lang rust examples/rust/hello_world.rs

# Output:
# Compilation successful:
#   Language: rust
#   Size: 12345 bytes
#   Functions: ["get_value", "increment", "decrement"]
#   Compilation time: 1500ms
# Contract deployed successfully!
#   Contract ID: contract_12345678-1234-1234-1234-123456789abc

# 2. Call the increment function
playground call contract_12345678-1234-1234-1234-123456789abc increment

# Output:
# Function call result: 1

# 3. Call the get_value function
playground call contract_12345678-1234-1234-1234-123456789abc get_value

# Output:
# Function call result: 1

# 4. View events
playground events contract_12345678-1234-1234-1234-123456789abc

# Output:
# Events (2 total):
#   contract_12345678-1234-1234-1234-123456789abc: ContractDeployed - {"address": "contract_12345678-1234-1234-1234-123456789abc", "code_size": 12345}
#   contract_12345678-1234-1234-1234-123456789abc: FunctionCalled - {"function": "increment", "args": [], "result": 1, "gas_consumed": 1000}
```

## Development Tips

### 1. Contract Development

- Use the SDK for storage and event operations
- Keep functions deterministic (no random numbers, current time, etc.)
- Test your contracts thoroughly before deployment
- Use gas-efficient algorithms

### 2. Debugging

- Check compilation errors carefully
- Use the `--verbose` flag for detailed output
- Monitor gas consumption in events
- Use storage operations to persist state

### 3. Performance

- Optimize your contracts for gas efficiency
- Use appropriate data structures
- Avoid expensive operations in loops
- Consider the cost of storage operations

## Troubleshooting

### Common Issues

1. **Compilation Errors**:
   - Ensure all dependencies are installed
   - Check that your source file is valid
   - Verify the language is supported

2. **Runtime Errors**:
   - Check gas limits
   - Verify function signatures
   - Ensure deterministic behavior

3. **Storage Issues**:
   - Use proper key-value pairs
   - Handle missing keys gracefully
   - Consider storage costs

### Getting Help

- Check the documentation in `/docs`
- Look at example contracts in `/examples`
- Review the architecture in `ARCHITECTURE.md`
- Check the CLI help: `playground --help`

## Next Steps

- Explore the example contracts
- Try adding support for new languages
- Contribute to the project
- Build your own smart contracts
