// Go Voting Contract - A sophisticated voting system
// This contract demonstrates:
// - Complex state management
// - Voting logic
// - Proposal management
// - Access control
// - Event emission

package main

import (
	"fmt"
	"time"
)

type Proposal struct {
	ID           uint64 `json:"id"`
	Title        string `json:"title"`
	Description  string `json:"description"`
	Proposer     string `json:"proposer"`
	StartTime    int64  `json:"start_time"`
	EndTime      int64  `json:"end_time"`
	VotesFor     uint64 `json:"votes_for"`
	VotesAgainst uint64 `json:"votes_against"`
	Executed     bool   `json:"executed"`
}

type Voter struct {
	Address     string `json:"address"`
	VotingPower uint64 `json:"voting_power"`
	HasVoted    bool   `json:"has_voted"`
}

type VotingContract struct {
	Owner          string              `json:"owner"`
	Proposals      map[uint64]Proposal `json:"proposals"`
	Voters         map[string]Voter    `json:"voters"`
	NextProposalID uint64              `json:"next_proposal_id"`
	VotingPeriod   int64               `json:"voting_period"`
	MinVotingPower uint64              `json:"min_voting_power"`
}

func NewVotingContract() *VotingContract {
	return &VotingContract{
		Owner:          "",
		Proposals:      make(map[uint64]Proposal),
		Voters:         make(map[string]Voter),
		NextProposalID: 1,
		VotingPeriod:   7 * 24 * 3600, // 7 days in seconds
		MinVotingPower: 100,
	}
}

func (vc *VotingContract) Init(owner string, votingPeriod int64, minVotingPower uint64) error {
	if vc.Owner != "" {
		return fmt.Errorf("contract already initialized")
	}

	vc.Owner = owner
	vc.VotingPeriod = votingPeriod
	vc.MinVotingPower = minVotingPower

	// Add owner as initial voter
	vc.Voters[owner] = Voter{
		Address:     owner,
		VotingPower: 1000,
		HasVoted:    false,
	}

	vc.emitEvent("VotingContractInitialized", map[string]interface{}{
		"owner":            owner,
		"voting_period":    votingPeriod,
		"min_voting_power": minVotingPower,
	})

	return nil
}

func (vc *VotingContract) AddVoter(address string, votingPower uint64) error {
	caller := "msg.sender" // In real implementation, this would be the caller's address
	if caller != vc.Owner {
		return fmt.Errorf("only owner can add voters")
	}

	vc.Voters[address] = Voter{
		Address:     address,
		VotingPower: votingPower,
		HasVoted:    false,
	}

	vc.emitEvent("VoterAdded", map[string]interface{}{
		"address":      address,
		"voting_power": votingPower,
	})

	return nil
}

func (vc *VotingContract) CreateProposal(title, description string) (uint64, error) {
	caller := "msg.sender" // In real implementation, this would be the caller's address
	voter, exists := vc.Voters[caller]
	if !exists {
		return 0, fmt.Errorf("only registered voters can create proposals")
	}

	if voter.VotingPower < vc.MinVotingPower {
		return 0, fmt.Errorf("insufficient voting power to create proposal")
	}

	proposal := Proposal{
		ID:           vc.NextProposalID,
		Title:        title,
		Description:  description,
		Proposer:     caller,
		StartTime:    time.Now().Unix(),
		EndTime:      time.Now().Unix() + vc.VotingPeriod,
		VotesFor:     0,
		VotesAgainst: 0,
		Executed:     false,
	}

	vc.Proposals[vc.NextProposalID] = proposal
	proposalID := vc.NextProposalID
	vc.NextProposalID++

	vc.emitEvent("ProposalCreated", map[string]interface{}{
		"proposal_id": proposalID,
		"title":       title,
		"proposer":    caller,
		"end_time":    proposal.EndTime,
	})

	return proposalID, nil
}

func (vc *VotingContract) Vote(proposalID uint64, support bool) error {
	caller := "msg.sender" // In real implementation, this would be the caller's address
	voter, exists := vc.Voters[caller]
	if !exists {
		return fmt.Errorf("only registered voters can vote")
	}

	proposal, exists := vc.Proposals[proposalID]
	if !exists {
		return fmt.Errorf("proposal not found")
	}

	if time.Now().Unix() > proposal.EndTime {
		return fmt.Errorf("voting period has ended")
	}

	if voter.HasVoted {
		return fmt.Errorf("voter has already voted on this proposal")
	}

	if support {
		proposal.VotesFor += voter.VotingPower
	} else {
		proposal.VotesAgainst += voter.VotingPower
	}

	proposal.Executed = false
	vc.Proposals[proposalID] = proposal

	// Mark voter as having voted
	voter.HasVoted = true
	vc.Voters[caller] = voter

	vc.emitEvent("VoteCast", map[string]interface{}{
		"proposal_id":  proposalID,
		"voter":        caller,
		"support":      support,
		"voting_power": voter.VotingPower,
	})

	return nil
}

func (vc *VotingContract) ExecuteProposal(proposalID uint64) error {
	caller := "msg.sender" // In real implementation, this would be the caller's address
	if caller != vc.Owner {
		return fmt.Errorf("only owner can execute proposals")
	}

	proposal, exists := vc.Proposals[proposalID]
	if !exists {
		return fmt.Errorf("proposal not found")
	}

	if time.Now().Unix() <= proposal.EndTime {
		return fmt.Errorf("voting period has not ended")
	}

	if proposal.Executed {
		return fmt.Errorf("proposal already executed")
	}

	if proposal.VotesFor <= proposal.VotesAgainst {
		return fmt.Errorf("proposal did not pass")
	}

	proposal.Executed = true
	vc.Proposals[proposalID] = proposal

	vc.emitEvent("ProposalExecuted", map[string]interface{}{
		"proposal_id": proposalID,
		"title":       proposal.Title,
	})

	return nil
}

func (vc *VotingContract) GetProposal(proposalID uint64) (Proposal, error) {
	proposal, exists := vc.Proposals[proposalID]
	if !exists {
		return Proposal{}, fmt.Errorf("proposal not found")
	}
	return proposal, nil
}

func (vc *VotingContract) GetVoter(address string) (Voter, error) {
	voter, exists := vc.Voters[address]
	if !exists {
		return Voter{}, fmt.Errorf("voter not found")
	}
	return voter, nil
}

func (vc *VotingContract) emitEvent(eventType string, data map[string]interface{}) {
	// In a real implementation, this would emit events to the blockchain
	fmt.Printf("Event: %s - %+v\n", eventType, data)
}
