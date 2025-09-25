//! Rust Counter Contract - A simple counter with advanced features
//! This contract demonstrates:
//! - State management
//! - Function calls
//! - Event emission
//! - Access control
//! - Error handling

use contrakt_sdk::{storage::Storage, events::EventLogger};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CounterState {
    pub count: u64,
    pub owner: String,
    pub max_count: u64,
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CounterContract {
    state: CounterState,
}

impl CounterContract {
    pub fn new() -> Self {
        Self {
            state: CounterState {
                count: 0,
                owner: "".to_string(),
                max_count: 1000000,
                paused: false,
            },
        }
    }

    pub fn init(&mut self, owner: &str, max_count: u64) -> Result<(), String> {
        if self.state.owner != "" {
            return Err("Contract already initialized".to_string());
        }
        
        self.state.owner = owner.to_string();
        self.state.max_count = max_count;
        
        Storage::set_typed("owner", &self.state.owner);
        Storage::set_typed("count", &self.state.count);
        Storage::set_typed("max_count", &self.state.max_count);
        Storage::set_typed("paused", &self.state.paused);
        
        EventLogger::log("CounterInitialized", &serde_json::json!({
            "owner": owner,
            "max_count": max_count
        }));
        
        Ok(())
    }

    pub fn increment(&mut self) -> Result<u64, String> {
        if self.state.paused {
            return Err("Contract is paused".to_string());
        }
        
        if self.state.count >= self.state.max_count {
            return Err("Maximum count reached".to_string());
        }
        
        self.state.count += 1;
        Storage::set_typed("count", &self.state.count);
        
        EventLogger::log("CounterIncremented", &serde_json::json!({
            "new_count": self.state.count
        }));
        
        Ok(self.state.count)
    }

    pub fn decrement(&mut self) -> Result<u64, String> {
        if self.state.paused {
            return Err("Contract is paused".to_string());
        }
        
        if self.state.count == 0 {
            return Err("Counter cannot go below zero".to_string());
        }
        
        self.state.count -= 1;
        Storage::set_typed("count", &self.state.count);
        
        EventLogger::log("CounterDecremented", &serde_json::json!({
            "new_count": self.state.count
        }));
        
        Ok(self.state.count)
    }

    pub fn reset(&mut self) -> Result<(), String> {
        let caller = "msg.sender"; // In real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can reset".to_string());
        }
        
        self.state.count = 0;
        Storage::set_typed("count", &self.state.count);
        
        EventLogger::log("CounterReset", &serde_json::json!({
            "owner": caller
        }));
        
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), String> {
        let caller = "msg.sender"; // In real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can pause".to_string());
        }
        
        self.state.paused = true;
        Storage::set_typed("paused", &self.state.paused);
        
        EventLogger::log("CounterPaused", &serde_json::json!({
            "owner": caller
        }));
        
        Ok(())
    }

    pub fn unpause(&mut self) -> Result<(), String> {
        let caller = "msg.sender"; // In real implementation, this would be the caller's address
        if caller != self.state.owner {
            return Err("Only owner can unpause".to_string());
        }
        
        self.state.paused = false;
        Storage::set_typed("paused", &self.state.paused);
        
        EventLogger::log("CounterUnpaused", &serde_json::json!({
            "owner": caller
        }));
        
        Ok(())
    }

    pub fn get_count(&self) -> u64 {
        self.state.count
    }

    pub fn get_owner(&self) -> String {
        self.state.owner.clone()
    }

    pub fn is_paused(&self) -> bool {
        self.state.paused
    }
}
