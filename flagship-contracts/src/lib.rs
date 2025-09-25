//! Contrakt Flagship Contracts
//! 
//! Production-ready smart contracts showcasing Contrakt's capabilities:
//! - Token (ERC20-style fungible tokens)
//! - DAO (Decentralized Autonomous Organization)
//! - DeFi (Automated Market Maker)
//! - Game (PvP resource game)

pub mod token;
pub mod dao;
pub mod defi;
pub mod game;

// Re-export main contract types
pub use token::ContraktToken;
pub use dao::{ContraktDAO, Proposal, ProposalType, ProposalStatus, VoteType};
pub use defi::ContraktAMM;
pub use game::ContraktGame;
