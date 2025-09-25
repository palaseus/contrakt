//! Cross-chain communication module

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Cross-chain message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossChainMessage {
    pub id: String,
    pub source_chain: String,
    pub target_chain: String,
    pub message_type: String,
    pub payload: Vec<u8>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Cross-chain manager
pub struct CrossChainManager {
    messages: std::collections::HashMap<String, CrossChainMessage>,
}

impl CrossChainManager {
    /// Create a new cross-chain manager
    pub fn new() -> Self {
        Self {
            messages: std::collections::HashMap::new(),
        }
    }

    /// Send a cross-chain message
    pub fn send_message(&mut self, message: CrossChainMessage) -> Result<()> {
        self.messages.insert(message.id.clone(), message);
        Ok(())
    }

    /// Get message by ID
    pub fn get_message(&self, id: &str) -> Option<&CrossChainMessage> {
        self.messages.get(id)
    }
}
