//! Contrakt Network - Peer-to-peer networking and consensus

pub mod p2p;
pub mod consensus;
pub mod blockchain;
pub mod messages;

pub use p2p::NetworkNode;
pub use consensus::PoAConsensus;
pub use blockchain::NetworkedBlockchain;
pub use messages::*;
