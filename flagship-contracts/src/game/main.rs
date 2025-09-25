use anyhow::Result;
use clap::{Parser, Subcommand};
use contrakt_flagship_contracts::game::{ContraktGame};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    #[clap(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize the game contract
    Init {
        #[clap(long)]
        owner_address: String,
    },
    /// Register a new player
    RegisterPlayer {
        #[clap(long)]
        player_address: String,
        #[clap(long)]
        player_name: String,
    },
    /// Collect a resource
    CollectResource {
        #[clap(long)]
        player_address: String,
        #[clap(long)]
        resource_name: String,
        #[clap(long)]
        amount: u32,
    },
    /// Attack another player
    AttackPlayer {
        #[clap(long)]
        attacker_address: String,
        #[clap(long)]
        target: String,
    },
    /// Equip an item
    EquipItem {
        #[clap(long)]
        player_address: String,
        #[clap(long)]
        item_name: String,
    },
    /// Get player stats
    GetPlayerStats {
        #[clap(long)]
        player_address: String,
    },
    /// Get resource info
    GetResourceInfo {
        #[clap(long)]
        resource_name: String,
    },
    /// Get equipment info
    GetEquipmentInfo {
        #[clap(long)]
        equipment_name: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Init { owner_address }) => {
            println!("Initializing game contract for owner {}", owner_address);
            let _game_contract = ContraktGame::new();
            println!("Game contract initialized successfully.");
        }
        Some(Commands::RegisterPlayer { player_address, player_name }) => {
            println!("Registering player {} with name {}", player_address, player_name);
            let mut game_contract = ContraktGame::new();
            game_contract.register_player(player_name.clone()).map_err(|e| anyhow::anyhow!(e))?;
            println!("Player registered successfully.");
        }
        Some(Commands::CollectResource { player_address, resource_name, amount }) => {
            println!("Player {} collecting {} {} resources", player_address, amount, resource_name);
            let mut game_contract = ContraktGame::new();
            game_contract.collect_resource(resource_name, *amount as u64).map_err(|e| anyhow::anyhow!(e))?;
            println!("Resource collected successfully.");
        }
        Some(Commands::AttackPlayer { attacker_address, target }) => {
            println!("Player {} attacking {}", attacker_address, target);
            let mut game_contract = ContraktGame::new();
            game_contract.attack_player(target).map_err(|e| anyhow::anyhow!(e))?;
            println!("Attack completed.");
        }
        Some(Commands::EquipItem { player_address, item_name }) => {
            println!("Player {} equipping {}", player_address, item_name);
            let mut game_contract = ContraktGame::new();
            game_contract.use_item(item_name).map_err(|e| anyhow::anyhow!(e))?;
            println!("Item equipped successfully.");
        }
        Some(Commands::GetPlayerStats { player_address }) => {
            let game_contract = ContraktGame::new();
            let player = game_contract.get_player_info(player_address).map_err(|e| anyhow::anyhow!(e))?;
            println!("Player stats: {:?}", player);
        }
        Some(Commands::GetResourceInfo { resource_name: _ }) => {
            let game_contract = ContraktGame::new();
            let stats = game_contract.get_game_stats();
            println!("Game stats: {:?}", stats);
        }
        Some(Commands::GetEquipmentInfo { equipment_name: _ }) => {
            let game_contract = ContraktGame::new();
            let stats = game_contract.get_game_stats();
            println!("Game stats: {:?}", stats);
        }
        None => {
            println!("No command provided. Use `contrakt-game --help` for usage.");
        }
    }
    Ok(())
}
