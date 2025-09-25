# Security Guide for Contrakt Contracts

This guide covers security best practices, vulnerability prevention, and auditing techniques for smart contracts developed with the Contrakt platform.

## Overview

Security is paramount in smart contract development. This guide provides comprehensive security practices, common vulnerabilities, and mitigation strategies for the Contrakt platform.

## Security Principles

### Defense in Depth

Implement multiple layers of security controls.

```rust
use contrakt_sdk::security::{AccessControl, ReentrancyGuard, Pausable};

pub struct SecureToken {
    access_control: AccessControl,
    reentrancy_guard: ReentrancyGuard,
    pausable: Pausable,
    balances: std::collections::HashMap<String, u64>,
}

impl SecureToken {
    pub fn transfer(&mut self, to: String, amount: u64) -> Result<(), String> {
        // Layer 1: Pausable check
        if self.pausable.is_paused() {
            return Err("Contract is paused".to_string());
        }
        
        // Layer 2: Reentrancy guard
        if !self.reentrancy_guard.enter() {
            return Err("Reentrancy attack detected".to_string());
        }
        
        // Layer 3: Access control
        if !self.access_control.has_role("TRANSFER_ROLE", "msg.sender") {
            return Err("Unauthorized transfer".to_string());
        }
        
        // Layer 4: Business logic validation
        if amount == 0 {
            return Err("Amount must be greater than zero".to_string());
        }
        
        // Transfer logic
        let from = "msg.sender";
        let from_balance = self.balances.get(&from).unwrap_or(&0);
        if *from_balance < amount {
            return Err("Insufficient balance".to_string());
        }
        
        self.balances.insert(from.to_string(), from_balance - amount);
        self.balances.insert(to, self.balances.get(&to).unwrap_or(&0) + amount);
        
        Ok(())
    }
}
```

### Principle of Least Privilege

Grant minimum necessary permissions.

```rust
use contrakt_sdk::access_control::{AccessControl, Role};

const ADMIN_ROLE: Role = Role::new("ADMIN");
const MINTER_ROLE: Role = Role::new("MINTER");
const BURNER_ROLE: Role = Role::new("BURNER");

pub struct Token {
    access_control: AccessControl,
}

impl Token {
    pub fn mint(&mut self, to: String, amount: u64) -> Result<(), String> {
        // Only minters can mint
        if !self.access_control.has_role(MINTER_ROLE, "msg.sender") {
            return Err("Unauthorized: Minter role required".to_string());
        }
        
        // Mint logic
        Ok(())
    }
    
    pub fn burn(&mut self, from: String, amount: u64) -> Result<(), String> {
        // Only burners can burn
        if !self.access_control.has_role(BURNER_ROLE, "msg.sender") {
            return Err("Unauthorized: Burner role required".to_string());
        }
        
        // Burn logic
        Ok(())
    }
}
```

### Fail-Safe Defaults

Design contracts to fail safely.

```rust
pub struct SafeContract {
    initialized: bool,
    owner: String,
}

impl SafeContract {
    pub fn init(&mut self, owner: String) -> Result<(), String> {
        // Prevent double initialization
        if self.initialized {
            return Err("Contract already initialized".to_string());
        }
        
        if owner.is_empty() {
            return Err("Owner cannot be empty".to_string());
        }
        
        self.owner = owner;
        self.initialized = true;
        Ok(())
    }
    
    pub fn critical_function(&self) -> Result<(), String> {
        // Check initialization
        if !self.initialized {
            return Err("Contract not initialized".to_string());
        }
        
        // Check ownership
        if "msg.sender" != self.owner {
            return Err("Only owner can call this function".to_string());
        }
        
        // Critical logic
        Ok(())
    }
}
```

## Common Vulnerabilities

### Reentrancy Attacks

Prevent reentrancy attacks using guards.

```rust
use contrakt_sdk::security::ReentrancyGuard;

pub struct ReentrancySafeContract {
    guard: ReentrancyGuard,
    balances: std::collections::HashMap<String, u64>,
}

impl ReentrancySafeContract {
    pub fn withdraw(&mut self, amount: u64) -> Result<(), String> {
        // Reentrancy guard
        if !self.guard.enter() {
            return Err("Reentrancy attack detected".to_string());
        }
        
        let caller = "msg.sender";
        let balance = self.balances.get(caller).unwrap_or(&0);
        
        if *balance < amount {
            return Err("Insufficient balance".to_string());
        }
        
        // Update balance before external call
        self.balances.insert(caller.to_string(), balance - amount);
        
        // External call (potentially dangerous)
        self.transfer_to_user(caller, amount);
        
        self.guard.exit();
        Ok(())
    }
}
```

### Integer Overflow/Underflow

Use safe arithmetic operations.

```rust
use contrakt_sdk::math::SafeMath;

pub struct SafeArithmetic {
    balances: std::collections::HashMap<String, u64>,
}

impl SafeArithmetic {
    pub fn add_balance(&mut self, account: String, amount: u64) -> Result<(), String> {
        let current_balance = self.balances.get(&account).unwrap_or(&0);
        
        // Safe addition
        let new_balance = SafeMath::add(*current_balance, amount)
            .map_err(|_| "Addition overflow")?;
        
        self.balances.insert(account, new_balance);
        Ok(())
    }
    
    pub fn subtract_balance(&mut self, account: String, amount: u64) -> Result<(), String> {
        let current_balance = self.balances.get(&account).unwrap_or(&0);
        
        // Safe subtraction
        let new_balance = SafeMath::sub(*current_balance, amount)
            .map_err(|_| "Subtraction underflow")?;
        
        self.balances.insert(account, new_balance);
        Ok(())
    }
}
```

### Access Control Bypass

Implement proper access control mechanisms.

```rust
use contrakt_sdk::access_control::{AccessControl, Role};

pub struct AccessControlledContract {
    access_control: AccessControl,
    admin: String,
}

impl AccessControlledContract {
    pub fn new(admin: String) -> Self {
        let mut access_control = AccessControl::new();
        access_control.grant_role(Role::new("ADMIN"), &admin);
        
        Self {
            access_control,
            admin,
        }
    }
    
    pub fn admin_function(&self) -> Result<(), String> {
        // Check admin role
        if !self.access_control.has_role(Role::new("ADMIN"), "msg.sender") {
            return Err("Unauthorized: Admin role required".to_string());
        }
        
        // Admin logic
        Ok(())
    }
    
    pub fn transfer_admin(&mut self, new_admin: String) -> Result<(), String> {
        // Only current admin can transfer
        if "msg.sender" != self.admin {
            return Err("Unauthorized: Only admin can transfer".to_string());
        }
        
        if new_admin.is_empty() {
            return Err("New admin cannot be empty".to_string());
        }
        
        // Transfer admin role
        self.access_control.revoke_role(Role::new("ADMIN"), &self.admin);
        self.access_control.grant_role(Role::new("ADMIN"), &new_admin);
        self.admin = new_admin;
        
        Ok(())
    }
}
```

### Front-Running Attacks

Implement commit-reveal schemes.

```rust
use contrakt_sdk::crypto::hash;

pub struct CommitRevealContract {
    commits: std::collections::HashMap<String, String>,
    reveals: std::collections::HashMap<String, (String, u64)>,
}

impl CommitRevealContract {
    pub fn commit(&mut self, commitment: String) -> Result<(), String> {
        let caller = "msg.sender";
        
        if commitment.is_empty() {
            return Err("Commitment cannot be empty".to_string());
        }
        
        self.commits.insert(caller.to_string(), commitment);
        Ok(())
    }
    
    pub fn reveal(&mut self, value: String, salt: String) -> Result<(), String> {
        let caller = "msg.sender";
        
        // Check if commitment exists
        if let Some(commitment) = self.commits.get(caller) {
            // Verify commitment
            let expected_commitment = hash(&format!("{}{}", value, salt));
            if commitment != &expected_commitment {
                return Err("Invalid commitment".to_string());
            }
            
            // Process reveal
            self.reveals.insert(caller.to_string(), (value, self.get_current_block()));
            self.commits.remove(caller);
        } else {
            return Err("No commitment found".to_string());
        }
        
        Ok(())
    }
}
```

## Security Patterns

### Pausable Contracts

Implement pausable functionality for emergency situations.

```rust
use contrakt_sdk::security::Pausable;

pub struct PausableContract {
    pausable: Pausable,
    owner: String,
}

impl PausableContract {
    pub fn pause(&mut self) -> Result<(), String> {
        // Only owner can pause
        if "msg.sender" != self.owner {
            return Err("Unauthorized: Only owner can pause".to_string());
        }
        
        self.pausable.pause();
        Ok(())
    }
    
    pub fn unpause(&mut self) -> Result<(), String> {
        // Only owner can unpause
        if "msg.sender" != self.owner {
            return Err("Unauthorized: Only owner can unpause".to_string());
        }
        
        self.pausable.unpause();
        Ok(())
    }
    
    pub fn critical_function(&self) -> Result<(), String> {
        // Check if paused
        if self.pausable.is_paused() {
            return Err("Contract is paused".to_string());
        }
        
        // Critical logic
        Ok(())
    }
}
```

### Timelock Contracts

Implement timelock for critical operations.

```rust
use contrakt_sdk::timelock::Timelock;

pub struct TimelockContract {
    timelock: Timelock,
    admin: String,
}

impl TimelockContract {
    pub fn schedule_admin_change(&mut self, new_admin: String, delay: u64) -> Result<(), String> {
        // Only admin can schedule
        if "msg.sender" != self.admin {
            return Err("Unauthorized: Only admin can schedule".to_string());
        }
        
        if new_admin.is_empty() {
            return Err("New admin cannot be empty".to_string());
        }
        
        // Schedule the change
        self.timelock.schedule(
            "change_admin",
            &serde_json::json!({"new_admin": new_admin}),
            delay
        );
        
        Ok(())
    }
    
    pub fn execute_admin_change(&mut self, new_admin: String) -> Result<(), String> {
        // Check if timelock has passed
        if !self.timelock.can_execute("change_admin") {
            return Err("Timelock has not passed".to_string());
        }
        
        // Execute the change
        self.admin = new_admin;
        self.timelock.execute("change_admin");
        
        Ok(())
    }
}
```

### Multi-Signature Contracts

Implement multi-signature for critical operations.

```rust
use contrakt_sdk::multisig::MultiSig;

pub struct MultiSigContract {
    multisig: MultiSig,
    owners: Vec<String>,
    threshold: u64,
}

impl MultiSigContract {
    pub fn new(owners: Vec<String>, threshold: u64) -> Self {
        let multisig = MultiSig::new(owners.clone(), threshold);
        
        Self {
            multisig,
            owners,
            threshold,
        }
    }
    
    pub fn submit_transaction(&mut self, to: String, value: u64, data: Vec<u8>) -> Result<u64, String> {
        // Check if caller is owner
        if !self.owners.contains(&"msg.sender".to_string()) {
            return Err("Unauthorized: Only owners can submit transactions".to_string());
        }
        
        // Submit transaction
        let tx_id = self.multisig.submit_transaction(to, value, data);
        Ok(tx_id)
    }
    
    pub fn confirm_transaction(&mut self, tx_id: u64) -> Result<(), String> {
        // Check if caller is owner
        if !self.owners.contains(&"msg.sender".to_string()) {
            return Err("Unauthorized: Only owners can confirm transactions".to_string());
        }
        
        // Confirm transaction
        self.multisig.confirm_transaction(tx_id, "msg.sender".to_string());
        Ok(())
    }
    
    pub fn execute_transaction(&mut self, tx_id: u64) -> Result<(), String> {
        // Check if caller is owner
        if !self.owners.contains(&"msg.sender".to_string()) {
            return Err("Unauthorized: Only owners can execute transactions".to_string());
        }
        
        // Execute transaction
        self.multisig.execute_transaction(tx_id);
        Ok(())
    }
}
```

## Security Auditing

### Static Analysis

Use static analysis tools to detect vulnerabilities.

```bash
# Run static analysis
contrakt audit --contract token.wasm --static-analysis

# Run with specific rules
contrakt audit --contract token.wasm --rules reentrancy,overflow,access-control

# Generate audit report
contrakt audit --contract token.wasm --output audit-report.json
```

### Dynamic Analysis

Perform dynamic analysis during execution.

```rust
use contrakt_sdk::security::SecurityMonitor;

pub struct MonitoredContract {
    monitor: SecurityMonitor,
    // ... other fields
}

impl MonitoredContract {
    pub fn monitored_function(&mut self) -> Result<(), String> {
        // Start monitoring
        self.monitor.start_monitoring();
        
        // Function logic
        let result = self.some_function();
        
        // Check for security violations
        if self.monitor.detect_violations() {
            return Err("Security violation detected".to_string());
        }
        
        result
    }
}
```

### Formal Verification

Use formal verification for critical functions.

```rust
use contrakt_sdk::verification::FormalVerifier;

pub struct VerifiedContract {
    verifier: FormalVerifier,
}

impl VerifiedContract {
    pub fn verified_function(&self, input: u64) -> Result<u64, String> {
        // Define preconditions
        let preconditions = vec![
            "input > 0",
            "input < 1000000",
        ];
        
        // Define postconditions
        let postconditions = vec![
            "result > input",
            "result < input * 2",
        ];
        
        // Verify function
        if !self.verifier.verify("verified_function", preconditions, postconditions) {
            return Err("Verification failed".to_string());
        }
        
        // Function logic
        Ok(input * 2)
    }
}
```

## Security Testing

### Unit Tests

Write comprehensive security unit tests.

```rust
#[cfg(test)]
mod security_tests {
    use super::*;
    use contrakt_sdk::testing::MockRuntime;

    #[test]
    fn test_reentrancy_protection() {
        let mut runtime = MockRuntime::new();
        let mut contract = runtime.execute_contract(|_| {
            ReentrancySafeContract::new()
        });

        // Attempt reentrancy attack
        let result = contract.withdraw(100);
        assert!(result.is_ok());
        
        // Verify reentrancy protection
        let result = contract.withdraw(100);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Reentrancy attack detected"));
    }

    #[test]
    fn test_access_control() {
        let mut runtime = MockRuntime::new();
        let contract = runtime.execute_contract(|_| {
            AccessControlledContract::new("0xadmin".to_string())
        });

        // Test unauthorized access
        let result = runtime.execute_contract(|ctx| {
            ctx.set_caller("0xattacker");
            contract.admin_function()
        });
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unauthorized"));
    }

    #[test]
    fn test_overflow_protection() {
        let mut runtime = MockRuntime::new();
        let mut contract = runtime.execute_contract(|_| {
            SafeArithmetic::new()
        });

        // Test overflow
        let result = contract.add_balance("0xuser".to_string(), u64::MAX);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Addition overflow"));
    }
}
```

### Integration Tests

Test security across contract interactions.

```rust
#[test]
fn test_cross_contract_security() {
    let mut runtime = MockRuntime::new();
    
    // Deploy token contract
    let token = runtime.deploy_contract(|_| {
        Token::new()
    });
    
    // Deploy malicious contract
    let malicious = runtime.deploy_contract(|_| {
        MaliciousContract::new()
    });
    
    // Test cross-contract attack
    let result = runtime.execute_contract(|ctx| {
        let mut malicious = MaliciousContract::from_address(malicious);
        malicious.attack(token)
    });
    
    // Should fail due to security measures
    assert!(result.is_err());
}
```

### Penetration Testing

Perform penetration testing to identify vulnerabilities.

```rust
#[test]
fn test_penetration_scenarios() {
    let mut runtime = MockRuntime::new();
    let mut contract = runtime.execute_contract(|_| {
        SecureContract::new()
    });

    // Test various attack vectors
    let attack_scenarios = vec![
        "reentrancy_attack",
        "overflow_attack",
        "access_control_bypass",
        "front_running_attack",
    ];

    for scenario in attack_scenarios {
        let result = runtime.execute_contract(|ctx| {
            ctx.set_attack_scenario(scenario);
            contract.attack_test()
        });
        
        // All attacks should fail
        assert!(result.is_err(), "Attack scenario {} should fail", scenario);
    }
}
```

## Security Monitoring

### Real-time Monitoring

Implement real-time security monitoring.

```rust
use contrakt_sdk::monitoring::SecurityMonitor;

pub struct MonitoredContract {
    monitor: SecurityMonitor,
}

impl MonitoredContract {
    pub fn monitored_function(&mut self) -> Result<(), String> {
        // Start monitoring
        self.monitor.start_monitoring();
        
        // Function logic
        let result = self.some_function();
        
        // Check for security events
        if self.monitor.has_security_events() {
            // Log security event
            self.monitor.log_security_event("Suspicious activity detected");
            
            // Alert administrators
            self.monitor.alert_administrators();
        }
        
        result
    }
}
```

### Alert System

Set up comprehensive alert systems.

```yaml
# security-alerts.yaml
alerts:
  - name: "Reentrancy Attack"
    condition: "reentrancy_detected == true"
    severity: "critical"
    action: "pause_contract"
    
  - name: "Access Control Violation"
    condition: "unauthorized_access == true"
    severity: "high"
    action: "log_and_alert"
    
  - name: "High Gas Usage"
    condition: "gas_used > 1000000"
    severity: "medium"
    action: "investigate"
```

## Best Practices

### Code Review

- Review all code changes
- Use automated security scanning
- Implement peer review process
- Document security decisions

### Testing

- Write comprehensive security tests
- Perform penetration testing
- Use formal verification for critical functions
- Test edge cases and boundary conditions

### Monitoring

- Implement real-time monitoring
- Set up alert systems
- Monitor for unusual patterns
- Regular security audits

### Documentation

- Document security assumptions
- Maintain security guidelines
- Keep security documentation updated
- Train developers on security practices

This comprehensive security guide provides the foundation for building secure, reliable smart contracts with the Contrakt platform.
