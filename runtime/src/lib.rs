//! Contrakt Runtime - WASM VM and Blockchain Core
//! 
//! This module provides the core runtime for executing smart contracts
//! in a deterministic, sandboxed environment.

pub mod vm;
pub mod blockchain;
pub mod state;
pub mod gas;
pub mod syscalls;

pub use vm::WasmVM;
pub use blockchain::Blockchain;
pub use state::{Account, State, Storage};
pub use gas::GasMeter;
