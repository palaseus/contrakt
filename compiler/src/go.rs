//! Go compiler adapter using TinyGo

use std::process::Command;
use std::path::Path;
use anyhow::Result;
use crate::adapter::{CompilerAdapter, CompilationResult, CompilationMetadata};

/// Go compiler adapter using TinyGo
pub struct GoCompiler {
    target_dir: String,
}

impl GoCompiler {
    pub fn new() -> Self {
        Self {
            target_dir: "target/go".to_string(),
        }
    }
    
    /// Create a go.mod file for the contract
    fn create_go_mod(&self) -> Result<String> {
        let content = r#"module contract

go 1.21

require (
    github.com/contrakt/sdk v0.1.0
)
"#;
        Ok(content.to_string())
    }
}

impl CompilerAdapter for GoCompiler {
    fn compile(&self, source_path: &str) -> Result<CompilationResult> {
        let start_time = std::time::Instant::now();
        
        // Create target directory
        std::fs::create_dir_all(&self.target_dir)?;
        
        // Create go.mod
        let go_mod_content = self.create_go_mod()?;
        std::fs::write(format!("{}/go.mod", self.target_dir), go_mod_content)?;
        
        // Copy source file
        let source_path = Path::new(source_path);
        let target_path = format!("{}/main.go", self.target_dir);
        std::fs::copy(source_path, &target_path)?;
        
        // Compile to WASM using TinyGo
        let output = Command::new("tinygo")
            .args(&[
                "build",
                "-target", "wasm",
                "-o", &format!("{}/contract.wasm", self.target_dir),
                &target_path,
            ])
            .output()?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!(
                "TinyGo build failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        
        // Read the generated WASM file
        let wasm_path = format!("{}/contract.wasm", self.target_dir);
        let wasm_bytes = std::fs::read(&wasm_path)?;
        
        let compilation_time = start_time.elapsed().as_millis() as u64;
        let size = wasm_bytes.len();
        
        Ok(CompilationResult {
            wasm_bytes,
            metadata: CompilationMetadata {
                language: "go".to_string(),
                source_file: source_path.to_string_lossy().to_string(),
                functions: self.extract_functions(&target_path)?,
                size,
                compilation_time_ms: compilation_time,
            },
        })
    }
    
    fn language(&self) -> &str {
        "go"
    }
    
    fn is_valid_source(&self, source_path: &str) -> bool {
        source_path.ends_with(".go")
    }
    
    fn get_dependencies(&self) -> Vec<String> {
        vec![
            "tinygo".to_string(),
            "go".to_string(),
        ]
    }
}

impl GoCompiler {
    /// Extract function names from Go source (simplified)
    fn extract_functions(&self, source_path: &str) -> Result<Vec<String>> {
        let content = std::fs::read_to_string(source_path)?;
        let mut functions = Vec::new();
        
        // Simple extraction of exported functions (capitalized)
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with("func ") && line.chars().nth(5).map_or(false, |c| c.is_uppercase()) {
                if let Some(name) = line.split("func ").nth(1)
                    .and_then(|s| s.split('(').next()) {
                    functions.push(name.trim().to_string());
                }
            }
        }
        
        Ok(functions)
    }
}
