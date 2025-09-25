//! Contrakt Stress Testing CLI
//! 
//! Command-line interface for running stress tests

use anyhow::Result;
use clap::{Parser, Subcommand};
use contrakt_stress_testing::{StressTestRunner, StressTestConfig};

#[derive(Parser)]
#[command(name = "contrakt-stress-test")]
#[command(about = "Contrakt Stress Testing CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run stress test
    Run {
        /// Target TPS
        #[arg(short, long, default_value = "1000")]
        target_tps: u64,
        /// Duration in seconds
        #[arg(short, long, default_value = "60")]
        duration: u64,
        /// Concurrent users
        #[arg(short, long, default_value = "100")]
        concurrent_users: u32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match &cli.command {
        Some(Commands::Run { target_tps, duration, concurrent_users }) => {
            run_stress_test(*target_tps, *duration, *concurrent_users).await?;
        }
        None => {
            println!("No command provided. Use `contrakt-stress-test --help` for usage.");
        }
    }
    
    Ok(())
}

async fn run_stress_test(target_tps: u64, duration: u64, concurrent_users: u32) -> Result<()> {
    let config = StressTestConfig {
        target_tps,
        duration_seconds: duration,
        concurrent_users,
        transaction_types: vec!["transfer".to_string(), "deploy".to_string()],
        network_nodes: 5,
    };
    
    let runner = StressTestRunner::new(config);
    println!("Starting stress test:");
    println!("  Target TPS: {}", target_tps);
    println!("  Duration: {} seconds", duration);
    println!("  Concurrent users: {}", concurrent_users);
    
    let results = runner.run().await?;
    
    println!("Stress test completed!");
    println!("  Total transactions: {}", results.total_transactions);
    println!("  Successful transactions: {}", results.successful_transactions);
    println!("  Average TPS: {:.2}", results.average_tps);
    println!("  Peak TPS: {:.2}", results.peak_tps);
    println!("  Average latency: {:.2} ms", results.average_latency_ms);
    
    Ok(())
}
