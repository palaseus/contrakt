//! Cross-contract call functionality for smart contracts

use serde::{Deserialize, Serialize};
use anyhow::Result;
use std::collections::HashMap;

/// Cross-contract call interface
pub struct CrossContract;

impl CrossContract {
    /// Call a function on another contract
    pub fn call(
        contract_id: &str,
        function_name: &str,
        _args: &[u8],
    ) -> Result<Vec<u8>> {
        // This would interface with the runtime's cross-contract call system
        // For now, return a placeholder response
        Ok(format!("call_{}_{}", contract_id, function_name).into_bytes())
    }
    
    /// Call a function on another contract with typed arguments
    pub fn call_typed<T, R>(
        contract_id: &str,
        function_name: &str,
        args: &T,
    ) -> Result<R>
    where
        T: Serialize,
        R: for<'de> Deserialize<'de>,
    {
        let args_bytes = serde_json::to_vec(args)?;
        let result_bytes = Self::call(contract_id, function_name, &args_bytes)?;
        let result: R = serde_json::from_slice(&result_bytes)?;
        Ok(result)
    }
    
    /// Delegate call to another contract (execute in current context)
    pub fn delegate_call(
        contract_id: &str,
        function_name: &str,
        _args: &[u8],
    ) -> Result<Vec<u8>> {
        // This would interface with the runtime's delegate call system
        // For now, return a placeholder response
        Ok(format!("delegate_{}_{}", contract_id, function_name).into_bytes())
    }
    
    /// Static call to another contract (read-only)
    pub fn static_call(
        contract_id: &str,
        function_name: &str,
        _args: &[u8],
    ) -> Result<Vec<u8>> {
        // This would interface with the runtime's static call system
        // For now, return a placeholder response
        Ok(format!("static_{}_{}", contract_id, function_name).into_bytes())
    }
}

/// Contract registry for managing contract addresses
pub struct ContractRegistry {
    contracts: HashMap<String, String>,
}

impl ContractRegistry {
    /// Create a new contract registry
    pub fn new() -> Self {
        Self {
            contracts: HashMap::new(),
        }
    }
    
    /// Register a contract with a name
    pub fn register(&mut self, name: &str, address: &str) {
        self.contracts.insert(name.to_string(), address.to_string());
    }
    
    /// Get a contract address by name
    pub fn get(&self, name: &str) -> Option<&String> {
        self.contracts.get(name)
    }
    
    /// Check if a contract is registered
    pub fn contains(&self, name: &str) -> bool {
        self.contracts.contains_key(name)
    }
    
    /// Remove a contract registration
    pub fn remove(&mut self, name: &str) -> Option<String> {
        self.contracts.remove(name)
    }
    
    /// Get all registered contracts
    pub fn list(&self) -> Vec<(String, String)> {
        self.contracts.iter()
            .map(|(name, address)| (name.clone(), address.clone()))
            .collect()
    }
}

/// Contract call builder for fluent API
pub struct ContractCall {
    contract_id: String,
    function_name: String,
    args: Vec<u8>,
    call_type: CallType,
}

#[derive(Debug, Clone)]
pub enum CallType {
    Call,
    DelegateCall,
    StaticCall,
}

impl ContractCall {
    /// Create a new contract call
    pub fn new(contract_id: &str, function_name: &str) -> Self {
        Self {
            contract_id: contract_id.to_string(),
            function_name: function_name.to_string(),
            args: Vec::new(),
            call_type: CallType::Call,
        }
    }
    
    /// Add an argument to the call
    pub fn arg<T>(mut self, value: &T) -> Self
    where
        T: Serialize,
    {
        if let Ok(arg_bytes) = serde_json::to_vec(value) {
            self.args.extend_from_slice(&arg_bytes);
        }
        self
    }
    
    /// Set the call type
    pub fn call_type(mut self, call_type: CallType) -> Self {
        self.call_type = call_type;
        self
    }
    
    /// Execute the contract call
    pub fn execute(self) -> Result<Vec<u8>> {
        match self.call_type {
            CallType::Call => CrossContract::call(&self.contract_id, &self.function_name, &self.args),
            CallType::DelegateCall => CrossContract::delegate_call(&self.contract_id, &self.function_name, &self.args),
            CallType::StaticCall => CrossContract::static_call(&self.contract_id, &self.function_name, &self.args),
        }
    }
    
    /// Execute the contract call with typed result
    pub fn execute_typed<R>(self) -> Result<R>
    where
        R: for<'de> Deserialize<'de>,
    {
        let result_bytes = self.execute()?;
        let result: R = serde_json::from_slice(&result_bytes)?;
        Ok(result)
    }
}

/// Contract interface for type-safe contract interactions
pub trait ContractInterface {
    /// Get the contract ID
    fn contract_id(&self) -> &str;
    
    /// Call a function on the contract
    fn call_function(&self, function_name: &str, args: &[u8]) -> Result<Vec<u8>>;
}

/// Generic contract wrapper
pub struct Contract {
    id: String,
}

impl Contract {
    /// Create a new contract wrapper
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
        }
    }
    
    /// Create a contract call builder
    pub fn call(&self, function_name: &str) -> ContractCall {
        ContractCall::new(&self.id, function_name)
    }
}

impl ContractInterface for Contract {
    fn contract_id(&self) -> &str {
        &self.id
    }
    
    fn call_function(&self, function_name: &str, args: &[u8]) -> Result<Vec<u8>> {
        CrossContract::call(&self.id, function_name, args)
    }
}

/// Contract factory for creating contract instances
pub struct ContractFactory;

impl ContractFactory {
    /// Create a contract from an ID
    pub fn create_contract(id: &str) -> Contract {
        Contract::new(id)
    }
    
    /// Create a contract from a registry entry
    pub fn create_contract_from_registry(
        registry: &ContractRegistry,
        name: &str,
    ) -> Option<Contract> {
        registry.get(name).map(|address| Contract::new(address))
    }
}

/// Contract call result with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallResult {
    pub success: bool,
    pub data: Vec<u8>,
    pub gas_used: u64,
    pub error: Option<String>,
}

impl CallResult {
    /// Create a successful call result
    pub fn success(data: Vec<u8>, gas_used: u64) -> Self {
        Self {
            success: true,
            data,
            gas_used,
            error: None,
        }
    }
    
    /// Create a failed call result
    pub fn error(error: String, gas_used: u64) -> Self {
        Self {
            success: false,
            data: Vec::new(),
            gas_used,
            error: Some(error),
        }
    }
    
    /// Check if the call was successful
    pub fn is_success(&self) -> bool {
        self.success
    }
    
    /// Get the result data
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    
    /// Get the gas used
    pub fn gas_used(&self) -> u64 {
        self.gas_used
    }
    
    /// Get the error message if any
    pub fn error_message(&self) -> Option<&String> {
        self.error.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cross_contract_call() {
        let result = CrossContract::call("contract1", "get_value", b"{}");
        assert!(result.is_ok());
        let data = result.unwrap();
        assert!(data.starts_with(b"call_contract1_get_value"));
    }
    
    #[test]
    fn test_cross_contract_call_typed() {
        let args = serde_json::json!({"amount": 42});
        let result: Result<String> = CrossContract::call_typed("contract1", "get_value", &args);
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_contract_registry() {
        let mut registry = ContractRegistry::new();
        registry.register("token", "0x123...");
        registry.register("nft", "0x456...");
        
        assert!(registry.contains("token"));
        assert!(registry.contains("nft"));
        assert!(!registry.contains("unknown"));
        
        assert_eq!(registry.get("token"), Some(&"0x123...".to_string()));
        assert_eq!(registry.list().len(), 2);
    }
    
    #[test]
    fn test_contract_call_builder() {
        let call = ContractCall::new("contract1", "transfer")
            .arg(&"0x123...")
            .arg(&42u64)
            .call_type(CallType::Call);
        
        let result = call.execute();
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_contract_wrapper() {
        let contract = Contract::new("contract1");
        assert_eq!(contract.contract_id(), "contract1");
        
        let call = contract.call("get_balance");
        let result = call.execute();
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_call_result() {
        let success_result = CallResult::success(b"success".to_vec(), 1000);
        assert!(success_result.is_success());
        assert_eq!(success_result.data(), b"success");
        assert_eq!(success_result.gas_used(), 1000);
        assert!(success_result.error.is_none());
        
        let error_result = CallResult::error("Out of gas".to_string(), 500);
        assert!(!error_result.is_success());
        assert_eq!(error_result.error, Some("Out of gas".to_string()));
        assert_eq!(error_result.gas_used(), 500);
    }
}
