# Deployment Guide for Contrakt Contracts

This guide covers production deployment strategies for smart contracts developed with the Contrakt platform.

## Overview

Deploying smart contracts to production requires careful planning, security considerations, and proper infrastructure setup. This guide covers deployment strategies, security best practices, and monitoring.

## Deployment Strategies

### Local Development

For development and testing, use the local development environment.

```bash
# Start local node
contrakt node --port 8080 --validator

# Deploy contract locally
contrakt deploy --contract token.wasm --name "TestToken" --args '{"name": "Test Token", "symbol": "TEST", "decimals": 18, "initial_supply": 1000000}'

# Interact with contract
contrakt call --contract 0x123... --function transfer --args '{"to": "0x456...", "amount": 100}'
```

### Testnet Deployment

Deploy to testnet for integration testing and validation.

```bash
# Connect to testnet
contrakt network connect --testnet

# Deploy with testnet configuration
contrakt deploy --contract token.wasm --name "TestToken" --args '{"name": "Test Token", "symbol": "TEST", "decimals": 18, "initial_supply": 1000000}' --testnet

# Verify deployment
contrakt verify --contract 0x123... --source contracts/token.rs
```

### Mainnet Deployment

Production deployment to mainnet requires additional security measures.

```bash
# Connect to mainnet
contrakt network connect --mainnet

# Deploy with mainnet configuration
contrakt deploy --contract token.wasm --name "ProductionToken" --args '{"name": "Production Token", "symbol": "PROD", "decimals": 18, "initial_supply": 1000000}' --mainnet --gas-limit 1000000

# Verify deployment
contrakt verify --contract 0x123... --source contracts/token.rs --mainnet
```

## Security Considerations

### Contract Verification

Always verify contract source code on the blockchain.

```bash
# Verify contract source
contrakt verify --contract 0x123... --source contracts/token.rs --compiler-version 0.8.19

# Verify with constructor arguments
contrakt verify --contract 0x123... --source contracts/token.rs --constructor-args '{"name": "Test Token", "symbol": "TEST", "decimals": 18, "initial_supply": 1000000}'
```

### Access Control

Implement proper access control for contract functions.

```rust
use contrakt_sdk::access_control::{AccessControl, Role};

const ADMIN_ROLE: Role = Role::new("ADMIN");
const MINTER_ROLE: Role = Role::new("MINTER");

pub struct Token {
    access_control: AccessControl,
    // ... other fields
}

impl Token {
    pub fn mint(&mut self, to: String, amount: u64) -> Result<(), String> {
        // Check if caller has minter role
        if !self.access_control.has_role(MINTER_ROLE, "msg.sender") {
            return Err("Unauthorized: Minter role required".to_string());
        }
        
        // Mint logic
        Ok(())
    }
    
    pub fn grant_minter_role(&mut self, account: String) -> Result<(), String> {
        // Check if caller has admin role
        if !self.access_control.has_role(ADMIN_ROLE, "msg.sender") {
            return Err("Unauthorized: Admin role required".to_string());
        }
        
        self.access_control.grant_role(MINTER_ROLE, account);
        Ok(())
    }
}
```

### Multi-Signature Deployment

Use multi-signature wallets for critical deployments.

```bash
# Create multi-signature wallet
contrakt multisig create --owners 0x123...,0x456...,0x789... --threshold 2

# Deploy through multi-signature
contrakt multisig submit --wallet 0xmultisig... --contract token.wasm --name "Token" --args '{"name": "Token", "symbol": "TKN", "decimals": 18, "initial_supply": 1000000}'

# Confirm transaction
contrakt multisig confirm --wallet 0xmultisig... --tx 0xtxhash...
```

## Infrastructure Setup

### Node Configuration

Configure nodes for production deployment.

```yaml
# node-config.yaml
network:
  name: "contrakt-mainnet"
  chain_id: 1
  consensus: "proof_of_stake"
  
node:
  validator: true
  rpc_port: 8545
  p2p_port: 30303
  data_dir: "/var/lib/contrakt"
  
consensus:
  block_time: 12
  finality_threshold: 2/3
  
security:
  enable_audit_logging: true
  rate_limiting: true
  max_connections: 1000
```

### Load Balancing

Set up load balancing for high availability.

```nginx
# nginx.conf
upstream contrakt_nodes {
    server node1.contrakt.com:8545;
    server node2.contrakt.com:8545;
    server node3.contrakt.com:8545;
}

server {
    listen 80;
    server_name api.contrakt.com;
    
    location / {
        proxy_pass http://contrakt_nodes;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

### Monitoring

Set up comprehensive monitoring for deployed contracts.

```yaml
# monitoring.yaml
services:
  - name: "contract-monitor"
    image: "contrakt/monitor:latest"
    environment:
      - CONTRACT_ADDRESS=0x123...
      - RPC_URL=http://node:8545
      - ALERT_WEBHOOK=https://hooks.slack.com/...
    
  - name: "performance-monitor"
    image: "contrakt/performance:latest"
    environment:
      - NODE_URL=http://node:8545
      - METRICS_ENDPOINT=http://prometheus:9090
```

## Deployment Automation

### CI/CD Pipeline

Automate deployment with CI/CD pipelines.

```yaml
# .github/workflows/deploy.yml
name: Deploy Contract

on:
  push:
    branches: [main]
    paths: ['contracts/**']

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v2
    
    - name: Setup Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        
    - name: Build Contract
      run: |
        cargo build --release
        contrakt compile --lang rust --file contracts/token.rs --output token.wasm
        
    - name: Run Tests
      run: cargo test
      
    - name: Security Audit
      run: contrakt audit --contract token.wasm
      
    - name: Deploy to Testnet
      run: |
        contrakt deploy --contract token.wasm --name "Token" --args '{"name": "Token", "symbol": "TKN", "decimals": 18, "initial_supply": 1000000}' --testnet
        
    - name: Deploy to Mainnet
      if: github.ref == 'refs/heads/main'
      run: |
        contrakt deploy --contract token.wasm --name "Token" --args '{"name": "Token", "symbol": "TKN", "decimals": 18, "initial_supply": 1000000}' --mainnet
      env:
        PRIVATE_KEY: ${{ secrets.PRIVATE_KEY }}
```

### Deployment Scripts

Create deployment scripts for different environments.

```bash
#!/bin/bash
# deploy.sh

set -e

ENVIRONMENT=${1:-testnet}
CONTRACT_NAME=${2:-token}
CONTRACT_FILE=${3:-contracts/token.rs}

echo "Deploying $CONTRACT_NAME to $ENVIRONMENT"

# Compile contract
contrakt compile --lang rust --file $CONTRACT_FILE --output $CONTRACT_NAME.wasm

# Run tests
contrakt test --lang rust --file $CONTRACT_FILE

# Deploy based on environment
case $ENVIRONMENT in
  testnet)
    contrakt deploy --contract $CONTRACT_NAME.wasm --name $CONTRACT_NAME --testnet
    ;;
  mainnet)
    contrakt deploy --contract $CONTRACT_NAME.wasm --name $CONTRACT_NAME --mainnet --gas-limit 1000000
    ;;
  *)
    echo "Unknown environment: $ENVIRONMENT"
    exit 1
    ;;
esac

echo "Deployment completed successfully"
```

## Contract Upgrades

### Proxy Pattern

Implement upgradeable contracts using the proxy pattern.

```rust
use contrakt_sdk::proxy::Proxy;

pub struct UpgradeableToken {
    proxy: Proxy,
}

impl UpgradeableToken {
    pub fn new(implementation: String) -> Self {
        Self {
            proxy: Proxy::new(implementation),
        }
    }
    
    pub fn upgrade(&mut self, new_implementation: String) -> Result<(), String> {
        // Check if caller is admin
        if !self.is_admin("msg.sender") {
            return Err("Unauthorized".to_string());
        }
        
        self.proxy.upgrade(new_implementation)
    }
}
```

### Migration Strategy

Plan contract migrations carefully.

```rust
use contrakt_sdk::migration::{Migration, Version};

pub struct TokenMigration {
    version: Version,
}

impl Migration for TokenMigration {
    fn from_version(&self) -> Version {
        Version::new(1, 0, 0)
    }
    
    fn to_version(&self) -> Version {
        Version::new(2, 0, 0)
    }
    
    fn migrate(&self, storage: &mut Storage) -> Result<(), String> {
        // Migrate balances to new format
        let old_balances = storage.get_map::<String, u64>("balances");
        let mut new_balances = std::collections::HashMap::new();
        
        for (address, balance) in old_balances {
            new_balances.insert(address, balance);
        }
        
        storage.set_map("balances_v2", new_balances);
        Ok(())
    }
}
```

## Monitoring and Maintenance

### Health Checks

Implement health checks for deployed contracts.

```rust
use contrakt_sdk::health::HealthCheck;

pub struct TokenHealthCheck {
    contract_address: String,
}

impl HealthCheck for TokenHealthCheck {
    fn check(&self) -> Result<(), String> {
        // Check if contract is responsive
        let total_supply = self.get_total_supply();
        if total_supply == 0 {
            return Err("Contract not initialized".to_string());
        }
        
        // Check if critical functions work
        let balance = self.balance_of("0xowner");
        if balance == 0 {
            return Err("Owner balance is zero".to_string());
        }
        
        Ok(())
    }
}
```

### Alerting

Set up alerts for critical events.

```yaml
# alerts.yaml
alerts:
  - name: "High Gas Usage"
    condition: "gas_used > 1000000"
    severity: "warning"
    
  - name: "Contract Error"
    condition: "error_count > 10"
    severity: "critical"
    
  - name: "Low Balance"
    condition: "balance < 1000"
    severity: "warning"
```

### Backup and Recovery

Implement backup and recovery procedures.

```bash
#!/bin/bash
# backup.sh

# Backup contract state
contrakt backup --contract 0x123... --output backup.json

# Backup node data
tar -czf node-backup.tar.gz /var/lib/contrakt

# Upload to cloud storage
aws s3 cp node-backup.tar.gz s3://contrakt-backups/$(date +%Y%m%d)/
```

## Performance Optimization

### Gas Optimization

Optimize gas usage for production deployment.

```rust
// Use efficient storage patterns
pub struct OptimizedToken {
    // Use packed structs to reduce storage slots
    balances: std::collections::HashMap<String, u64>,
    allowances: std::collections::HashMap<String, std::collections::HashMap<String, u64>>,
}

impl OptimizedToken {
    pub fn transfer(&mut self, to: String, amount: u64) -> Result<(), String> {
        let from = "msg.sender";
        
        // Use efficient storage operations
        let from_balance = self.balances.get(&from).unwrap_or(&0);
        if *from_balance < amount {
            return Err("Insufficient balance".to_string());
        }
        
        // Batch storage updates
        self.balances.insert(from.to_string(), from_balance - amount);
        self.balances.insert(to, self.balances.get(&to).unwrap_or(&0) + amount);
        
        Ok(())
    }
}
```

### Caching

Implement caching for frequently accessed data.

```rust
use contrakt_sdk::cache::Cache;

pub struct CachedToken {
    cache: Cache,
    balances: std::collections::HashMap<String, u64>,
}

impl CachedToken {
    pub fn balance_of(&self, owner: String) -> u64 {
        // Check cache first
        if let Some(balance) = self.cache.get(&format!("balance:{}", owner)) {
            return balance;
        }
        
        // Fallback to storage
        let balance = self.balances.get(&owner).unwrap_or(&0);
        self.cache.set(&format!("balance:{}", owner), *balance);
        *balance
    }
}
```

## Disaster Recovery

### Backup Strategy

Implement comprehensive backup strategies.

```bash
#!/bin/bash
# disaster-recovery.sh

# Create full backup
contrakt backup --full --output full-backup-$(date +%Y%m%d).json

# Create incremental backup
contrakt backup --incremental --since last-backup --output incremental-backup-$(date +%Y%m%d).json

# Verify backup integrity
contrakt verify-backup --backup full-backup-$(date +%Y%m%d).json
```

### Recovery Procedures

Document recovery procedures.

```bash
#!/bin/bash
# recovery.sh

# Restore from backup
contrakt restore --backup full-backup-20231201.json

# Verify restoration
contrakt verify --contract 0x123... --source contracts/token.rs

# Test critical functions
contrakt call --contract 0x123... --function total_supply
contrakt call --contract 0x123... --function balance_of --args '{"owner": "0xowner"}'
```

## Best Practices

### Pre-Deployment Checklist

- [ ] Contract code reviewed and audited
- [ ] All tests passing
- [ ] Security audit completed
- [ ] Gas optimization applied
- [ ] Access control implemented
- [ ] Upgrade mechanism in place
- [ ] Monitoring configured
- [ ] Backup procedures tested

### Post-Deployment Monitoring

- [ ] Contract health checks
- [ ] Performance metrics
- [ ] Error rate monitoring
- [ ] Gas usage tracking
- [ ] User activity monitoring
- [ ] Security event alerts

### Maintenance Schedule

- Weekly: Review performance metrics
- Monthly: Security audit and updates
- Quarterly: Full system backup and recovery test
- Annually: Complete security review and penetration testing

This comprehensive deployment guide provides the foundation for successfully deploying and maintaining smart contracts in production environments with the Contrakt platform.
