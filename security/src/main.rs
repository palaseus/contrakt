//! Contrakt Security CLI
//! 
//! Command-line interface for security analysis and contract verification

use anyhow::Result;
use clap::{Parser, Subcommand};
use contrakt_security::{SecurityAnalyzer, ContractVerification};

#[derive(Parser)]
#[command(name = "contrakt-security")]
#[command(about = "Contrakt Security Analysis CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze contract for vulnerabilities
    Analyze {
        /// Source code file
        #[arg(short, long)]
        file: String,
        /// Language (solidity, rust, go, python, cpp)
        #[arg(short, long, default_value = "solidity")]
        language: String,
    },
    /// Verify contract source code
    Verify {
        /// Contract address
        #[arg(short, long)]
        address: String,
        /// Source code file
        #[arg(short, long)]
        source: String,
        /// Compiler version
        #[arg(short, long)]
        compiler_version: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match &cli.command {
        Some(Commands::Analyze { file, language }) => {
            analyze_contract(file, language).await?;
        }
        Some(Commands::Verify { address, source, compiler_version }) => {
            verify_contract(address, source, compiler_version).await?;
        }
        None => {
            println!("No command provided. Use `contrakt-security --help` for usage.");
        }
    }
    
    Ok(())
}

async fn analyze_contract(file: &str, language: &str) -> Result<()> {
    let source_code = std::fs::read_to_string(file)?;
    let analyzer = SecurityAnalyzer::new();
    let report = analyzer.analyze_contract(&source_code, language)?;
    
    println!("Security Analysis Report:");
    println!("  Contract: {}", file);
    println!("  Language: {}", language);
    println!("  Risk Score: {:.1}/100", report.risk_score);
    println!("  Vulnerabilities: {}", report.vulnerabilities.len());
    
    for vuln in &report.vulnerabilities {
        println!("  - {}: {} ({:?})", 
            vuln.id, 
            vuln.description, 
            vuln.severity
        );
    }
    
    if !report.recommendations.is_empty() {
        println!("  Recommendations:");
        for rec in &report.recommendations {
            println!("    - {}", rec);
        }
    }
    
    Ok(())
}

async fn verify_contract(address: &str, source: &str, compiler_version: &str) -> Result<()> {
    let source_code = std::fs::read_to_string(source)?;
    let verification = ContractVerification {
        contract_address: address.to_string(),
        source_code,
        compiler_version: compiler_version.to_string(),
        optimization: false,
        constructor_args: None,
        verified: false,
        verification_hash: "mock_hash".to_string(),
    };
    
    let analyzer = SecurityAnalyzer::new();
    let is_verified = analyzer.verify_contract(verification)?;
    
    if is_verified {
        println!("Contract verification successful!");
        println!("  Address: {}", address);
        println!("  Source: {}", source);
        println!("  Compiler: {}", compiler_version);
    } else {
        println!("Contract verification failed!");
        println!("  The provided source code does not match the deployed contract.");
    }
    
    Ok(())
}
