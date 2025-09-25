//! Rust compiler adapter

use std::process::Command;
use std::path::Path;
use anyhow::Result;
use crate::adapter::{CompilerAdapter, CompilationResult, CompilationMetadata};

/// Rust compiler adapter using cargo
pub struct RustCompiler {
    target_dir: String,
}

impl RustCompiler {
    pub fn new() -> Self {
        Self {
            target_dir: "target/contrakt".to_string(),
        }
    }
    
    /// Create a Cargo.toml for the contract
    fn create_cargo_toml(&self, _source_path: &str) -> Result<String> {
        let content = format!(
            r#"[package]
name = "contract"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
contrakt-sdk = {{ path = "../../sdk" }}
wasm-bindgen = "0.2"
serde = {{ version = "1.0", features = ["derive"] }}
serde_json = "1.0"

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
"#
        );
        Ok(content)
    }
    
    /// Copy source file to target directory
    fn copy_source(&self, source_path: &str) -> Result<String> {
        let source_path = Path::new(source_path);
        let target_path = format!("{}/src/lib.rs", self.target_dir);
        
        std::fs::create_dir_all(&format!("{}/src", self.target_dir))?;
        std::fs::copy(source_path, &target_path)?;
        
        Ok(target_path)
    }
}

impl CompilerAdapter for RustCompiler {
    fn compile(&self, source_path: &str) -> Result<CompilationResult> {
        let start_time = std::time::Instant::now();
        
        // Create target directory
        std::fs::create_dir_all(&self.target_dir)?;
        
        // Create Cargo.toml
        let cargo_toml_content = self.create_cargo_toml(source_path)?;
        std::fs::write(format!("{}/Cargo.toml", self.target_dir), cargo_toml_content)?;
        
        // Copy source file
        let target_source = self.copy_source(source_path)?;
        
        // Compile to WASM
        let output = Command::new("cargo")
            .args(&[
                "build",
                "--target", "wasm32-unknown-unknown",
                "--release",
                "--manifest-path", &format!("{}/Cargo.toml", self.target_dir),
            ])
            .output()?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!(
                "Cargo build failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        
        // Find the generated WASM file
        let wasm_path = format!("{}/target/wasm32-unknown-unknown/release/contract.wasm", self.target_dir);
        let wasm_bytes = std::fs::read(&wasm_path)?;
        
        let compilation_time = start_time.elapsed().as_millis() as u64;
        
        let size = wasm_bytes.len();
        Ok(CompilationResult {
            wasm_bytes,
            metadata: CompilationMetadata {
                language: "rust".to_string(),
                source_file: source_path.to_string(),
                functions: self.extract_functions(&target_source)?,
                size,
                compilation_time_ms: compilation_time,
            },
        })
    }
    
    fn language(&self) -> &str {
        "rust"
    }
    
    fn is_valid_source(&self, source_path: &str) -> bool {
        source_path.ends_with(".rs")
    }
    
    fn get_dependencies(&self) -> Vec<String> {
        vec![
            "cargo".to_string(),
            "rustc".to_string(),
            "wasm32-unknown-unknown target".to_string(),
        ]
    }
}

impl RustCompiler {
    /// Extract function names from Rust source (simplified)
    fn extract_functions(&self, source_path: &str) -> Result<Vec<String>> {
        let content = std::fs::read_to_string(source_path)?;
        let mut functions = Vec::new();
        
        // Simple regex-like extraction of public functions
        for line in content.lines() {
            if line.trim().starts_with("pub fn ") {
                if let Some(name) = line.split("pub fn ").nth(1)
                    .and_then(|s| s.split('(').next()) {
                    functions.push(name.trim().to_string());
                }
            }
        }
        
        Ok(functions)
    }
}
