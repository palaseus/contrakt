//! Contrakt Testing Framework - Comprehensive contract testing utilities

use anyhow::Result;
use contrakt_runtime::Blockchain;
use contrakt_compiler::{RustCompiler, GoCompiler, CompilerAdapter};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Mock blockchain for testing contracts
pub struct MockBlockchain {
    blockchain: Blockchain,
    accounts: HashMap<String, Account>,
    events: Vec<Event>,
    gas_limit: u64,
    gas_used: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub address: String,
    pub balance: u64,
    pub nonce: u64,
    pub storage: HashMap<String, Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub contract_id: String,
    pub event_type: String,
    pub data: serde_json::Value,
    pub block_number: u64,
    pub transaction_index: u32,
}

impl MockBlockchain {
    /// Create a new mock blockchain
    pub fn new() -> Self {
        Self {
            blockchain: Blockchain::new().unwrap(),
            accounts: HashMap::new(),
            events: Vec::new(),
            gas_limit: 1_000_000,
            gas_used: 0,
        }
    }
    
    /// Create a new account
    pub fn create_account(&mut self, address: &str, balance: u64) -> Account {
        let account = Account {
            address: address.to_string(),
            balance,
            nonce: 0,
            storage: HashMap::new(),
        };
        self.accounts.insert(address.to_string(), account.clone());
        account
    }
    
    /// Get an account by address
    pub fn get_account(&self, address: &str) -> Option<&Account> {
        self.accounts.get(address)
    }
    
    /// Get account balance
    pub fn get_balance(&self, address: &str) -> u64 {
        self.accounts.get(address).map(|a| a.balance).unwrap_or(0)
    }
    
    /// Transfer balance between accounts
    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<()> {
        if let Some(from_account) = self.accounts.get_mut(from) {
            if from_account.balance >= amount {
                from_account.balance -= amount;
                if let Some(to_account) = self.accounts.get_mut(to) {
                    to_account.balance += amount;
                } else {
                    self.accounts.insert(to.to_string(), Account {
                        address: to.to_string(),
                        balance: amount,
                        nonce: 0,
                        storage: HashMap::new(),
                    });
                }
                Ok(())
            } else {
                Err(anyhow::anyhow!("Insufficient balance"))
            }
        } else {
            Err(anyhow::anyhow!("Account not found"))
        }
    }
    
    /// Deploy a contract to the mock blockchain
    pub fn deploy_contract(&mut self, address: &str, wasm_code: Vec<u8>) -> Result<String> {
        let contract_id = Uuid::new_v4().to_string();
        self.blockchain.deploy_contract(address, wasm_code)?;
        Ok(contract_id)
    }
    
    /// Call a contract function
    pub fn call_contract(&mut self, contract_id: &str, function: &str, args: serde_json::Value) -> Result<serde_json::Value> {
        self.blockchain.call_contract(contract_id, function, args)
    }
    
    /// Emit an event
    pub fn emit_event(&mut self, contract_id: &str, event_type: &str, data: serde_json::Value) {
        let event = Event {
            contract_id: contract_id.to_string(),
            event_type: event_type.to_string(),
            data,
            block_number: 1,
            transaction_index: 0,
        };
        self.events.push(event);
    }
    
    /// Get all events
    pub fn get_events(&self) -> &[Event] {
        &self.events
    }
    
    /// Get events for a specific contract
    pub fn get_contract_events(&self, contract_id: &str) -> Vec<&Event> {
        self.events.iter()
            .filter(|e| e.contract_id == contract_id)
            .collect()
    }
    
    /// Set gas limit
    pub fn set_gas_limit(&mut self, limit: u64) {
        self.gas_limit = limit;
    }
    
    /// Get gas used
    pub fn get_gas_used(&self) -> u64 {
        self.gas_used
    }
    
    /// Reset gas usage
    pub fn reset_gas(&mut self) {
        self.gas_used = 0;
    }
}

/// Test runner for contract tests
pub struct TestRunner {
    blockchain: MockBlockchain,
    compiler: Box<dyn CompilerAdapter>,
}

impl TestRunner {
    /// Create a new test runner
    pub fn new(language: &str) -> Result<Self> {
        let compiler: Box<dyn CompilerAdapter> = match language {
            "rust" => Box::new(RustCompiler::new()),
            "go" => Box::new(GoCompiler::new()),
            _ => return Err(anyhow::anyhow!("Unsupported language: {}", language)),
        };
        
        Ok(Self {
            blockchain: MockBlockchain::new(),
            compiler,
        })
    }
    
    /// Compile and deploy a contract
    pub fn deploy_contract(&mut self, source: &str, address: &str) -> Result<String> {
        let compilation_result = self.compiler.compile(source)?;
        self.blockchain.deploy_contract(address, compilation_result.wasm_bytes)
    }
    
    /// Call a contract function
    pub fn call_function(&mut self, contract_id: &str, function: &str, args: serde_json::Value) -> Result<serde_json::Value> {
        self.blockchain.call_contract(contract_id, function, args)
    }
    
    /// Get the mock blockchain
    pub fn blockchain(&mut self) -> &mut MockBlockchain {
        &mut self.blockchain
    }
}

/// Test assertion utilities
pub struct Assertions;

impl Assertions {
    /// Assert that a value equals an expected value
    pub fn assert_eq<T>(actual: T, expected: T, message: &str)
    where
        T: PartialEq + std::fmt::Debug,
    {
        if actual != expected {
            panic!("Assertion failed: {} - Expected {:?}, got {:?}", message, expected, actual);
        }
    }
    
    /// Assert that a value is true
    pub fn assert_true(condition: bool, message: &str) {
        if !condition {
            panic!("Assertion failed: {} - Expected true, got false", message);
        }
    }
    
    /// Assert that a value is false
    pub fn assert_false(condition: bool, message: &str) {
        if condition {
            panic!("Assertion failed: {} - Expected false, got true", message);
        }
    }
    
    /// Assert that a result is ok
    pub fn assert_ok<T, E>(result: Result<T, E>, message: &str)
    where
        E: std::fmt::Debug,
        T: std::fmt::Debug,
    {
        if result.is_err() {
            panic!("Assertion failed: {} - Expected Ok, got Err: {:?}", message, result.unwrap_err());
        }
    }
    
    /// Assert that a result is an error
    pub fn assert_err<T, E>(result: Result<T, E>, message: &str)
    where
        T: std::fmt::Debug,
        E: std::fmt::Debug,
    {
        if result.is_ok() {
            panic!("Assertion failed: {} - Expected Err, got Ok: {:?}", message, result.unwrap());
        }
    }
    
    /// Assert that a value is within a range
    pub fn assert_in_range(value: f64, min: f64, max: f64, message: &str) {
        if value < min || value > max {
            panic!("Assertion failed: {} - Value {} not in range [{}, {}]", message, value, min, max);
        }
    }
}

/// Test suite for organizing tests
pub struct TestSuite {
    _name: String,
    tests: Vec<Box<dyn TestCase>>,
}

pub trait TestCase {
    fn name(&self) -> &str;
    fn run(&self, runner: &mut TestRunner) -> Result<()>;
}

impl TestSuite {
    /// Create a new test suite
    pub fn new(name: &str) -> Self {
        Self {
            _name: name.to_string(),
            tests: Vec::new(),
        }
    }
    
    /// Add a test to the suite
    pub fn add_test(&mut self, test: Box<dyn TestCase>) {
        self.tests.push(test);
    }
    
    /// Run all tests in the suite
    pub fn run(&self, language: &str) -> TestResults {
        let mut results = TestResults::new();
        
        for test in &self.tests {
            let mut runner = match TestRunner::new(language) {
                Ok(runner) => runner,
                Err(e) => {
                    results.add_result(test.name(), false, &format!("Failed to create test runner: {}", e));
                    continue;
                }
            };
            
            match test.run(&mut runner) {
                Ok(_) => results.add_result(test.name(), true, "Test passed"),
                Err(e) => results.add_result(test.name(), false, &format!("Test failed: {}", e)),
            }
        }
        
        results
    }
}

/// Test results container
pub struct TestResults {
    results: Vec<TestResult>,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
}

impl TestResults {
    /// Create new test results
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
        }
    }
    
    /// Add a test result
    pub fn add_result(&mut self, name: &str, passed: bool, message: &str) {
        self.results.push(TestResult {
            name: name.to_string(),
            passed,
            message: message.to_string(),
        });
    }
    
    /// Get all results
    pub fn results(&self) -> &[TestResult] {
        &self.results
    }
    
    /// Get passed tests count
    pub fn passed_count(&self) -> usize {
        self.results.iter().filter(|r| r.passed).count()
    }
    
    /// Get failed tests count
    pub fn failed_count(&self) -> usize {
        self.results.iter().filter(|r| !r.passed).count()
    }
    
    /// Get total tests count
    pub fn total_count(&self) -> usize {
        self.results.len()
    }
    
    /// Check if all tests passed
    pub fn all_passed(&self) -> bool {
        self.results.iter().all(|r| r.passed)
    }
    
    /// Print test results
    pub fn print_summary(&self) {
        println!("Test Results:");
        println!("  Total: {}", self.total_count());
        println!("  Passed: {}", self.passed_count());
        println!("  Failed: {}", self.failed_count());
        println!();
        
        for result in &self.results {
            let status = if result.passed { "PASS" } else { "FAIL" };
            println!("  {} - {}: {}", status, result.name, result.message);
        }
    }
}

/// Macro for creating test cases
#[macro_export]
macro_rules! test_case {
    ($name:expr, $body:expr) => {
        {
            struct TestCaseImpl;
            impl TestCase for TestCaseImpl {
                fn name(&self) -> &str {
                    $name
                }
                
                fn run(&self, runner: &mut TestRunner) -> Result<()> {
                    $body(runner)
                }
            }
            Box::new(TestCaseImpl)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mock_blockchain() {
        let mut blockchain = MockBlockchain::new();
        
        // Create accounts
        blockchain.create_account("alice", 1000);
        blockchain.create_account("bob", 500);
        
        // Test balance
        assert_eq!(blockchain.get_balance("alice"), 1000);
        assert_eq!(blockchain.get_balance("bob"), 500);
        
        // Test transfer
        blockchain.transfer("alice", "bob", 200).unwrap();
        assert_eq!(blockchain.get_balance("alice"), 800);
        assert_eq!(blockchain.get_balance("bob"), 700);
    }
    
    #[test]
    fn test_assertions() {
        Assertions::assert_eq(42, 42, "Numbers should be equal");
        Assertions::assert_true(true, "Condition should be true");
        Assertions::assert_false(false, "Condition should be false");
    }
    
    #[test]
    fn test_test_results() {
        let mut results = TestResults::new();
        results.add_result("test1", true, "Passed");
        results.add_result("test2", false, "Failed");
        
        assert_eq!(results.total_count(), 2);
        assert_eq!(results.passed_count(), 1);
        assert_eq!(results.failed_count(), 1);
        assert!(!results.all_passed());
    }
}
