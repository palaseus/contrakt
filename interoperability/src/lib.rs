//! Contrakt Interoperability Module
//! 
//! Provides cross-chain communication, bridge functionality, and IBC-like messaging
//! for connecting Contrakt with other blockchain networks.

pub mod bridge;
pub mod cross_chain;
pub mod ibc;
pub mod ethereum;
pub mod cosmos;
pub mod substrate;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Interoperability manager for cross-chain communication
pub struct InteroperabilityManager {
    bridges: HashMap<String, Arc<dyn Bridge>>,
    cross_chain_messages: Arc<RwLock<Vec<CrossChainMessage>>>,
    supported_chains: HashMap<String, ChainInfo>,
}

/// Information about a supported blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainInfo {
    pub chain_id: String,
    pub name: String,
    pub rpc_url: String,
    pub chain_type: ChainType,
    pub supported_features: Vec<String>,
}

/// Types of blockchains supported
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChainType {
    Ethereum,
    Cosmos,
    Substrate,
    Contrakt,
    Other(String),
}

/// Cross-chain message for communication between chains
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossChainMessage {
    pub id: String,
    pub source_chain: String,
    pub target_chain: String,
    pub message_type: MessageType,
    pub payload: Vec<u8>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub status: MessageStatus,
}

/// Types of cross-chain messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    ContractCall,
    TokenTransfer,
    DataTransfer,
    Governance,
    Custom(String),
}

/// Status of a cross-chain message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageStatus {
    Pending,
    Sent,
    Delivered,
    Failed,
    Timeout,
}

impl InteroperabilityManager {
    /// Create a new interoperability manager
    pub fn new() -> Self {
        Self {
            bridges: HashMap::new(),
            cross_chain_messages: Arc::new(RwLock::new(Vec::new())),
            supported_chains: HashMap::new(),
        }
    }

    /// Register a new bridge
    pub async fn register_bridge(&mut self, name: String, bridge: Arc<dyn Bridge>) {
        self.bridges.insert(name, bridge);
    }

    /// Add support for a new blockchain
    pub fn add_chain(&mut self, chain_info: ChainInfo) {
        self.supported_chains.insert(chain_info.chain_id.clone(), chain_info);
    }

    /// Send a cross-chain message
    pub async fn send_message(&self, message: CrossChainMessage) -> Result<String, anyhow::Error> {
        let message_id = Uuid::new_v4().to_string();
        let mut message = message;
        message.id = message_id.clone();
        message.status = MessageStatus::Pending;

        // Store the message
        {
            let mut messages = self.cross_chain_messages.write().await;
            messages.push(message.clone());
        }

        // Find appropriate bridge and send
        if let Some(bridge) = self.bridges.get(&message.source_chain) {
            bridge.send_message(message).await?;
        } else {
            return Err(anyhow::anyhow!("No bridge found for chain: {}", message.source_chain));
        }

        Ok(message_id)
    }

    /// Get all cross-chain messages
    pub async fn get_messages(&self) -> Vec<CrossChainMessage> {
        self.cross_chain_messages.read().await.clone()
    }

    /// Get messages by status
    pub async fn get_messages_by_status(&self, status: MessageStatus) -> Vec<CrossChainMessage> {
        self.cross_chain_messages
            .read()
            .await
            .iter()
            .filter(|msg| std::mem::discriminant(&msg.status) == std::mem::discriminant(&status))
            .cloned()
            .collect()
    }

    /// Get supported chains
    pub fn get_supported_chains(&self) -> Vec<ChainInfo> {
        self.supported_chains.values().cloned().collect()
    }
}

/// Trait for bridge implementations
#[async_trait::async_trait]
pub trait Bridge: Send + Sync {
    /// Get the chain ID this bridge connects to
    fn chain_id(&self) -> &str;
    
    /// Send a cross-chain message
    async fn send_message(&self, message: CrossChainMessage) -> Result<(), anyhow::Error>;
    
    /// Receive and process incoming messages
    async fn receive_messages(&self) -> Result<Vec<CrossChainMessage>, anyhow::Error>;
    
    /// Verify a message's authenticity
    async fn verify_message(&self, message: &CrossChainMessage) -> Result<bool, anyhow::Error>;
    
    /// Get bridge status
    async fn get_status(&self) -> BridgeStatus;
}

/// Status of a bridge connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeStatus {
    pub is_connected: bool,
    pub last_heartbeat: chrono::DateTime<chrono::Utc>,
    pub pending_messages: u32,
    pub error_count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    struct MockBridge {
        chain_id: String,
    }

    #[async_trait::async_trait]
    impl Bridge for MockBridge {
        fn chain_id(&self) -> &str {
            &self.chain_id
        }

        async fn send_message(&self, _message: CrossChainMessage) -> Result<(), anyhow::Error> {
            Ok(())
        }

        async fn receive_messages(&self) -> Result<Vec<CrossChainMessage>, anyhow::Error> {
            Ok(vec![])
        }

        async fn verify_message(&self, _message: &CrossChainMessage) -> Result<bool, anyhow::Error> {
            Ok(true)
        }

        async fn get_status(&self) -> BridgeStatus {
            BridgeStatus {
                is_connected: true,
                last_heartbeat: chrono::Utc::now(),
                pending_messages: 0,
                error_count: 0,
            }
        }
    }

    #[tokio::test]
    async fn test_interoperability_manager() {
        let mut manager = InteroperabilityManager::new();
        
        // Add a mock bridge
        let bridge = Arc::new(MockBridge {
            chain_id: "ethereum".to_string(),
        });
        manager.register_bridge("ethereum".to_string(), bridge).await;
        
        // Add chain info
        let chain_info = ChainInfo {
            chain_id: "ethereum".to_string(),
            name: "Ethereum".to_string(),
            rpc_url: "https://eth-mainnet.alchemyapi.io/v2/your-api-key".to_string(),
            chain_type: ChainType::Ethereum,
            supported_features: vec!["erc20".to_string(), "erc721".to_string()],
        };
        manager.add_chain(chain_info);
        
        // Test sending a message
        let message = CrossChainMessage {
            id: "".to_string(),
            source_chain: "ethereum".to_string(),
            target_chain: "contrakt".to_string(),
            message_type: MessageType::TokenTransfer,
            payload: b"test payload".to_vec(),
            timestamp: chrono::Utc::now(),
            status: MessageStatus::Pending,
        };
        
        let result = manager.send_message(message).await;
        assert!(result.is_ok());
        
        // Test getting messages
        let messages = manager.get_messages().await;
        assert_eq!(messages.len(), 1);
        
        // Test getting supported chains
        let chains = manager.get_supported_chains();
        assert_eq!(chains.len(), 1);
        assert_eq!(chains[0].name, "Ethereum");
    }
}
