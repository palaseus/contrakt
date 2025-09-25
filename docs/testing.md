# Testing Guide for Contrakt Contracts

This guide covers comprehensive testing strategies for smart contracts developed with the Contrakt platform.

## Overview

Testing smart contracts is critical for ensuring security, correctness, and reliability. The Contrakt platform provides a comprehensive testing framework that supports unit testing, integration testing, and cross-language testing.

## Testing Framework

### Mock Runtime

The Mock Runtime provides a simulated blockchain environment for testing contracts without deploying to a real network.

```rust
use contrakt_sdk::testing::{MockRuntime, TestContext};

#[test]
fn test_contract_initialization() {
    let mut runtime = MockRuntime::new();
    let result = runtime.execute_contract(|ctx| {
        let mut contract = MyContract::new();
        contract.init(ctx.caller());
        contract
    });
    
    assert!(result.is_ok());
}
```

### Test Context

The Test Context provides access to blockchain state and transaction information during testing.

```rust
use contrakt_sdk::testing::TestContext;

fn test_with_context() {
    let mut runtime = MockRuntime::new();
    let result = runtime.execute_contract(|ctx| {
        // Access caller address
        let caller = ctx.caller();
        
        // Access block information
        let block_number = ctx.block_number();
        let timestamp = ctx.timestamp();
        
        // Access transaction information
        let tx_hash = ctx.transaction_hash();
        let gas_limit = ctx.gas_limit();
        
        // Your contract logic here
        MyContract::new()
    });
}
```

## Unit Testing

### Basic Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use contrakt_sdk::testing::MockRuntime;

    #[test]
    fn test_token_creation() {
        let mut runtime = MockRuntime::new();
        let token = runtime.execute_contract(|_| {
            Token::init(1000000, "0xowner").unwrap()
        });
        
        assert_eq!(token.total_supply(), 1000000);
        assert_eq!(token.balance_of("0xowner"), 1000000);
    }

    #[test]
    fn test_token_transfer() {
        let mut runtime = MockRuntime::new();
        let mut token = runtime.execute_contract(|_| {
            Token::init(1000, "0xowner").unwrap()
        });

        let result = token.transfer("0xrecipient", 100);
        assert!(result.is_ok());
        assert_eq!(token.balance_of("0xrecipient"), 100);
        assert_eq!(token.balance_of("0xowner"), 900);
    }

    #[test]
    fn test_insufficient_balance() {
        let mut runtime = MockRuntime::new();
        let mut token = runtime.execute_contract(|_| {
            Token::init(100, "0xowner").unwrap()
        });

        let result = token.transfer("0xrecipient", 200);
        assert!(result.is_err());
        assert_eq!(token.balance_of("0xowner"), 100);
        assert_eq!(token.balance_of("0xrecipient"), 0);
    }
}
```

### Property-Based Testing

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_transfer_properties(
        initial_balance in 0..1000000u64,
        transfer_amount in 0..1000000u64,
        recipient in "0x[a-f0-9]{40}"
    ) {
        let mut runtime = MockRuntime::new();
        let mut token = runtime.execute_contract(|_| {
            Token::init(initial_balance, "0xowner").unwrap()
        });

        let result = token.transfer(&recipient, transfer_amount);
        
        if transfer_amount <= initial_balance {
            assert!(result.is_ok());
            assert_eq!(token.balance_of(&recipient), transfer_amount);
            assert_eq!(token.balance_of("0xowner"), initial_balance - transfer_amount);
        } else {
            assert!(result.is_err());
            assert_eq!(token.balance_of("0xowner"), initial_balance);
            assert_eq!(token.balance_of(&recipient), 0);
        }
    }
}
```

## Integration Testing

### Cross-Contract Testing

```rust
#[test]
fn test_token_and_amm_integration() {
    let mut runtime = MockRuntime::new();
    
    // Deploy token contract
    let token_address = runtime.deploy_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    });
    
    // Deploy AMM contract
    let amm_address = runtime.deploy_contract(|_| {
        AMM::init("TOKENA", "TOKENB").unwrap()
    });
    
    // Test adding liquidity
    let result = runtime.execute_contract(|ctx| {
        let mut amm = AMM::from_address(amm_address);
        amm.add_liquidity("TOKENA", "TOKENB", 1000, 2000)
    });
    
    assert!(result.is_ok());
}

#[test]
fn test_dao_governance_integration() {
    let mut runtime = MockRuntime::new();
    
    // Deploy token contract
    let token_address = runtime.deploy_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    });
    
    // Deploy DAO contract
    let dao_address = runtime.deploy_contract(|_| {
        DAO::init("MyDAO", "A test DAO", token_address).unwrap()
    });
    
    // Test proposal creation
    let result = runtime.execute_contract(|ctx| {
        let mut dao = DAO::from_address(dao_address);
        dao.create_proposal("Test proposal", "This is a test proposal")
    });
    
    assert!(result.is_ok());
}
```

### Multi-Language Integration Testing

```rust
#[test]
fn test_rust_go_integration() {
    let mut runtime = MockRuntime::new();
    
    // Deploy Rust token contract
    let rust_token = runtime.deploy_contract(|_| {
        RustToken::init(1000000, "0xowner").unwrap()
    });
    
    // Deploy Go AMM contract
    let go_amm = runtime.deploy_contract(|_| {
        GoAMM::init("TOKENA", "TOKENB").unwrap()
    });
    
    // Test cross-language interaction
    let result = runtime.execute_contract(|ctx| {
        let mut amm = GoAMM::from_address(go_amm);
        amm.add_liquidity("TOKENA", "TOKENB", 1000, 2000)
    });
    
    assert!(result.is_ok());
}
```

## Stress Testing

### Load Testing

```rust
#[test]
fn test_high_volume_transfers() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    });

    // Simulate 1000 transfers
    for i in 0..1000 {
        let recipient = format!("0xrecipient{}", i);
        let result = token.transfer(&recipient, 1);
        assert!(result.is_ok());
    }
    
    assert_eq!(token.balance_of("0xowner"), 1000000 - 1000);
}

#[test]
fn test_concurrent_operations() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    });

    // Simulate concurrent operations
    let handles: Vec<_> = (0..10).map(|i| {
        std::thread::spawn(move || {
            for j in 0..100 {
                let recipient = format!("0xrecipient{}_{}", i, j);
                token.transfer(&recipient, 1).unwrap();
            }
        })
    }).collect();

    for handle in handles {
        handle.join().unwrap();
    }
}
```

### Memory Testing

```rust
#[test]
fn test_memory_usage() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    });

    // Create many accounts to test memory usage
    for i in 0..10000 {
        let account = format!("0xaccount{}", i);
        token.mint(&account, 100).unwrap();
    }
    
    // Verify all accounts exist
    for i in 0..10000 {
        let account = format!("0xaccount{}", i);
        assert_eq!(token.balance_of(&account), 100);
    }
}
```

## Security Testing

### Reentrancy Testing

```rust
#[test]
fn test_reentrancy_attack() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000, "0xowner").unwrap()
    });

    // Deploy malicious contract
    let malicious_contract = runtime.deploy_contract(|_| {
        MaliciousContract::new()
    });

    // Attempt reentrancy attack
    let result = runtime.execute_contract(|ctx| {
        let mut malicious = MaliciousContract::from_address(malicious_contract);
        malicious.attack(token.address())
    });

    // Should fail due to reentrancy protection
    assert!(result.is_err());
}
```

### Access Control Testing

```rust
#[test]
fn test_unauthorized_access() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000, "0xowner").unwrap()
    });

    // Attempt unauthorized mint
    let result = runtime.execute_contract(|ctx| {
        // Set caller to non-owner
        ctx.set_caller("0xattacker");
        token.mint("0xattacker", 1000)
    });

    assert!(result.is_err());
}
```

### Integer Overflow Testing

```rust
#[test]
fn test_integer_overflow() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(u64::MAX, "0xowner").unwrap()
    });

    // Attempt to mint more tokens (should overflow)
    let result = token.mint("0xrecipient", 1);
    assert!(result.is_err());
}
```

## Cross-Language Testing

### Python Contract Testing

```python
import pytest
from contrakt_sdk.testing import MockRuntime

def test_python_auction():
    runtime = MockRuntime()
    auction = runtime.execute_contract(lambda ctx: Auction())
    
    # Test auction creation
    result = auction.create_auction("Test Item", 100, 3600)
    assert result is True
    
    # Test bidding
    result = auction.place_bid("0xbidder1", 150)
    assert result is True
    
    # Test auction end
    result = auction.end_auction()
    assert result is True
    assert auction.get_winner() == "0xbidder1"

def test_python_insurance():
    runtime = MockRuntime()
    insurance = runtime.execute_contract(lambda ctx: Insurance())
    
    # Test policy creation
    policy_id = insurance.create_policy("0xholder", 10000, 365, "medium")
    assert policy_id is not None
    
    # Test claim submission
    claim_id = insurance.submit_claim(policy_id, 5000, "Test claim", "evidence.pdf")
    assert claim_id is not None
```

### Go Contract Testing

```go
package main

import (
    "testing"
    "github.com/contrakt/sdk/testing"
)

func TestGoVoting(t *testing.T) {
    runtime := testing.NewMockRuntime()
    voting := runtime.ExecuteContract(func(ctx *testing.Context) interface{} {
        return NewVotingContract()
    }).(*VotingContract)
    
    // Test voter registration
    err := voting.AddVoter("0xvoter1", 1000)
    if err != nil {
        t.Fatal(err)
    }
    
    // Test proposal creation
    proposalId, err := voting.CreateProposal("Test Proposal", "This is a test")
    if err != nil {
        t.Fatal(err)
    }
    
    // Test voting
    err = voting.Vote(proposalId, true)
    if err != nil {
        t.Fatal(err)
    }
}
```

### C++ Contract Testing

```cpp
#include <gtest/gtest.h>
#include <contrakt/sdk/testing.hpp>

class GameTest : public ::testing::Test {
protected:
    void SetUp() override {
        runtime = std::make_unique<MockRuntime>();
        game = runtime->execute_contract([](const TestContext& ctx) {
            return Game();
        });
    }
    
    std::unique_ptr<MockRuntime> runtime;
    Game game;
};

TEST_F(GameTest, TestPlayerRegistration) {
    bool result = game.register_player("0xplayer1", "Alice");
    EXPECT_TRUE(result);
    
    auto player = game.get_player("0xplayer1");
    EXPECT_EQ(player.name, "Alice");
    EXPECT_EQ(player.level, 1);
}

TEST_F(GameTest, TestCombat) {
    game.register_player("0xplayer1", "Alice");
    game.register_player("0xplayer2", "Bob");
    
    auto result = game.attack("0xplayer1", "0xplayer2");
    EXPECT_TRUE(result.success);
    EXPECT_GT(result.damage, 0);
}
```

## Performance Testing

### Benchmarking

```rust
use criterion::{criterion_group, criterion_main, Criterion};

fn benchmark_token_transfer(c: &mut Criterion) {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    });

    c.bench_function("token_transfer", |b| {
        b.iter(|| {
            token.transfer("0xrecipient", 1).unwrap();
        })
    });
}

criterion_group!(benches, benchmark_token_transfer);
criterion_main!(benches);
```

### Gas Usage Testing

```rust
#[test]
fn test_gas_usage() {
    let mut runtime = MockRuntime::new();
    let mut token = runtime.execute_contract(|_| {
        Token::init(1000, "0xowner").unwrap()
    });

    let gas_before = runtime.gas_used();
    let result = token.transfer("0xrecipient", 100);
    let gas_after = runtime.gas_used();
    
    assert!(result.is_ok());
    assert!(gas_after > gas_before);
    assert!(gas_after - gas_before < 10000); // Gas limit
}
```

## Test Organization

### Test Structure

```
tests/
├── unit/                 # Unit tests
│   ├── token_tests.rs
│   ├── dao_tests.rs
│   └── amm_tests.rs
├── integration/          # Integration tests
│   ├── defi_tests.rs
│   ├── nft_tests.rs
│   └── cross_language_tests.rs
├── security/             # Security tests
│   ├── reentrancy_tests.rs
│   ├── access_control_tests.rs
│   └── overflow_tests.rs
├── performance/          # Performance tests
│   ├── load_tests.rs
│   ├── stress_tests.rs
│   └── benchmark_tests.rs
└── fixtures/             # Test fixtures
    ├── sample_contracts/
    └── test_data/
```

### Test Configuration

```rust
// tests/common/mod.rs
pub mod test_utils;
pub mod mock_contracts;
pub mod test_data;

// tests/common/test_utils.rs
pub fn create_test_runtime() -> MockRuntime {
    MockRuntime::new()
}

pub fn create_test_token() -> Token {
    let mut runtime = create_test_runtime();
    runtime.execute_contract(|_| {
        Token::init(1000000, "0xowner").unwrap()
    })
}
```

## Continuous Integration

### GitHub Actions

```yaml
name: Test Suite

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v2
    
    - name: Setup Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        
    - name: Setup Node.js
      uses: actions/setup-node@v2
      with:
        node-version: '16'
        
    - name: Setup Python
      uses: actions/setup-python@v2
      with:
        python-version: '3.8'
        
    - name: Setup Go
      uses: actions/setup-go@v2
      with:
        go-version: '1.19'
        
    - name: Run tests
      run: |
        cargo test
        cargo test --package contrakt-flagship-contracts
        cargo test --package contrakt-testing
        
    - name: Run security tests
      run: cargo test --package contrakt-security
      
    - name: Run performance tests
      run: cargo test --package contrakt-stress-testing
```

## Best Practices

### Test Coverage

- Aim for 100% line coverage
- Test all error conditions
- Test edge cases and boundary conditions
- Test both success and failure paths

### Test Isolation

- Each test should be independent
- Use fresh state for each test
- Avoid shared mutable state
- Clean up after each test

### Test Readability

- Use descriptive test names
- Group related tests together
- Use helper functions for common setup
- Document complex test scenarios

### Test Performance

- Keep unit tests fast
- Use appropriate test data sizes
- Profile slow tests
- Consider parallel test execution

This comprehensive testing guide provides the foundation for building reliable, secure, and performant smart contracts with the Contrakt platform.
