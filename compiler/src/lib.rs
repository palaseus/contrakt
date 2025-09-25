//! Contrakt Compiler - Language adapters for WASM compilation

pub mod rust;
pub mod go;
pub mod adapter;

pub use adapter::CompilerAdapter;
pub use rust::RustCompiler;
pub use go::GoCompiler;
