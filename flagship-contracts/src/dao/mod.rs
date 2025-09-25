//! Contrakt DAO Contract
//! 
//! A decentralized autonomous organization implementation with voting,
//! governance, and treasury management capabilities.

use contrakt_sdk::*;
use serde::{Deserialize, Serialize};

/// DAO proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub proposer: String,
    pub proposal_type: ProposalType,
    pub start_time: u64,
    pub end_time: u64,
    pub status: ProposalStatus,
    pub votes_for: u64,
    pub votes_against: u64,
    pub abstain_votes: u64,
    pub execution_data: Option<Vec<u8>>,
}

/// Types of proposals
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProposalType {
    /// Change DAO parameters
    ParameterChange,
    /// Execute a function call
    FunctionCall,
    /// Add/remove member
    MembershipChange,
    /// Treasury operation
    TreasuryOperation,
    /// Emergency action
    Emergency,
}

/// Proposal status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProposalStatus {
    Pending,
    Active,
    Passed,
    Failed,
    Executed,
    Cancelled,
}

/// DAO member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Member {
    pub address: String,
    pub voting_power: u64,
    pub joined_at: u64,
    pub is_active: bool,
    pub reputation: u64,
}

/// Vote record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vote {
    pub voter: String,
    pub proposal_id: u64,
    pub vote_type: VoteType,
    pub voting_power: u64,
    pub timestamp: u64,
}

/// Vote types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VoteType {
    For,
    Against,
    Abstain,
}

/// DAO treasury
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Treasury {
    pub total_funds: u64,
    pub token_address: String,
    pub approved_spenders: Vec<String>,
}

/// Contrakt DAO Contract
pub struct ContraktDAO {
    name: String,
    description: String,
    members: MapStorage<String, Member>,
    proposals: MapStorage<u64, Proposal>,
    votes: MapStorage<String, Vote>,
    treasury: Treasury,
    governance_params: GovernanceParams,
    next_proposal_id: u64,
}

/// Governance parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceParams {
    pub voting_period: u64,
    pub execution_delay: u64,
    pub quorum_threshold: u64,
    pub approval_threshold: u64,
    pub min_proposal_deposit: u64,
    pub max_proposal_deposit: u64,
}

impl ContraktDAO {
    /// Create a new DAO
    pub fn new(
        name: String,
        description: String,
        founder: String,
        token_address: String,
    ) -> Self {
        let governance_params = GovernanceParams {
            voting_period: 7 * 24 * 60 * 60, // 7 days
            execution_delay: 24 * 60 * 60,    // 1 day
            quorum_threshold: 1000,          // 1000 tokens
            approval_threshold: 50,          // 50%
            min_proposal_deposit: 100,       // 100 tokens
            max_proposal_deposit: 10000,     // 10000 tokens
        };

        let mut dao = Self {
            name: name.clone(),
            description: description.clone(),
            members: MapStorage::new("members"),
            proposals: MapStorage::new("proposals"),
            votes: MapStorage::new("votes"),
            treasury: Treasury {
                total_funds: 0,
                token_address,
                approved_spenders: Vec::new(),
            },
            governance_params,
            next_proposal_id: 1,
        };

        // Add founder as first member
        dao.add_member(founder.clone(), 1000, 1000);

        // Save DAO state
        Storage::set_typed("dao_name", &name);
        Storage::set_typed("dao_description", &description);
        Storage::set_typed("governance_params", &dao.governance_params);

        dao
    }

    /// Add a new member to the DAO
    pub fn add_member(&mut self, address: String, voting_power: u64, reputation: u64) {
        let member = Member {
            address: address.clone(),
            voting_power,
            joined_at: chrono::Utc::now().timestamp() as u64,
            is_active: true,
            reputation,
        };

        self.members.set_typed(&address, &member);

        // Emit member added event
        EventLogger::log("MemberAdded", &serde_json::json!({
            "address": address,
            "voting_power": voting_power,
            "reputation": reputation
        }));
    }

    /// Remove a member from the DAO
    pub fn remove_member(&mut self, address: &str) -> Result<bool, String> {
        if let Some(mut member) = self.members.get_typed::<Member>(address) {
            member.is_active = false;
            self.members.set_typed(address, &member);

            // Emit member removed event
            EventLogger::log("MemberRemoved", &serde_json::json!({
                "address": address
            }));

            Ok(true)
        } else {
            Err("Member not found".to_string())
        }
    }

    /// Create a new proposal
    pub fn create_proposal(
        &mut self,
        title: String,
        description: String,
        proposal_type: ProposalType,
        execution_data: Option<Vec<u8>>,
    ) -> Result<u64, String> {
        let proposer = "msg.sender"; // In a real implementation, this would be the caller's address
        
        // Check if proposer is a member
        if !self.is_member(proposer) {
            return Err("Only members can create proposals".to_string());
        }

        // Check minimum deposit requirement
        let _deposit = self.governance_params.min_proposal_deposit;
        // In a real implementation, this would check the caller's token balance

        let proposal = Proposal {
            id: self.next_proposal_id,
            title: title.clone(),
            description: description.clone(),
            proposer: proposer.to_string(),
            proposal_type,
            start_time: chrono::Utc::now().timestamp() as u64,
            end_time: chrono::Utc::now().timestamp() as u64 + self.governance_params.voting_period,
            status: ProposalStatus::Active,
            votes_for: 0,
            votes_against: 0,
            abstain_votes: 0,
            execution_data,
        };

        self.proposals.set_typed(&self.next_proposal_id.to_string(), &proposal);
        let proposal_id = self.next_proposal_id;
        self.next_proposal_id += 1;

        // Emit proposal created event
        EventLogger::log("ProposalCreated", &serde_json::json!({
            "proposal_id": proposal_id,
            "title": title,
            "proposer": proposer,
            "end_time": proposal.end_time
        }));

        Ok(proposal_id)
    }

    /// Vote on a proposal
    pub fn vote(&mut self, proposal_id: u64, vote_type: VoteType) -> Result<bool, String> {
        let voter = "msg.sender"; // In a real implementation, this would be the caller's address
        
        // Check if voter is a member
        if !self.is_member(voter) {
            return Err("Only members can vote".to_string());
        }

        // Get proposal
        let mut proposal = self.proposals.get_typed::<Proposal>(&proposal_id.to_string())
            .ok_or("Proposal not found")?;

        // Check if proposal is still active
        if !matches!(proposal.status, ProposalStatus::Active) {
            return Err("Proposal is not active".to_string());
        }

        // Check if voting period has ended
        if chrono::Utc::now().timestamp() as u64 > proposal.end_time {
            return Err("Voting period has ended".to_string());
        }

        // Check if voter has already voted
        let vote_key = format!("{}:{}", voter, proposal_id);
        if self.votes.contains(&vote_key) {
            return Err("Already voted on this proposal".to_string());
        }

        // Get voter's voting power
        let member = self.members.get_typed::<Member>(voter)
            .ok_or("Member not found")?;
        let voting_power = member.voting_power;

        // Create vote record
        let vote = Vote {
            voter: voter.to_string(),
            proposal_id,
            vote_type: vote_type.clone(),
            voting_power,
            timestamp: chrono::Utc::now().timestamp() as u64,
        };

        self.votes.set_typed(&vote_key, &vote);

        // Update proposal vote counts
        match vote_type {
            VoteType::For => proposal.votes_for += voting_power,
            VoteType::Against => proposal.votes_against += voting_power,
            VoteType::Abstain => proposal.abstain_votes += voting_power,
        }

        self.proposals.set_typed(&proposal_id.to_string(), &proposal);

        // Emit vote event
        EventLogger::log("VoteCast", &serde_json::json!({
            "proposal_id": proposal_id,
            "voter": voter,
            "vote_type": format!("{:?}", vote_type),
            "voting_power": voting_power
        }));

        Ok(true)
    }

    /// Execute a proposal
    pub fn execute_proposal(&mut self, proposal_id: u64) -> Result<bool, String> {
        let executor = "msg.sender"; // In a real implementation, this would be the caller's address
        
        // Get proposal
        let mut proposal = self.proposals.get_typed::<Proposal>(&proposal_id.to_string())
            .ok_or("Proposal not found")?;

        // Check if proposal has passed
        if !matches!(proposal.status, ProposalStatus::Passed) {
            return Err("Proposal has not passed".to_string());
        }

        // Check execution delay
        let execution_time = proposal.end_time + self.governance_params.execution_delay;
        if (chrono::Utc::now().timestamp() as u64) < execution_time {
            return Err("Execution delay not met".to_string());
        }

        // Execute the proposal based on type
        match proposal.proposal_type {
            ProposalType::ParameterChange => {
                self.execute_parameter_change(&proposal)?;
            }
            ProposalType::FunctionCall => {
                self.execute_function_call(&proposal)?;
            }
            ProposalType::MembershipChange => {
                self.execute_membership_change(&proposal)?;
            }
            ProposalType::TreasuryOperation => {
                self.execute_treasury_operation(&proposal)?;
            }
            ProposalType::Emergency => {
                self.execute_emergency_action(&proposal)?;
            }
        }

        // Update proposal status
        proposal.status = ProposalStatus::Executed;
        self.proposals.set_typed(&proposal_id.to_string(), &proposal);

        // Emit proposal executed event
        EventLogger::log("ProposalExecuted", &serde_json::json!({
            "proposal_id": proposal_id,
            "executor": executor
        }));

        Ok(true)
    }

    /// Check if proposal has passed
    pub fn check_proposal_status(&mut self, proposal_id: u64) -> Result<ProposalStatus, String> {
        let mut proposal = self.proposals.get_typed::<Proposal>(&proposal_id.to_string())
            .ok_or("Proposal not found")?;

        // Check if voting period has ended
        if chrono::Utc::now().timestamp() as u64 > proposal.end_time {
            let total_votes = proposal.votes_for + proposal.votes_against + proposal.abstain_votes;
            
            if total_votes >= self.governance_params.quorum_threshold {
                let approval_percentage = (proposal.votes_for * 100) / total_votes;
                
                if approval_percentage >= self.governance_params.approval_threshold {
                    proposal.status = ProposalStatus::Passed;
                } else {
                    proposal.status = ProposalStatus::Failed;
                }
            } else {
                proposal.status = ProposalStatus::Failed;
            }

            self.proposals.set_typed(&proposal_id.to_string(), &proposal);
        }

        Ok(proposal.status.clone())
    }

    /// Get DAO information
    pub fn get_dao_info(&self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "description": self.description,
            "member_count": self.get_member_count(),
            "active_proposals": self.get_active_proposals_count(),
            "treasury_funds": self.treasury.total_funds
        })
    }

    /// Get member count
    fn get_member_count(&self) -> usize {
        // In a real implementation, this would count active members
        1 // Placeholder
    }

    /// Get active proposals count
    fn get_active_proposals_count(&self) -> usize {
        // In a real implementation, this would count active proposals
        0 // Placeholder
    }

    /// Check if address is a member
    fn is_member(&self, address: &str) -> bool {
        if let Some(member) = self.members.get_typed::<Member>(address) {
            member.is_active
        } else {
            false
        }
    }

    /// Execute parameter change
    fn execute_parameter_change(&mut self, proposal: &Proposal) -> Result<(), String> {
        // In a real implementation, this would update governance parameters
        EventLogger::log("ParameterChangeExecuted", &serde_json::json!({
            "proposal_id": proposal.id
        }));
        Ok(())
    }

    /// Execute function call
    fn execute_function_call(&mut self, proposal: &Proposal) -> Result<(), String> {
        // In a real implementation, this would execute the function call
        EventLogger::log("FunctionCallExecuted", &serde_json::json!({
            "proposal_id": proposal.id
        }));
        Ok(())
    }

    /// Execute membership change
    fn execute_membership_change(&mut self, proposal: &Proposal) -> Result<(), String> {
        // In a real implementation, this would add/remove members
        EventLogger::log("MembershipChangeExecuted", &serde_json::json!({
            "proposal_id": proposal.id
        }));
        Ok(())
    }

    /// Execute treasury operation
    fn execute_treasury_operation(&mut self, proposal: &Proposal) -> Result<(), String> {
        // In a real implementation, this would execute treasury operations
        EventLogger::log("TreasuryOperationExecuted", &serde_json::json!({
            "proposal_id": proposal.id
        }));
        Ok(())
    }

    /// Execute emergency action
    fn execute_emergency_action(&mut self, proposal: &Proposal) -> Result<(), String> {
        // In a real implementation, this would execute emergency actions
        EventLogger::log("EmergencyActionExecuted", &serde_json::json!({
            "proposal_id": proposal.id
        }));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dao_creation() {
        let dao = ContraktDAO::new(
            "Test DAO".to_string(),
            "A test decentralized autonomous organization".to_string(),
            "0xfounder".to_string(),
            "0xtoken".to_string(),
        );

        assert_eq!(dao.name, "Test DAO");
        assert_eq!(dao.description, "A test decentralized autonomous organization");
    }

    #[test]
    fn test_proposal_creation() {
        let mut dao = ContraktDAO::new(
            "Test DAO".to_string(),
            "A test DAO".to_string(),
            "0xfounder".to_string(),
            "0xtoken".to_string(),
        );

        let result = dao.create_proposal(
            "Test Proposal".to_string(),
            "A test proposal".to_string(),
            ProposalType::ParameterChange,
            None,
        );

        // In a real implementation, this would succeed
        assert!(result.is_ok());
    }

    #[test]
    fn test_voting() {
        let mut dao = ContraktDAO::new(
            "Test DAO".to_string(),
            "A test DAO".to_string(),
            "0xfounder".to_string(),
            "0xtoken".to_string(),
        );

        // Create a proposal first
        let proposal_id = dao.create_proposal(
            "Test Proposal".to_string(),
            "A test proposal".to_string(),
            ProposalType::ParameterChange,
            None,
        ).unwrap();

        // Vote on the proposal
        let result = dao.vote(proposal_id, VoteType::For);
        
        // In a real implementation, this would succeed
        assert!(result.is_ok());
    }
}
