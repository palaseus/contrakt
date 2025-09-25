//! Contrakt Test Runner - CLI for running contract tests

use clap::{Parser, Subcommand};
use anyhow::Result;
use contrakt_testing::*;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "contrakt-test")]
#[command(about = "Contrakt Contract Testing Framework")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run tests for a contract
    Test {
        /// Language of the contract (rust, go)
        #[arg(long)]
        lang: String,
        /// Path to the contract source file
        #[arg(name = "FILE")]
        file: String,
        /// Test file path (optional)
        #[arg(long)]
        test_file: Option<String>,
    },
    /// Run all tests in a directory
    TestAll {
        /// Language of the contracts (rust, go)
        #[arg(long)]
        lang: String,
        /// Directory containing contract tests
        #[arg(name = "DIR")]
        dir: String,
    },
    /// Create a test template
    Create {
        /// Language of the contract (rust, go)
        #[arg(long)]
        lang: String,
        /// Name of the test
        #[arg(name = "NAME")]
        name: String,
        /// Output directory
        #[arg(long, default_value = ".")]
        output: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Test { lang, file, test_file } => {
            run_contract_test(&lang, &file, test_file.as_deref()).await
        }
        Commands::TestAll { lang, dir } => {
            run_all_tests(&lang, &dir).await
        }
        Commands::Create { lang, name, output } => {
            create_test_template(&lang, &name, &output).await
        }
    }
}

async fn run_contract_test(lang: &str, file: &str, _test_file: Option<&str>) -> Result<()> {
    println!("Running contract test for {} file: {}", lang, file);
    
    // Read the contract source
    let source = fs::read_to_string(file)?;
    
    // Create test runner
    let mut runner = TestRunner::new(lang)?;
    
    // Deploy the contract
    let contract_id = runner.deploy_contract(&source, "0x123...")?;
    println!("Deployed contract: {}", contract_id);
    
    // Run basic tests
    let mut suite = TestSuite::new("Basic Tests");
    
    // Test 1: Basic function call
    suite.add_test(test_case!("basic_function_call", |runner: &mut TestRunner| {
        let result = runner.call_function("test_contract", "get_value", serde_json::json!({}))?;
        Assertions::assert_eq(result, serde_json::json!(42), "get_value should return 42");
        Ok(())
    }));
    
    // Test 2: Function with arguments
    suite.add_test(test_case!("function_with_args", |runner: &mut TestRunner| {
        let result = runner.call_function("test_contract", "increment", serde_json::json!({"amount": 5}))?;
        Assertions::assert_eq(result, serde_json::json!(47), "increment(5) should return 47");
        Ok(())
    }));
    
    // Test 3: Error handling
    suite.add_test(test_case!("error_handling", |runner: &mut TestRunner| {
        let result = runner.call_function("test_contract", "nonexistent_function", serde_json::json!({}));
        Assertions::assert_err(result, "Calling nonexistent function should fail");
        Ok(())
    }));
    
    // Run the tests
    let results = suite.run(lang);
    results.print_summary();
    
    if !results.all_passed() {
        std::process::exit(1);
    }
    
    Ok(())
}

async fn run_all_tests(lang: &str, dir: &str) -> Result<()> {
    println!("Running all tests in directory: {}", dir);
    
    let path = Path::new(dir);
    if !path.exists() {
        return Err(anyhow::anyhow!("Directory does not exist: {}", dir));
    }
    
    let mut total_passed = 0;
    let mut total_failed = 0;
    
    // Find all contract files
    let entries = fs::read_dir(path)?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            let is_contract = match lang {
                "rust" => extension == "rs",
                "go" => extension == "go",
                _ => false,
            };
            
            if is_contract {
                println!("\nTesting contract: {:?}", path);
                match run_contract_test(lang, &path.to_string_lossy(), None).await {
                    Ok(_) => total_passed += 1,
                    Err(e) => {
                        println!("Test failed: {}", e);
                        total_failed += 1;
                    }
                }
            }
        }
    }
    
    println!("\nTest Summary:");
    println!("  Total contracts tested: {}", total_passed + total_failed);
    println!("  Passed: {}", total_passed);
    println!("  Failed: {}", total_failed);
    
    if total_failed > 0 {
        std::process::exit(1);
    }
    
    Ok(())
}

async fn create_test_template(lang: &str, name: &str, output: &str) -> Result<()> {
    println!("Creating test template for {} contract: {}", lang, name);
    
    let output_path = Path::new(output);
    if !output_path.exists() {
        fs::create_dir_all(output_path)?;
    }
    
    // Create contract file
    let contract_content = match lang {
        "rust" => create_rust_contract_template(name),
        "go" => create_go_contract_template(name),
        _ => return Err(anyhow::anyhow!("Unsupported language: {}", lang)),
    };
    
    let contract_file = output_path.join(format!("{}.{}", name, if lang == "rust" { "rs" } else { "go" }));
    fs::write(&contract_file, contract_content)?;
    println!("Created contract file: {:?}", contract_file);
    
    // Create test file
    let test_content = create_test_file_template(name, lang);
    let test_file = output_path.join(format!("{}_test.json", name));
    fs::write(&test_file, test_content)?;
    println!("Created test file: {:?}", test_file);
    
    // Create README
    let readme_content = create_readme_template(name, lang);
    let readme_file = output_path.join("README.md");
    fs::write(&readme_file, readme_content)?;
    println!("Created README: {:?}", readme_file);
    
    Ok(())
}

fn create_rust_contract_template(name: &str) -> String {
    format!(r#"//! {} Contract

use contrakt_sdk::*;

#[no_mangle]
pub extern "C" fn get_value() -> i32 {{
    42
}}

#[no_mangle]
pub extern "C" fn increment(amount: i32) -> i32 {{
    get_value() + amount
}}

#[no_mangle]
pub extern "C" fn decrement(amount: i32) -> i32 {{
    get_value() - amount
}}

#[no_mangle]
pub extern "C" fn set_value(value: i32) -> i32 {{
    // In a real contract, this would store the value
    value
}}
"#, name)
}

fn create_go_contract_template(name: &str) -> String {
    format!(r#"// {} Contract

package main

import "C"

//export get_value
func get_value() C.int {{
    return 42
}}

//export increment
func increment(amount C.int) C.int {{
    return get_value() + amount
}}

//export decrement
func decrement(amount C.int) C.int {{
    return get_value() - amount
}}

//export set_value
func set_value(value C.int) C.int {{
    // In a real contract, this would store the value
    return value
}}

func main() {{}}
"#, name)
}

fn create_test_file_template(name: &str, lang: &str) -> String {
    format!(r#"{{
  "name": "{}",
  "language": "{}",
  "tests": [
    {{
      "name": "basic_function_call",
      "function": "get_value",
      "args": {{}},
      "expected": 42
    }},
    {{
      "name": "increment_function",
      "function": "increment",
      "args": {{"amount": 5}},
      "expected": 47
    }},
    {{
      "name": "decrement_function",
      "function": "decrement",
      "args": {{"amount": 3}},
      "expected": 39
    }}
  ]
}}
"#, name, lang)
}

fn create_readme_template(name: &str, lang: &str) -> String {
    format!(r#"# {} Contract

A smart contract written in {}.

## Functions

- `get_value()` - Returns the current value (42)
- `increment(amount)` - Adds amount to the current value
- `decrement(amount)` - Subtracts amount from the current value
- `set_value(value)` - Sets a new value

## Testing

Run the tests with:

```bash
contrakt-test test --lang {} --file {}.{}
```

## Development

This contract uses the Contrakt SDK for blockchain functionality.
"#, name, lang, lang, name, if lang == "rust" { "rs" } else { "go" })
}
