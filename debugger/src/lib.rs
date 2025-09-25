//! WASM Contract Debugger for step-through execution

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use wasmtime::*;

/// Debugger for WASM contract execution
pub struct ContractDebugger {
    engine: Engine,
    store: Store<DebuggerState>,
    instance: Option<Instance>,
    breakpoints: Vec<Breakpoint>,
    call_stack: Vec<CallFrame>,
    variables: HashMap<String, DebugValue>,
}

/// Debugger state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebuggerState {
    pub current_line: u32,
    pub current_function: String,
    pub is_running: bool,
    pub is_paused: bool,
    pub step_mode: StepMode,
    pub watch_variables: Vec<String>,
}

/// Step mode for debugging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepMode {
    StepInto,
    StepOver,
    StepOut,
    Continue,
}

/// Breakpoint information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Breakpoint {
    pub id: String,
    pub line: u32,
    pub function: String,
    pub condition: Option<String>,
    pub is_enabled: bool,
}

/// Call frame information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallFrame {
    pub function_name: String,
    pub line: u32,
    pub variables: HashMap<String, DebugValue>,
    pub return_value: Option<DebugValue>,
}

/// Debug value types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DebugValue {
    Int32(i32),
    Int64(i64),
    Float32(f32),
    Float64(f64),
    String(String),
    Bytes(Vec<u8>),
    Array(Vec<DebugValue>),
    Object(HashMap<String, DebugValue>),
}

/// Debugger commands
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DebugCommand {
    StepInto,
    StepOver,
    StepOut,
    Continue,
    Pause,
    Stop,
    SetBreakpoint { line: u32, function: String },
    RemoveBreakpoint { id: String },
    ListBreakpoints,
    ListVariables,
    WatchVariable { name: String },
    UnwatchVariable { name: String },
    EvaluateExpression { expression: String },
    GetCallStack,
    GetCurrentLine,
}

/// Debugger response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

impl ContractDebugger {
    /// Create a new contract debugger
    pub fn new() -> Result<Self> {
        let engine = Engine::default();
        let state = DebuggerState {
            current_line: 0,
            current_function: String::new(),
            is_running: false,
            is_paused: false,
            step_mode: StepMode::Continue,
            watch_variables: Vec::new(),
        };
        let store = Store::new(&engine, state);
        
        Ok(Self {
            engine,
            store,
            instance: None,
            breakpoints: Vec::new(),
            call_stack: Vec::new(),
            variables: HashMap::new(),
        })
    }
    
    /// Load a WASM contract for debugging
    pub fn load_contract(&mut self, wasm_bytes: &[u8]) -> Result<()> {
        let module = Module::new(&self.engine, wasm_bytes)?;
        let instance = Instance::new(&mut self.store, &module, &[])?;
        
        self.instance = Some(instance);
        Ok(())
    }
    
    /// Start debugging session
    pub fn start_debugging(&mut self) -> Result<()> {
        if self.instance.is_none() {
            return Err(anyhow::anyhow!("No contract loaded"));
        }
        
        self.store.data_mut().is_running = true;
        self.store.data_mut().is_paused = false;
        
        Ok(())
    }
    
    /// Execute a debug command
    pub fn execute_command(&mut self, command: DebugCommand) -> Result<DebugResponse> {
        match command {
            DebugCommand::StepInto => self.step_into(),
            DebugCommand::StepOver => self.step_over(),
            DebugCommand::StepOut => self.step_out(),
            DebugCommand::Continue => self.continue_execution(),
            DebugCommand::Pause => self.pause_execution(),
            DebugCommand::Stop => self.stop_execution(),
            DebugCommand::SetBreakpoint { line, function } => self.set_breakpoint(line, function),
            DebugCommand::RemoveBreakpoint { id } => self.remove_breakpoint(id),
            DebugCommand::ListBreakpoints => self.list_breakpoints(),
            DebugCommand::ListVariables => self.list_variables(),
            DebugCommand::WatchVariable { name } => self.watch_variable(name),
            DebugCommand::UnwatchVariable { name } => self.unwatch_variable(name),
            DebugCommand::EvaluateExpression { expression } => self.evaluate_expression(expression),
            DebugCommand::GetCallStack => self.get_call_stack(),
            DebugCommand::GetCurrentLine => self.get_current_line(),
        }
    }
    
    /// Step into the next instruction
    fn step_into(&mut self) -> Result<DebugResponse> {
        self.store.data_mut().step_mode = StepMode::StepInto;
        self.store.data_mut().is_paused = false;
        
        // Simulate stepping into
        self.store.data_mut().current_line += 1;
        
        Ok(DebugResponse {
            success: true,
            message: "Stepped into".to_string(),
            data: Some(serde_json::json!({
                "line": self.store.data().current_line,
                "function": self.store.data().current_function
            })),
        })
    }
    
    /// Step over the current instruction
    fn step_over(&mut self) -> Result<DebugResponse> {
        self.store.data_mut().step_mode = StepMode::StepOver;
        self.store.data_mut().is_paused = false;
        
        // Simulate stepping over
        self.store.data_mut().current_line += 1;
        
        Ok(DebugResponse {
            success: true,
            message: "Stepped over".to_string(),
            data: Some(serde_json::json!({
                "line": self.store.data().current_line,
                "function": self.store.data().current_function
            })),
        })
    }
    
    /// Step out of the current function
    fn step_out(&mut self) -> Result<DebugResponse> {
        self.store.data_mut().step_mode = StepMode::StepOut;
        self.store.data_mut().is_paused = false;
        
        // Simulate stepping out
        if !self.call_stack.is_empty() {
            self.call_stack.pop();
        }
        
        Ok(DebugResponse {
            success: true,
            message: "Stepped out".to_string(),
            data: Some(serde_json::json!({
                "line": self.store.data().current_line,
                "function": self.store.data().current_function
            })),
        })
    }
    
    /// Continue execution
    fn continue_execution(&mut self) -> Result<DebugResponse> {
        self.store.data_mut().step_mode = StepMode::Continue;
        self.store.data_mut().is_paused = false;
        
        Ok(DebugResponse {
            success: true,
            message: "Continued execution".to_string(),
            data: None,
        })
    }
    
    /// Pause execution
    fn pause_execution(&mut self) -> Result<DebugResponse> {
        self.store.data_mut().is_paused = true;
        
        Ok(DebugResponse {
            success: true,
            message: "Execution paused".to_string(),
            data: None,
        })
    }
    
    /// Stop execution
    fn stop_execution(&mut self) -> Result<DebugResponse> {
        self.store.data_mut().is_running = false;
        self.store.data_mut().is_paused = true;
        
        Ok(DebugResponse {
            success: true,
            message: "Execution stopped".to_string(),
            data: None,
        })
    }
    
    /// Set a breakpoint
    fn set_breakpoint(&mut self, line: u32, function: String) -> Result<DebugResponse> {
        let breakpoint = Breakpoint {
            id: uuid::Uuid::new_v4().to_string(),
            line,
            function,
            condition: None,
            is_enabled: true,
        };
        
        self.breakpoints.push(breakpoint.clone());
        
        Ok(DebugResponse {
            success: true,
            message: "Breakpoint set".to_string(),
            data: Some(serde_json::to_value(breakpoint)?),
        })
    }
    
    /// Remove a breakpoint
    fn remove_breakpoint(&mut self, id: String) -> Result<DebugResponse> {
        let initial_len = self.breakpoints.len();
        self.breakpoints.retain(|bp| bp.id != id);
        
        if self.breakpoints.len() < initial_len {
            Ok(DebugResponse {
                success: true,
                message: "Breakpoint removed".to_string(),
                data: None,
            })
        } else {
            Ok(DebugResponse {
                success: false,
                message: "Breakpoint not found".to_string(),
                data: None,
            })
        }
    }
    
    /// List all breakpoints
    fn list_breakpoints(&self) -> Result<DebugResponse> {
        Ok(DebugResponse {
            success: true,
            message: "Breakpoints listed".to_string(),
            data: Some(serde_json::to_value(&self.breakpoints)?),
        })
    }
    
    /// List all variables
    fn list_variables(&self) -> Result<DebugResponse> {
        Ok(DebugResponse {
            success: true,
            message: "Variables listed".to_string(),
            data: Some(serde_json::to_value(&self.variables)?),
        })
    }
    
    /// Watch a variable
    fn watch_variable(&mut self, name: String) -> Result<DebugResponse> {
        self.store.data_mut().watch_variables.push(name.clone());
        
        Ok(DebugResponse {
            success: true,
            message: format!("Watching variable: {}", name),
            data: None,
        })
    }
    
    /// Unwatch a variable
    fn unwatch_variable(&mut self, name: String) -> Result<DebugResponse> {
        self.store.data_mut().watch_variables.retain(|v| v != &name);
        
        Ok(DebugResponse {
            success: true,
            message: format!("Stopped watching variable: {}", name),
            data: None,
        })
    }
    
    /// Evaluate an expression
    fn evaluate_expression(&self, expression: String) -> Result<DebugResponse> {
        // Simplified expression evaluation
        let result = match expression.as_str() {
            "current_line" => DebugValue::Int32(self.store.data().current_line as i32),
            "is_running" => DebugValue::String(self.store.data().is_running.to_string()),
            "is_paused" => DebugValue::String(self.store.data().is_paused.to_string()),
            _ => DebugValue::String("Unknown expression".to_string()),
        };
        
        Ok(DebugResponse {
            success: true,
            message: "Expression evaluated".to_string(),
            data: Some(serde_json::to_value(result)?),
        })
    }
    
    /// Get call stack
    fn get_call_stack(&self) -> Result<DebugResponse> {
        Ok(DebugResponse {
            success: true,
            message: "Call stack retrieved".to_string(),
            data: Some(serde_json::to_value(&self.call_stack)?),
        })
    }
    
    /// Get current line
    fn get_current_line(&self) -> Result<DebugResponse> {
        Ok(DebugResponse {
            success: true,
            message: "Current line retrieved".to_string(),
            data: Some(serde_json::json!({
                "line": self.store.data().current_line,
                "function": self.store.data().current_function
            })),
        })
    }
    
    /// Check if execution should pause at current line
    pub fn should_pause(&self) -> bool {
        if self.store.data().is_paused {
            return true;
        }
        
        // Check breakpoints
        for breakpoint in &self.breakpoints {
            if breakpoint.is_enabled && 
               breakpoint.line == self.store.data().current_line &&
               breakpoint.function == self.store.data().current_function {
                return true;
            }
        }
        
        // Check step mode
        match self.store.data().step_mode {
            StepMode::StepInto | StepMode::StepOver => true,
            StepMode::StepOut => !self.call_stack.is_empty(),
            StepMode::Continue => false,
        }
    }
    
    /// Update variable values
    pub fn update_variables(&mut self, variables: HashMap<String, DebugValue>) {
        self.variables.extend(variables);
    }
    
    /// Get debugger state
    pub fn get_state(&self) -> &DebuggerState {
        self.store.data()
    }
    
    /// Get breakpoints
    pub fn get_breakpoints(&self) -> &[Breakpoint] {
        &self.breakpoints
    }
    
    /// Get call stack
    pub fn get_call_stack_data(&self) -> &[CallFrame] {
        &self.call_stack
    }
}

/// Debugger session manager
pub struct DebuggerSession {
    debugger: ContractDebugger,
    pub session_id: String,
    contract_name: String,
    start_time: std::time::Instant,
}

impl DebuggerSession {
    /// Create a new debugger session
    pub fn new(contract_name: &str) -> Self {
        Self {
            debugger: ContractDebugger::new().unwrap(),
            session_id: uuid::Uuid::new_v4().to_string(),
            contract_name: contract_name.to_string(),
            start_time: std::time::Instant::now(),
        }
    }
    
    /// Load contract into debugger
    pub fn load_contract(&mut self, wasm_bytes: &[u8]) -> Result<()> {
        self.debugger.load_contract(wasm_bytes)
    }
    
    /// Start debugging session
    pub fn start(&mut self) -> Result<()> {
        self.debugger.start_debugging()
    }
    
    /// Execute debug command
    pub fn execute_command(&mut self, command: DebugCommand) -> Result<DebugResponse> {
        self.debugger.execute_command(command)
    }
    
    /// Get session information
    pub fn get_session_info(&self) -> serde_json::Value {
        serde_json::json!({
            "session_id": self.session_id,
            "contract_name": self.contract_name,
            "start_time": self.start_time.elapsed().as_secs(),
            "state": self.debugger.get_state(),
            "breakpoints": self.debugger.get_breakpoints(),
            "call_stack": self.debugger.get_call_stack_data()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_debugger_creation() {
        let debugger = ContractDebugger::new();
        assert!(debugger.is_ok());
    }
    
    #[test]
    fn test_debugger_session() {
        let session = DebuggerSession::new("test_contract");
        assert_eq!(session.contract_name, "test_contract");
    }
    
    #[test]
    fn test_breakpoint_operations() {
        let mut debugger = ContractDebugger::new().unwrap();
        
        // Set breakpoint
        let response = debugger.execute_command(DebugCommand::SetBreakpoint {
            line: 10,
            function: "main".to_string(),
        }).unwrap();
        assert!(response.success);
        
        // List breakpoints
        let response = debugger.execute_command(DebugCommand::ListBreakpoints).unwrap();
        assert!(response.success);
        
        // Remove breakpoint
        let breakpoints = debugger.get_breakpoints();
        if !breakpoints.is_empty() {
            let response = debugger.execute_command(DebugCommand::RemoveBreakpoint {
                id: breakpoints[0].id.clone(),
            }).unwrap();
            assert!(response.success);
        }
    }
}
