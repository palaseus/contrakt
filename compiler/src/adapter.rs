//! Compiler adapter trait for different languages

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Compilation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilationResult {
    pub wasm_bytes: Vec<u8>,
    pub metadata: CompilationMetadata,
}

/// Metadata about the compilation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilationMetadata {
    pub language: String,
    pub source_file: String,
    pub functions: Vec<String>,
    pub size: usize,
    pub compilation_time_ms: u64,
}

/// Trait for language-specific compilers
pub trait CompilerAdapter {
    /// Compile source code to WASM
    fn compile(&self, source_path: &str) -> Result<CompilationResult>;
    
    /// Get the language this adapter supports
    fn language(&self) -> &str;
    
    /// Check if the source file is valid for this compiler
    fn is_valid_source(&self, source_path: &str) -> bool;
    
    /// Get required dependencies for this language
    fn get_dependencies(&self) -> Vec<String>;
}
