//! Networked blockchain that integrates with the existing runtime

use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;
use contrakt_runtime::Blockchain as CoreBlockchain;
use crate::messages::*;
use crate::p2p::NetworkNode;
use crate::consensus::PoAConsensus;

/// Networked blockchain that extends the core blockchain with networking
pub struct NetworkedBlockchain {
    /// Core blockchain instance
    core: Arc<RwLock<CoreBlockchain>>,
    /// Network node for peer-to-peer communication
    network: Arc<RwLock<NetworkNode>>,
    /// Consensus mechanism
    consensus: Arc<RwLock<PoAConsensus>>,
    /// Pending transactions
    pending_transactions: Arc<RwLock<Vec<Transaction>>>,
    /// Block history
    blocks: Arc<RwLock<Vec<Block>>>,
    /// Node configuration
    config: NodeConfig,
}

/// Node configuration
#[derive(Debug, Clone)]
pub struct NodeConfig {
    pub node_id: String,
    pub is_validator: bool,
    pub block_time: u64,
    pub max_pending_transactions: usize,
    pub listen_address: String,
    pub bootstrap_peers: Vec<String>,
}

impl NetworkedBlockchain {
    /// Create a new networked blockchain
    pub async fn new(config: NodeConfig) -> Result<Self> {
        // Create core blockchain
        let core = Arc::new(RwLock::new(CoreBlockchain::new()?));
        
        // Create network node
        let network = Arc::new(RwLock::new(NetworkNode::new()?));
        
        // Create consensus (empty validators for now)
        let consensus = Arc::new(RwLock::new(PoAConsensus::new(vec![], config.block_time)));
        
        // Create pending transactions storage
        let pending_transactions = Arc::new(RwLock::new(Vec::new()));
        
        // Create block history
        let blocks = Arc::new(RwLock::new(Vec::new()));
        
        let blockchain = Self {
            core,
            network,
            consensus,
            pending_transactions,
            blocks,
            config,
        };
        
        // Set up message handlers
        blockchain.setup_message_handlers().await?;
        
        Ok(blockchain)
    }
    
    /// Set up message handlers for the network
    async fn setup_message_handlers(&self) -> Result<()> {
        let pending_transactions = Arc::clone(&self.pending_transactions);
        let blocks = Arc::clone(&self.blocks);
        let consensus = Arc::clone(&self.consensus);
        let config = self.config.clone();
        
        // Transaction handler
        {
            let pending_transactions = Arc::clone(&pending_transactions);
            let max_pending = config.max_pending_transactions;
            
            self.network.write().await.register_handler("transaction", move |message| {
                if let NetworkMessage::Transaction(tx) = message {
                    // Add to pending transactions
                    let pending_clone = pending_transactions.clone();
                    tokio::spawn(async move {
                        let mut pending = pending_clone.write().await;
                        if pending.len() < max_pending {
                            pending.push(tx);
                        }
                    });
                }
                Ok(())
            });
        }
        
        // Block handler
        {
            let blocks = Arc::clone(&blocks);
            let consensus = Arc::clone(&consensus);
            
            self.network.write().await.register_handler("block", move |message| {
                if let NetworkMessage::Block(block) = message {
                    // Verify block
                    let consensus_clone = consensus.clone();
                    let blocks_clone = blocks.clone();
                    tokio::spawn(async move {
                        let consensus_guard = consensus_clone.read().await;
                        if consensus_guard.verify_block(&block).unwrap_or(false) {
                            // Add to block history
                            let mut blocks_guard = blocks_clone.write().await;
                            blocks_guard.push(block);
                        }
                    });
                }
                Ok(())
            });
        }
        
        Ok(())
    }
    
    /// Start the networked blockchain
    pub async fn start(&self) -> Result<()> {
        // Start network node
        self.network.write().await.start_listening(self.config.listen_address.clone()).await?;
        
        // Connect to bootstrap peers
        for peer_addr in &self.config.bootstrap_peers {
            self.network.write().await.connect_to_peer(peer_addr.clone()).await?;
        }
        
        // Start consensus if this node is a validator
        if self.config.is_validator {
            self.start_consensus().await?;
        }
        
        // Start message processing
        self.start_message_processing().await?;
        
        Ok(())
    }
    
    /// Start consensus mechanism
    async fn start_consensus(&self) -> Result<()> {
        let consensus = Arc::clone(&self.consensus);
        let pending_transactions = Arc::clone(&self.pending_transactions);
        let _blocks = Arc::clone(&self.blocks);
        let network = Arc::clone(&self.network);
        
        tokio::spawn(async move {
            loop {
                let should_produce = consensus.read().await.should_produce_block();
                
                if should_produce {
                    // Get pending transactions
                    let transactions = {
                        let mut pending = pending_transactions.write().await;
                        let txs = pending.drain(..).collect::<Vec<_>>();
                        txs
                    };
                    
                    if !transactions.is_empty() {
                        // Create new block
                        let current_validator = consensus.read().await.get_current_validator().cloned();
                        if let Some(validator_id) = current_validator {
                            // TODO: Implement block creation with proper state management
                            println!("Producing block with {} transactions", transactions.len());
                            
                            // Broadcast the block
                            let block = Block {
                                header: BlockHeader {
                                    number: 0, // TODO: Get from blockchain state
                                    parent_hash: "".to_string(), // TODO: Get from last block
                                    state_root: "".to_string(), // TODO: Calculate from state
                                    transactions_root: "".to_string(),
                                    events_root: "".to_string(),
                                    timestamp: std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .unwrap()
                                        .as_secs(),
                                    validator: validator_id,
                                    signature: "".to_string(),
                                },
                                transactions,
                                events: Vec::new(),
                            };
                            
                            // Broadcast block
                            if let Err(e) = network.write().await.broadcast_message(NetworkMessage::Block(block)).await {
                                eprintln!("Failed to broadcast block: {}", e);
                            }
                        }
                    }
                }
                
                // Wait before next check
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
        });
        
        Ok(())
    }
    
    /// Start message processing
    async fn start_message_processing(&self) -> Result<()> {
        let network = Arc::clone(&self.network);
        
        tokio::spawn(async move {
            if let Err(e) = network.write().await.process_messages().await {
                eprintln!("Error processing messages: {}", e);
            }
        });
        
        Ok(())
    }
    
    /// Submit a transaction to the network
    pub async fn submit_transaction(&self, transaction: Transaction) -> Result<()> {
        // Add to pending transactions
        {
            let mut pending = self.pending_transactions.write().await;
            if pending.len() < self.config.max_pending_transactions {
                pending.push(transaction.clone());
            }
        }
        
        // Broadcast to network
        self.network.write().await.broadcast_message(NetworkMessage::Transaction(transaction)).await?;
        
        Ok(())
    }
    
    /// Deploy a contract to the network
    pub async fn deploy_contract(
        &self,
        address: &str,
        wasm_code: Vec<u8>,
        language: String,
    ) -> Result<String> {
        // Deploy to local blockchain
        let contract_id = {
            let mut core = self.core.write().await;
            core.deploy_contract(address, wasm_code.clone())?
        };
        
        // Create deployment transaction
        let transaction = Transaction {
            id: uuid::Uuid::new_v4().to_string(),
            from: self.config.node_id.clone(),
            to: address.to_string(),
            data: TransactionData::DeployContract {
                code: wasm_code,
                language,
            },
            signature: "".to_string(), // TODO: Sign transaction
            nonce: 0, // TODO: Get from account
            gas_limit: 1_000_000,
            gas_price: 1,
        };
        
        // Submit to network
        self.submit_transaction(transaction).await?;
        
        Ok(contract_id)
    }
    
    /// Call a contract function
    pub async fn call_contract(
        &self,
        contract_id: &str,
        function: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        // Call on local blockchain
        let result = {
            let mut core = self.core.write().await;
            core.call_contract(contract_id, function, args.clone())?
        };
        
        // Create call transaction
        let transaction = Transaction {
            id: uuid::Uuid::new_v4().to_string(),
            from: self.config.node_id.clone(),
            to: contract_id.to_string(),
            data: TransactionData::CallContract {
                contract_id: contract_id.to_string(),
                function: function.to_string(),
                args,
            },
            signature: "".to_string(), // TODO: Sign transaction
            nonce: 0, // TODO: Get from account
            gas_limit: 1_000_000,
            gas_price: 1,
        };
        
        // Submit to network
        self.submit_transaction(transaction).await?;
        
        Ok(result)
    }
    
    /// Get network statistics
    pub async fn get_network_stats(&self) -> NetworkStats {
        self.network.read().await.get_stats()
    }
    
    /// Get consensus statistics
    pub async fn get_consensus_stats(&self) -> crate::consensus::ConsensusStats {
        self.consensus.read().await.get_stats()
    }
    
    /// Get block history
    pub async fn get_blocks(&self) -> Vec<Block> {
        self.blocks.read().await.clone()
    }
    
    /// Get pending transactions
    pub async fn get_pending_transactions(&self) -> Vec<Transaction> {
        self.pending_transactions.read().await.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_networked_blockchain_creation() {
        let config = NodeConfig {
            node_id: "test_node".to_string(),
            is_validator: false,
            block_time: 10,
            max_pending_transactions: 1000,
            listen_address: "/ip4/127.0.0.1/tcp/0".to_string(),
            bootstrap_peers: vec![],
        };
        
        let blockchain = NetworkedBlockchain::new(config).await;
        assert!(blockchain.is_ok());
    }
}