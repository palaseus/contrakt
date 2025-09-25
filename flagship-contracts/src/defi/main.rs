use anyhow::Result;
use clap::{Parser, Subcommand};
use contrakt_flagship_contracts::defi::{ContraktAMM};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    #[clap(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize the AMM contract
    Init {
        #[clap(long)]
        owner_address: String,
    },
    /// Create a new pool
    CreatePool {
        #[clap(long)]
        token_a: String,
        #[clap(long)]
        token_b: String,
    },
    /// Add liquidity to a pool
    AddLiquidity {
        #[clap(long)]
        pool_id: String,
        #[clap(long)]
        amount_a: u64,
        #[clap(long)]
        amount_b: u64,
    },
    /// Remove liquidity from a pool
    RemoveLiquidity {
        #[clap(long)]
        pool_id: String,
        #[clap(long)]
        liquidity: u64,
    },
    /// Swap tokens in a pool
    Swap {
        #[clap(long)]
        pool_id: String,
        #[clap(long)]
        token_in: String,
        #[clap(long)]
        amount_in: u64,
        #[clap(long)]
        min_amount_out: u64,
    },
    /// Get pool reserves
    GetPoolReserves {
        #[clap(long)]
        pool_id: String,
    },
    /// Get user positions
    GetUserPositions {
        #[clap(long)]
        user: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Init { owner_address }) => {
            println!("Initializing AMM contract for owner {}", owner_address);
            let _amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            println!("AMM contract initialized successfully.");
        }
        Some(Commands::CreatePool { token_a, token_b }) => {
            println!("Creating pool for {} and {}", token_a, token_b);
            let mut amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            let pool_id = amm_contract.create_pool(token_a.clone(), token_b.clone(), 1000, 1000, 1000).map_err(|e| anyhow::anyhow!(e))?;
            println!("Pool created with ID: {}", pool_id);
        }
        Some(Commands::AddLiquidity { pool_id, amount_a, amount_b }) => {
            println!("Adding liquidity to pool {}: {} of token A, {} of token B", pool_id, amount_a, amount_b);
            let mut amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            let liquidity = amm_contract.add_liquidity(pool_id, *amount_a, *amount_b).map_err(|e| anyhow::anyhow!(e))?;
            println!("Liquidity added: {} LP tokens minted", liquidity);
        }
        Some(Commands::RemoveLiquidity { pool_id, liquidity }) => {
            println!("Removing liquidity from pool {}: {} LP tokens", pool_id, liquidity);
            let mut amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            let (amount_a, amount_b) = amm_contract.remove_liquidity(pool_id, *liquidity).map_err(|e| anyhow::anyhow!(e))?;
            println!("Liquidity removed: {} token A, {} token B", amount_a, amount_b);
        }
        Some(Commands::Swap { pool_id, token_in, amount_in, min_amount_out }) => {
            println!("Swapping {} {} for minimum {} in pool {}", amount_in, token_in, min_amount_out, pool_id);
            let mut amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            let amount_out = amm_contract.swap(pool_id, token_in, *amount_in, *min_amount_out).map_err(|e| anyhow::anyhow!(e))?;
            println!("Swap completed: {} tokens out", amount_out);
        }
        Some(Commands::GetPoolReserves { pool_id }) => {
            let amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            let pool_info = amm_contract.get_pool_info(pool_id).map_err(|e| anyhow::anyhow!(e))?;
            println!("Pool {} info: {:?}", pool_id, pool_info);
        }
        Some(Commands::GetUserPositions { user }) => {
            let amm_contract = ContraktAMM::new("0xFeeRecipient".to_string());
            let positions = amm_contract.get_user_positions(user);
            println!("User {} positions: {:?}", user, positions);
        }
        None => {
            println!("No command provided. Use `contrakt-defi --help` for usage.");
        }
    }
    Ok(())
}
