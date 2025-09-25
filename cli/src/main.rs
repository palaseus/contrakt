//! Contrakt CLI - Command-line interface for the smart contract playground

use clap::{Parser, Subcommand};
use anyhow::Result;
use contrakt_runtime::Blockchain;
use contrakt_compiler::{RustCompiler, GoCompiler, CompilerAdapter};
use contrakt_network::{NetworkedBlockchain, blockchain::NodeConfig};
use serde_json::Value;

#[derive(Parser)]
#[command(name = "playground")]
#[command(about = "Language-Agnostic Smart Contract Playground")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Deploy a smart contract
    Deploy {
        /// Programming language
        #[arg(short, long)]
        lang: String,
        /// Path to source file
        source: String,
        /// Contract address (optional)
        #[arg(short, long)]
        address: Option<String>,
    },
    /// Call a contract function
    Call {
        /// Contract ID
        contract_id: String,
        /// Function name
        function: String,
        /// Function arguments (JSON)
        #[arg(short, long)]
        args: Option<String>,
    },
    /// Get contract storage
    Storage {
        /// Contract ID
        contract_id: String,
        /// Storage key
        key: String,
    },
    /// Set contract storage
    SetStorage {
        /// Contract ID
        contract_id: String,
        /// Storage key
        key: String,
        /// Storage value
        value: String,
    },
    /// List all events
    Events {
        /// Contract ID (optional)
        contract_id: Option<String>,
    },
    /// Get account information
    Account {
        /// Account address
        address: String,
    },
    /// Start the blockchain node
    Node {
        /// Port for JSON-RPC API
        #[arg(short, long, default_value = "8545")]
        port: u16,
    },
    /// Start a networked blockchain node
    Network {
        /// Node ID
        #[arg(short, long)]
        node_id: Option<String>,
        /// Listen address
        #[arg(short, long, default_value = "/ip4/127.0.0.1/tcp/0")]
        listen: String,
        /// Bootstrap peers
        #[arg(short, long)]
        bootstrap: Vec<String>,
        /// Enable validator mode
        #[arg(long)]
        validator: bool,
        /// Block time in seconds
        #[arg(long, default_value = "10")]
        block_time: u64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Deploy { lang, source, address } => {
            deploy_contract(&lang, &source, address.as_deref()).await
        }
        Commands::Call { contract_id, function, args } => {
            call_contract(&contract_id, &function, args.as_deref()).await
        }
        Commands::Storage { contract_id, key } => {
            get_storage(&contract_id, &key).await
        }
        Commands::SetStorage { contract_id, key, value } => {
            set_storage(&contract_id, &key, &value).await
        }
        Commands::Events { contract_id } => {
            list_events(contract_id.as_deref()).await
        }
        Commands::Account { address } => {
            get_account(&address).await
        }
        Commands::Node { port } => {
            start_node(port).await
        }
        Commands::Network { node_id, listen, bootstrap, validator, block_time } => {
            start_network_node(node_id, listen, bootstrap, validator, block_time).await
        }
    }
}

async fn deploy_contract(lang: &str, source: &str, address: Option<&str>) -> Result<()> {
    println!("Deploying {} contract from {}", lang, source);
    
    // Create blockchain instance
    let mut blockchain = Blockchain::new()?;
    
    // Compile the contract
    let compiler: Box<dyn CompilerAdapter> = match lang {
        "rust" => Box::new(RustCompiler::new()),
        "go" => Box::new(GoCompiler::new()),
        _ => return Err(anyhow::anyhow!("Unsupported language: {}", lang)),
    };
    
    if !compiler.is_valid_source(source) {
        return Err(anyhow::anyhow!("Invalid source file for {}: {}", lang, source));
    }
    
    let result = compiler.compile(source)?;
    println!("Compilation successful:");
    println!("  Language: {}", result.metadata.language);
    println!("  Size: {} bytes", result.metadata.size);
    println!("  Functions: {:?}", result.metadata.functions);
    println!("  Compilation time: {}ms", result.metadata.compilation_time_ms);
    
    // Deploy to blockchain
    let contract_address = if let Some(addr) = address {
        addr.to_string()
    } else {
        format!("contract_{}", uuid::Uuid::new_v4())
    };
    let deployed_id = blockchain.deploy_contract(&contract_address, result.wasm_bytes)?;
    
    println!("Contract deployed successfully!");
    println!("  Contract ID: {}", deployed_id);
    
    Ok(())
}

async fn call_contract(contract_id: &str, function: &str, args: Option<&str>) -> Result<()> {
    println!("Calling function '{}' on contract '{}'", function, contract_id);
    
    let mut blockchain = Blockchain::new()?;
    
    // Parse arguments
    let args_value = if let Some(args_str) = args {
        serde_json::from_str(args_str)?
    } else {
        Value::Array(vec![])
    };
    
    // Call the function
    let result = blockchain.call_contract(contract_id, function, args_value)?;
    
    println!("Function call result: {}", serde_json::to_string_pretty(&result)?);
    
    Ok(())
}

async fn get_storage(contract_id: &str, key: &str) -> Result<()> {
    let blockchain = Blockchain::new()?;
    
    if let Some(value) = blockchain.get_storage(contract_id, key) {
        println!("Storage value for key '{}': {}", key, String::from_utf8_lossy(&value));
    } else {
        println!("No value found for key '{}'", key);
    }
    
    Ok(())
}

async fn set_storage(contract_id: &str, key: &str, value: &str) -> Result<()> {
    let mut blockchain = Blockchain::new()?;
    
    blockchain.set_storage(contract_id, key.to_string(), value.as_bytes().to_vec());
    
    println!("Storage set: {} = {}", key, value);
    
    Ok(())
}

async fn list_events(contract_id: Option<&str>) -> Result<()> {
    let blockchain = Blockchain::new()?;
    
    let events = if let Some(contract_id) = contract_id {
        blockchain.get_contract_events(contract_id)
    } else {
        blockchain.get_events().iter().collect()
    };
    
    println!("Events ({} total):", events.len());
    for event in events {
        println!("  {}: {} - {}", 
            event.contract_id, 
            event.event_type, 
            serde_json::to_string(&event.data)?
        );
    }
    
    Ok(())
}

async fn get_account(address: &str) -> Result<()> {
    let blockchain = Blockchain::new()?;
    
    if let Some(account) = blockchain.get_account(address) {
        println!("Account: {}", account.address);
        println!("  Balance: {}", account.balance);
        println!("  Nonce: {}", account.nonce);
        println!("  Is Contract: {}", account.is_contract());
    } else {
        println!("Account not found: {}", address);
    }
    
    Ok(())
}

async fn start_node(port: u16) -> Result<()> {
    println!("Starting blockchain node on port {}", port);
    println!("JSON-RPC API will be available at http://localhost:{}", port);
    println!("Press Ctrl+C to stop");
    
    // In a real implementation, this would start an HTTP server
    // For now, just keep the process running
    tokio::signal::ctrl_c().await?;
    
    println!("Node stopped");
    Ok(())
}

async fn start_network_node(
    node_id: Option<String>,
    listen: String,
    bootstrap: Vec<String>,
    validator: bool,
    block_time: u64,
) -> Result<()> {
    let node_id = node_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    
    println!("Starting networked blockchain node:");
    println!("  Node ID: {}", node_id);
    println!("  Listen address: {}", listen);
    println!("  Bootstrap peers: {:?}", bootstrap);
    println!("  Validator mode: {}", validator);
    println!("  Block time: {}s", block_time);
    
    // Create node configuration
    let config = NodeConfig {
        node_id,
        is_validator: validator,
        block_time,
        max_pending_transactions: 1000,
        listen_address: listen,
        bootstrap_peers: bootstrap,
    };
    
    // Create and start the networked blockchain
    let blockchain = NetworkedBlockchain::new(config).await?;
    blockchain.start().await?;
    
    println!("Networked blockchain node started successfully!");
    println!("Press Ctrl+C to stop");
    
    // Keep the process running
    tokio::signal::ctrl_c().await?;
    
    println!("Network node stopped");
    Ok(())
}
