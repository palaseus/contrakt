//! Network message types for peer-to-peer communication

use serde::{Deserialize, Serialize};
use contrakt_runtime::state::Event;

/// Network message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkMessage {
    /// Transaction broadcast
    Transaction(Transaction),
    /// Block broadcast
    Block(Block),
    /// Request for missing blocks
    BlockRequest(BlockRequest),
    /// Response to block request
    BlockResponse(BlockResponse),
    /// Peer discovery
    PeerDiscovery(PeerInfo),
    /// Consensus message
    Consensus(ConsensusMessage),
}

/// Transaction in the network
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub from: String,
    pub to: String,
    pub data: TransactionData,
    pub signature: String,
    pub nonce: u64,
    pub gas_limit: u64,
    pub gas_price: u64,
}

/// Transaction data types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionData {
    /// Deploy a contract
    DeployContract {
        code: Vec<u8>,
        language: String,
    },
    /// Call a contract function
    CallContract {
        contract_id: String,
        function: String,
        args: serde_json::Value,
    },
    /// Transfer tokens
    Transfer {
        amount: u64,
    },
}

/// Block in the blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
    pub events: Vec<Event>,
}

/// Block header
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub number: u64,
    pub parent_hash: String,
    pub state_root: String,
    pub transactions_root: String,
    pub events_root: String,
    pub timestamp: u64,
    pub validator: String,
    pub signature: String,
}

/// Block request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockRequest {
    pub from_block: u64,
    pub to_block: u64,
    pub requester: String,
}

/// Block response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockResponse {
    pub blocks: Vec<Block>,
    pub requester: String,
}

/// Peer information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub id: String,
    pub address: String,
    pub port: u16,
    pub public_key: String,
    pub is_validator: bool,
}

/// Consensus message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusMessage {
    /// Propose a new block
    ProposeBlock {
        block: Block,
        proposer: String,
    },
    /// Vote on a proposed block
    Vote {
        block_hash: String,
        voter: String,
        signature: String,
    },
    /// Commit to a block
    Commit {
        block_hash: String,
        committer: String,
        signature: String,
    },
}

/// Network statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStats {
    pub connected_peers: usize,
    pub total_blocks: u64,
    pub pending_transactions: usize,
    pub consensus_participants: usize,
    pub network_id: String,
}

impl NetworkMessage {
    /// Get the message type as a string
    pub fn message_type(&self) -> &'static str {
        match self {
            NetworkMessage::Transaction(_) => "transaction",
            NetworkMessage::Block(_) => "block",
            NetworkMessage::BlockRequest(_) => "block_request",
            NetworkMessage::BlockResponse(_) => "block_response",
            NetworkMessage::PeerDiscovery(_) => "peer_discovery",
            NetworkMessage::Consensus(_) => "consensus",
        }
    }
    
    /// Serialize message to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }
    
    /// Deserialize message from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(data)
    }
}
