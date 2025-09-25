use anyhow::Result;
use clap::{Parser, Subcommand};
use contrakt_flagship_contracts::dao::{ContraktDAO, ProposalType, VoteType};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    #[clap(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize the DAO contract
    Init {
        #[clap(long)]
        owner_address: String,
        #[clap(long)]
        min_deposit: u64,
        #[clap(long)]
        voting_period_days: u64,
        #[clap(long)]
        execution_delay_hours: u64,
    },
    /// Add a member to the DAO
    AddMember {
        #[clap(long)]
        address: String,
    },
    /// Create a proposal
    CreateProposal {
        #[clap(long)]
        title: String,
        #[clap(long)]
        description: String,
        #[clap(long)]
        proposal_type: String,
        #[clap(long)]
        execution_data: String,
    },
    /// Vote on a proposal
    Vote {
        #[clap(long)]
        proposal_id: u64,
        #[clap(long)]
        vote_type: String,
    },
    /// Execute a proposal
    ExecuteProposal {
        #[clap(long)]
        proposal_id: u64,
    },
    /// Get proposal details
    GetProposal {
        #[clap(long)]
        proposal_id: u64,
    },
    /// Get member details
    GetMember {
        #[clap(long)]
        address: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Init { owner_address, min_deposit: _, voting_period_days: _, execution_delay_hours: _ }) => {
            println!("Initializing DAO contract for owner {}", owner_address);
            let _dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), owner_address.clone(), "0xTokenAddress".to_string());
            println!("DAO contract initialized successfully.");
        }
        Some(Commands::AddMember { address }) => {
            println!("Adding member: {}", address);
            let mut dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), "0xFounder".to_string(), "0xTokenAddress".to_string());
            dao_contract.add_member(address.clone(), 100, 100);
            println!("Member added successfully.");
        }
        Some(Commands::CreateProposal { title, description, proposal_type, execution_data }) => {
            println!("Creating proposal: {}", title);
            let mut dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), "0xFounder".to_string(), "0xTokenAddress".to_string());
            let proposal_type_enum = match proposal_type.as_str() {
                "parameter_change" => ProposalType::ParameterChange,
                "function_call" => ProposalType::FunctionCall,
                "membership_change" => ProposalType::MembershipChange,
                "treasury_operation" => ProposalType::TreasuryOperation,
                "emergency" => ProposalType::Emergency,
                _ => ProposalType::ParameterChange,
            };
            let proposal_id = dao_contract.create_proposal(title.clone(), description.clone(), proposal_type_enum, Some(execution_data.as_bytes().to_vec())).map_err(|e| anyhow::anyhow!(e))?;
            println!("Proposal created with ID: {}", proposal_id);
        }
        Some(Commands::Vote { proposal_id, vote_type }) => {
            println!("Voting on proposal {} with vote type {}", proposal_id, vote_type);
            let mut dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), "0xFounder".to_string(), "0xTokenAddress".to_string());
            let vote_type_enum = match vote_type.as_str() {
                "for" => VoteType::For,
                "against" => VoteType::Against,
                "abstain" => VoteType::Abstain,
                _ => VoteType::Abstain,
            };
            dao_contract.vote(*proposal_id, vote_type_enum).map_err(|e| anyhow::anyhow!(e))?;
            println!("Vote cast successfully.");
        }
        Some(Commands::ExecuteProposal { proposal_id }) => {
            println!("Executing proposal {}", proposal_id);
            let mut dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), "0xFounder".to_string(), "0xTokenAddress".to_string());
            dao_contract.execute_proposal(*proposal_id).map_err(|e| anyhow::anyhow!(e))?;
            println!("Proposal executed successfully.");
        }
        Some(Commands::GetProposal { proposal_id: _ }) => {
            let dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), "0xFounder".to_string(), "0xTokenAddress".to_string());
            let dao_info = dao_contract.get_dao_info();
            println!("DAO info: {:?}", dao_info);
        }
        Some(Commands::GetMember { address: _ }) => {
            let dao_contract = ContraktDAO::new("TestDAO".to_string(), "A test DAO".to_string(), "0xFounder".to_string(), "0xTokenAddress".to_string());
            let dao_info = dao_contract.get_dao_info();
            println!("DAO info: {:?}", dao_info);
        }
        None => {
            println!("No command provided. Use `contrakt-dao --help` for usage.");
        }
    }
    Ok(())
}
