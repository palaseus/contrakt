//! Bridge module for cross-chain communication

use serde::{Deserialize, Serialize};

/// Bridge configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeConfig {
    pub name: String,
    pub chain_id: String,
    pub rpc_url: String,
    pub enabled: bool,
}

/// Bridge status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeStatus {
    pub is_connected: bool,
    pub last_heartbeat: chrono::DateTime<chrono::Utc>,
    pub pending_messages: u32,
    pub error_count: u32,
}

/// Bridge manager
pub struct BridgeManager {
    bridges: std::collections::HashMap<String, BridgeConfig>,
}

impl BridgeManager {
    /// Create a new bridge manager
    pub fn new() -> Self {
        Self {
            bridges: std::collections::HashMap::new(),
        }
    }

    /// Add a bridge
    pub fn add_bridge(&mut self, config: BridgeConfig) {
        self.bridges.insert(config.name.clone(), config);
    }

    /// Get bridge status
    pub fn get_bridge_status(&self, name: &str) -> Option<BridgeStatus> {
        if self.bridges.contains_key(name) {
            Some(BridgeStatus {
                is_connected: true,
                last_heartbeat: chrono::Utc::now(),
                pending_messages: 0,
                error_count: 0,
            })
        } else {
            None
        }
    }
}
