//! Hello World Smart Contract in Rust

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Simple counter contract
pub struct Counter {
    value: u64,
    owner: String,
}

impl Counter {
    /// Initialize the counter
    pub fn new(owner: String) -> Self {
        Self {
            value: 0,
            owner,
        }
    }
    
    /// Get the current counter value
    pub fn get_value(&self) -> u64 {
        self.value
    }
    
    /// Increment the counter
    pub fn increment(&mut self) -> u64 {
        self.value += 1;
        self.value
    }
    
    /// Decrement the counter
    pub fn decrement(&mut self) -> u64 {
        if self.value > 0 {
            self.value -= 1;
        }
        self.value
    }
    
    /// Get the owner
    pub fn get_owner(&self) -> &str {
        &self.owner
    }
    
    /// Set a new value (only owner can do this)
    pub fn set_value(&mut self, new_value: u64, caller: &str) -> Result<u64, String> {
        if caller != self.owner {
            return Err("Only owner can set value".to_string());
        }
        self.value = new_value;
        Ok(self.value)
    }
}

/// Contract state
#[derive(Serialize, Deserialize)]
pub struct ContractState {
    pub counter: Counter,
    pub events: Vec<String>,
}

impl ContractState {
    pub fn new(owner: String) -> Self {
        Self {
            counter: Counter::new(owner),
            events: Vec::new(),
        }
    }
    
    /// Handle contract calls
    pub fn handle_call(&mut self, function: &str, args: serde_json::Value) -> Result<serde_json::Value, String> {
        match function {
            "get_value" => Ok(serde_json::json!(self.counter.get_value())),
            "increment" => {
                let new_value = self.counter.increment();
                self.events.push(format!("Counter incremented to {}", new_value));
                Ok(serde_json::json!(new_value))
            }
            "decrement" => {
                let new_value = self.counter.decrement();
                self.events.push(format!("Counter decremented to {}", new_value));
                Ok(serde_json::json!(new_value))
            }
            "get_owner" => Ok(serde_json::json!(self.counter.get_owner())),
            "set_value" => {
                let caller = args.get("caller").and_then(|v| v.as_str()).unwrap_or("");
                let new_value = args.get("value").and_then(|v| v.as_u64()).unwrap_or(0);
                match self.counter.set_value(new_value, caller) {
                    Ok(value) => {
                        self.events.push(format!("Counter set to {} by {}", value, caller));
                        Ok(serde_json::json!(value))
                    }
                    Err(e) => Err(e)
                }
            }
            _ => Err(format!("Unknown function: {}", function))
        }
    }
}
