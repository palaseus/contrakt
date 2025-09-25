//! Blockchain core implementation

use anyhow::Result;
use crate::vm::WasmVM;
use crate::state::{State, Account, Event};
use serde_json::Value;

/// Blockchain instance
pub struct Blockchain {
    state: State,
    vm: WasmVM,
    block_number: u64,
    transaction_index: u32,
}

impl Blockchain {
    /// Create a new blockchain instance
    pub fn new() -> Result<Self> {
        let state = State::new();
        let vm = WasmVM::new()?;
        
        Ok(Self {
            state,
            vm,
            block_number: 0,
            transaction_index: 0,
        })
    }
    
    /// Deploy a contract
    pub fn deploy_contract(
        &mut self,
        address: &str,
        wasm_code: Vec<u8>,
    ) -> Result<String> {
        // Deploy the contract to state
        self.state.deploy_contract(address, wasm_code.clone())?;
        
        // Load the module in the VM
        let _module = self.vm.load_module(&wasm_code)?;
        
        // Emit deployment event
        let event = Event {
            contract_id: address.to_string(),
            event_type: "ContractDeployed".to_string(),
            data: serde_json::json!({
                "address": address,
                "code_size": wasm_code.len()
            }),
            block_number: self.block_number,
            transaction_index: self.transaction_index,
        };
        self.state.add_event(event);
        
        self.transaction_index += 1;
        
        Ok(address.to_string())
    }
    
    /// Call a contract function
    pub fn call_contract(
        &mut self,
        contract_id: &str,
        function_name: &str,
        args: Value,
    ) -> Result<Value> {
        // Get the contract account
        let account = self.state.get_account(contract_id)
            .ok_or_else(|| anyhow::anyhow!("Contract not found: {}", contract_id))?;
        
        let code = account.code.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Contract has no code"))?;
        
        // Load the module
        let module = self.vm.load_module(code)?;
        
        // Reset gas for this call
        self.vm.reset_gas(1_000_000);
        
        // Convert args to WASM values (simplified)
        let wasm_args = self.convert_args_to_wasm(args.clone())?;
        
        // Execute the function
        let results = self.vm.execute_function(&module, function_name, wasm_args)?;
        
        // Convert results back to JSON
        let result = self.convert_wasm_to_json(results)?;
        
        // Emit call event
        let event = Event {
            contract_id: contract_id.to_string(),
            event_type: "FunctionCalled".to_string(),
            data: serde_json::json!({
                "function": function_name,
                "args": args,
                "result": result,
                "gas_consumed": self.vm.gas_consumed()
            }),
            block_number: self.block_number,
            transaction_index: self.transaction_index,
        };
        self.state.add_event(event);
        
        self.transaction_index += 1;
        
        Ok(result)
    }
    
    /// Get contract storage
    pub fn get_storage(&self, contract_id: &str, key: &str) -> Option<Vec<u8>> {
        self.state.get_storage(contract_id)
            .and_then(|storage| storage.get(key).cloned())
    }
    
    /// Set contract storage
    pub fn set_storage(&mut self, contract_id: &str, key: String, value: Vec<u8>) {
        if let Some(storage) = self.state.get_storage_mut(contract_id) {
            storage.set(key, value);
        }
    }
    
    /// Get all events
    pub fn get_events(&self) -> &[Event] {
        self.state.get_events()
    }
    
    /// Get events for a specific contract
    pub fn get_contract_events(&self, contract_id: &str) -> Vec<&Event> {
        self.state.get_contract_events(contract_id)
    }
    
    /// Get account by address
    pub fn get_account(&self, address: &str) -> Option<&Account> {
        self.state.get_account(address)
    }
    
    /// Create a new account
    pub fn create_account(&mut self, address: &str) -> &mut Account {
        self.state.get_or_create_account(address)
    }
    
    /// Convert JSON args to WASM values (simplified implementation)
    fn convert_args_to_wasm(&self, args: Value) -> Result<Vec<wasmtime::Val>> {
        // This is a simplified conversion
        // In a real implementation, you'd need proper type mapping
        match args {
            Value::Array(arr) => {
                let mut wasm_args = Vec::new();
                for val in arr {
                    if let Some(num) = val.as_i64() {
                        wasm_args.push(wasmtime::Val::I32(num as i32));
                    }
                }
                Ok(wasm_args)
            }
            _ => Ok(vec![]),
        }
    }
    
    /// Convert WASM values to JSON (simplified implementation)
    fn convert_wasm_to_json(&self, values: Vec<wasmtime::Val>) -> Result<Value> {
        // This is a simplified conversion
        // In a real implementation, you'd need proper type mapping
        let mut results = Vec::new();
        for val in values {
            match val {
                wasmtime::Val::I32(i) => results.push(Value::Number(i.into())),
                wasmtime::Val::I64(i) => results.push(Value::Number(i.into())),
                _ => {} // Handle other types as needed
            }
        }
        Ok(Value::Array(results))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_blockchain_creation() {
        let blockchain = Blockchain::new();
        assert!(blockchain.is_ok());
    }
    
    #[test]
    fn test_account_creation() {
        let mut blockchain = Blockchain::new().unwrap();
        let account = blockchain.create_account("alice");
        assert_eq!(account.address, "alice");
        assert_eq!(account.balance, 0);
    }
    
    #[test]
    fn test_storage_operations() {
        let mut blockchain = Blockchain::new().unwrap();
        
        // Create a contract account and deploy it with minimal valid WASM
        let wasm_code = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]; // Minimal WASM module
        blockchain.deploy_contract("contract1", wasm_code).unwrap();
        
        // Set storage
        blockchain.set_storage("contract1", "key1".to_string(), b"value1".to_vec());
        
        // Get storage
        let value = blockchain.get_storage("contract1", "key1");
        assert_eq!(value, Some(b"value1".to_vec()));
    }
}