//! Contrakt SDK - Advanced smart contract development kit

pub mod storage;
pub mod events;
pub mod crypto;
pub mod cross_contract;

// Re-export commonly used types
pub use storage::{Storage, MapStorage, ListStorage, StructStorage};
pub use crypto::{Crypto, Signature, KeyPair, Address, CryptoUtils};
pub use cross_contract::{CrossContract, ContractRegistry, Contract, ContractCall, CallType, CallResult, ContractInterface, ContractFactory};
pub use events::EventLogger;
