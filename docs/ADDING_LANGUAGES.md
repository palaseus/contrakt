# Adding New Language Support

This guide explains how to add support for new programming languages to the Contrakt playground.

## Overview

To add a new language, you need to:

1. Create a compiler adapter that implements the `CompilerAdapter` trait
2. Ensure the language can compile to WASM
3. Add the adapter to the CLI
4. Create example contracts

## Step 1: Implement CompilerAdapter

Create a new file in `/compiler/src/` for your language:

```rust
// compiler/src/python.rs
use crate::adapter::{CompilerAdapter, CompilationResult, CompilationMetadata};
use std::process::Command;
use anyhow::Result;

pub struct PythonCompiler {
    target_dir: String,
}

impl PythonCompiler {
    pub fn new() -> Self {
        Self {
            target_dir: "target/python".to_string(),
        }
    }
}

impl CompilerAdapter for PythonCompiler {
    fn compile(&self, source_path: &str) -> Result<CompilationResult> {
        // Implementation here
        // 1. Set up compilation environment
        // 2. Run language-specific compiler
        // 3. Read generated WASM file
        // 4. Return CompilationResult
    }
    
    fn language(&self) -> &str {
        "python"
    }
    
    fn is_valid_source(&self, source_path: &str) -> bool {
        source_path.ends_with(".py")
    }
    
    fn get_dependencies(&self) -> Vec<String> {
        vec!["python".to_string(), "pyodide".to_string()]
    }
}
```

## Step 2: Add to Compiler Module

Update `/compiler/src/lib.rs`:

```rust
pub mod python;  // Add your new module
pub use python::PythonCompiler;  // Export your compiler
```

## Step 3: Update CLI

Add your language to the CLI in `/cli/src/main.rs`:

```rust
// In the deploy_contract function
let compiler: Box<dyn CompilerAdapter> = match lang {
    "rust" => Box::new(RustCompiler::new()),
    "go" => Box::new(GoCompiler::new()),
    "python" => Box::new(PythonCompiler::new()),  // Add your language
    _ => return Err(anyhow::anyhow!("Unsupported language: {}", lang)),
};
```

## Step 4: Create Example Contracts

Add example contracts in `/examples/<language>/`:

```
examples/
├── rust/
├── go/
└── python/          # Add your language directory
    └── hello_world.py
```

## Language-Specific Considerations

### Python (Pyodide)
- Use Pyodide to compile Python to WASM
- Ensure proper WASM target configuration
- Handle Python-specific dependencies

### C++ (LLVM)
- Use clang with LLVM backend
- Target wasm32-unknown-unknown
- Handle C++ standard library limitations

### JavaScript/TypeScript
- Use AssemblyScript or similar
- Ensure proper type definitions
- Handle JavaScript runtime limitations

## Compilation Requirements

Your compiler adapter must:

1. **Produce valid WASM**: The output must be valid WebAssembly bytecode
2. **Handle dependencies**: Manage language-specific dependencies
3. **Error handling**: Provide clear error messages for compilation failures
4. **Metadata extraction**: Extract function names and other metadata
5. **Performance**: Compilation should be reasonably fast

## Testing Your Adapter

Create tests to verify your adapter:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_compilation() {
        let compiler = PythonCompiler::new();
        let result = compiler.compile("examples/python/hello_world.py");
        assert!(result.is_ok());
    }
}
```

## Common Pitfalls

1. **WASM Target**: Ensure your language compiler supports WASM output
2. **Dependencies**: Handle missing system dependencies gracefully
3. **Error Messages**: Provide helpful error messages for debugging
4. **Performance**: Avoid expensive operations during compilation
5. **Security**: Ensure compiled WASM is safe to execute

## Example: Adding Python Support

Here's a complete example for adding Python support:

```rust
// compiler/src/python.rs
use crate::adapter::{CompilerAdapter, CompilationResult, CompilationMetadata};
use std::process::Command;
use std::path::Path;
use anyhow::Result;

pub struct PythonCompiler {
    target_dir: String,
}

impl PythonCompiler {
    pub fn new() -> Self {
        Self {
            target_dir: "target/python".to_string(),
        }
    }
    
    fn create_requirements(&self) -> Result<String> {
        let content = r#"pyodide==0.24.0
contrakt-sdk==0.1.0
"#;
        Ok(content.to_string())
    }
}

impl CompilerAdapter for PythonCompiler {
    fn compile(&self, source_path: &str) -> Result<CompilationResult> {
        let start_time = std::time::Instant::now();
        
        // Create target directory
        std::fs::create_dir_all(&self.target_dir)?;
        
        // Create requirements.txt
        let requirements_content = self.create_requirements()?;
        std::fs::write(format!("{}/requirements.txt", self.target_dir), requirements_content)?;
        
        // Copy source file
        let source_path = Path::new(source_path);
        let target_path = format!("{}/main.py", self.target_dir);
        std::fs::copy(source_path, &target_path)?;
        
        // Compile using Pyodide
        let output = Command::new("pyodide")
            .args(&[
                "build",
                "--target", "wasm",
                "--output", &format!("{}/contract.wasm", self.target_dir),
                &target_path,
            ])
            .output()?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!(
                "Pyodide build failed: {}",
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
                language: "python".to_string(),
                source_file: source_path.to_string_lossy().to_string(),
                functions: self.extract_functions(&target_path)?,
                size,
                compilation_time_ms: compilation_time,
            },
        })
    }
    
    fn language(&self) -> &str {
        "python"
    }
    
    fn is_valid_source(&self, source_path: &str) -> bool {
        source_path.ends_with(".py")
    }
    
    fn get_dependencies(&self) -> Vec<String> {
        vec![
            "python".to_string(),
            "pyodide".to_string(),
        ]
    }
}

impl PythonCompiler {
    fn extract_functions(&self, source_path: &str) -> Result<Vec<String>> {
        let content = std::fs::read_to_string(source_path)?;
        let mut functions = Vec::new();
        
        // Simple extraction of function definitions
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with("def ") && line.contains("(") {
                if let Some(name) = line.split("def ").nth(1)
                    .and_then(|s| s.split('(').next()) {
                    functions.push(name.trim().to_string());
                }
            }
        }
        
        Ok(functions)
    }
}
```

This approach can be adapted for any language that can compile to WASM.
