//! WASM Virtual Machine for Smart Contract Execution

use wasmtime::*;
use anyhow::Result;
use std::collections::HashMap;
use crate::gas::GasMeter;
use crate::syscalls::SyscallHandler;

/// WASM Virtual Machine for executing smart contracts
pub struct WasmVM {
    engine: Engine,
    store: Store<VMContext>,
    syscall_handler: SyscallHandler,
}

/// Context passed to WASM modules during execution
#[derive(Clone)]
pub struct VMContext {
    pub gas_meter: GasMeter,
    pub caller: String,
    pub contract_id: String,
    pub state: HashMap<String, Vec<u8>>,
}

impl WasmVM {
    /// Create a new WASM VM instance
    pub fn new() -> Result<Self> {
        let mut config = Config::new();
        config.wasm_multi_memory(false);
        config.wasm_memory64(false);
        
        let engine = Engine::new(&config)?;
        let store = Store::new(&engine, VMContext {
            gas_meter: GasMeter::new(1_000_000), // 1M gas limit
            caller: String::new(),
            contract_id: String::new(),
            state: HashMap::new(),
        });
        
        let syscall_handler = SyscallHandler::new();
        
        Ok(Self {
            engine,
            store,
            syscall_handler,
        })
    }
    
    /// Load and compile a WASM module
    pub fn load_module(&mut self, wasm_bytes: &[u8]) -> Result<Module> {
        Module::new(&self.engine, wasm_bytes)
    }
    
    /// Execute a function in the loaded module
    pub fn execute_function(
        &mut self,
        module: &Module,
        function_name: &str,
        args: Vec<Val>,
    ) -> Result<Vec<Val>> {
        // Create instance with syscalls
        let mut linker = Linker::new(&self.engine);
        
        // Register syscall functions
        self.syscall_handler.register_functions(&mut linker)?;
        
        let instance = linker.instantiate(&mut self.store, module)?;
        
        // Get the function
        let func = instance
            .get_func(&mut self.store, function_name)
            .ok_or_else(|| anyhow::anyhow!("Function '{}' not found", function_name))?;
        
        // Execute with gas metering
        let mut results = vec![Val::I32(0); func.ty(&self.store).results().len()];
        
        func.call(&mut self.store, &args, &mut results)?;
        
        // Check gas consumption
        if self.store.data().gas_meter.is_exhausted() {
            return Err(anyhow::anyhow!("Gas limit exceeded"));
        }
        
        Ok(results)
    }
    
    /// Get the current gas consumption
    pub fn gas_consumed(&self) -> u64 {
        self.store.data().gas_meter.consumed()
    }
    
    /// Reset gas meter for new execution
    pub fn reset_gas(&mut self, limit: u64) {
        self.store.data_mut().gas_meter = GasMeter::new(limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_vm_creation() {
        let vm = WasmVM::new();
        assert!(vm.is_ok());
    }
    
    #[test]
    fn test_gas_metering() {
        let mut vm = WasmVM::new().unwrap();
        assert_eq!(vm.gas_consumed(), 0);
        
        vm.reset_gas(1000);
        assert_eq!(vm.gas_consumed(), 0);
    }
}