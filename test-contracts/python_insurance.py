# Python Insurance Contract - A comprehensive insurance system
# This contract demonstrates:
# - Policy management
# - Risk assessment
# - Claims processing
# - Premium calculations
# - Event emission

import time
import json
from typing import Dict, List, Optional
from enum import Enum

class PolicyStatus(Enum):
    ACTIVE = "active"
    EXPIRED = "expired"
    CANCELLED = "cancelled"
    CLAIMED = "claimed"

class ClaimStatus(Enum):
    PENDING = "pending"
    APPROVED = "approved"
    REJECTED = "rejected"
    PAID = "paid"

class Policy:
    def __init__(self, policy_id: str, policyholder: str, coverage_amount: int, 
                 premium_amount: int, duration_days: int, risk_category: str):
        self.policy_id = policy_id
        self.policyholder = policyholder
        self.coverage_amount = coverage_amount
        self.premium_amount = premium_amount
        self.duration_days = duration_days
        self.risk_category = risk_category
        self.status = PolicyStatus.ACTIVE
        self.created_at = int(time.time())
        self.expires_at = self.created_at + (duration_days * 24 * 3600)
        self.claims_count = 0
        self.total_claims_paid = 0

class Claim:
    def __init__(self, claim_id: str, policy_id: str, claimant: str, 
                 claim_amount: int, description: str, evidence: str):
        self.claim_id = claim_id
        self.policy_id = policy_id
        self.claimant = claimant
        self.claim_amount = claim_amount
        self.description = description
        self.evidence = evidence
        self.status = ClaimStatus.PENDING
        self.created_at = int(time.time())
        self.reviewed_at = None
        self.approved_amount = 0

class RiskProfile:
    def __init__(self, category: str, base_premium_rate: float, 
                 risk_multiplier: float, max_coverage: int):
        self.category = category
        self.base_premium_rate = base_premium_rate
        self.risk_multiplier = risk_multiplier
        self.max_coverage = max_coverage

class InsuranceContract:
    def __init__(self):
        self.owner = ""
        self.policies = {}
        self.claims = {}
        self.risk_profiles = {}
        self.next_policy_id = 1
        self.next_claim_id = 1
        self.total_premiums_collected = 0
        self.total_claims_paid = 0
        self.reserve_fund = 0
        self.min_premium = 100
        self.max_coverage_per_policy = 1000000
        self.claim_processing_fee = 50
        
    def initialize(self, owner: str) -> bool:
        """Initialize the insurance contract"""
        if self.owner != "":
            return False
            
        self.owner = owner
        
        # Initialize risk profiles
        self.risk_profiles = {
            "low": RiskProfile("low", 0.01, 1.0, 500000),
            "medium": RiskProfile("medium", 0.02, 1.5, 1000000),
            "high": RiskProfile("high", 0.05, 2.0, 2000000),
            "extreme": RiskProfile("extreme", 0.10, 3.0, 5000000)
        }
        
        self.emit_event("InsuranceContractInitialized", {
            "owner": owner,
            "min_premium": self.min_premium,
            "max_coverage": self.max_coverage_per_policy
        })
        
        return True
    
    def create_policy(self, policyholder: str, coverage_amount: int, 
                     duration_days: int, risk_category: str) -> Optional[str]:
        """Create a new insurance policy"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if risk_category not in self.risk_profiles:
            return None
            
        risk_profile = self.risk_profiles[risk_category]
        
        if coverage_amount > risk_profile.max_coverage:
            return None
            
        if coverage_amount < self.min_premium:
            return None
            
        # Calculate premium based on risk profile
        premium_amount = int(coverage_amount * risk_profile.base_premium_rate * risk_profile.risk_multiplier)
        
        if premium_amount < self.min_premium:
            premium_amount = self.min_premium
            
        policy_id = f"POL_{self.next_policy_id:06d}"
        self.next_policy_id += 1
        
        policy = Policy(
            policy_id=policy_id,
            policyholder=policyholder,
            coverage_amount=coverage_amount,
            premium_amount=premium_amount,
            duration_days=duration_days,
            risk_category=risk_category
        )
        
        self.policies[policy_id] = policy
        self.total_premiums_collected += premium_amount
        self.reserve_fund += premium_amount
        
        self.emit_event("PolicyCreated", {
            "policy_id": policy_id,
            "policyholder": policyholder,
            "coverage_amount": coverage_amount,
            "premium_amount": premium_amount,
            "duration_days": duration_days,
            "risk_category": risk_category,
            "expires_at": policy.expires_at
        })
        
        return policy_id
    
    def submit_claim(self, policy_id: str, claim_amount: int, 
                    description: str, evidence: str) -> Optional[str]:
        """Submit a claim for a policy"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if policy_id not in self.policies:
            return None
            
        policy = self.policies[policy_id]
        
        if policy.status != PolicyStatus.ACTIVE:
            return None
            
        if int(time.time()) > policy.expires_at:
            policy.status = PolicyStatus.EXPIRED
            return None
            
        if claim_amount > policy.coverage_amount:
            return None
            
        if claim_amount <= 0:
            return None
            
        claim_id = f"CLM_{self.next_claim_id:06d}"
        self.next_claim_id += 1
        
        claim = Claim(
            claim_id=claim_id,
            policy_id=policy_id,
            claimant=caller,
            claim_amount=claim_amount,
            description=description,
            evidence=evidence
        )
        
        self.claims[claim_id] = claim
        policy.claims_count += 1
        
        self.emit_event("ClaimSubmitted", {
            "claim_id": claim_id,
            "policy_id": policy_id,
            "claimant": caller,
            "claim_amount": claim_amount,
            "description": description
        })
        
        return claim_id
    
    def review_claim(self, claim_id: str, approved: bool, approved_amount: int = 0) -> bool:
        """Review and approve/reject a claim"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller != self.owner:
            return False
            
        if claim_id not in self.claims:
            return False
            
        claim = self.claims[claim_id]
        
        if claim.status != ClaimStatus.PENDING:
            return False
            
        if approved:
            if approved_amount <= 0 or approved_amount > claim.claim_amount:
                return False
                
            # Check if we have enough reserve fund
            if approved_amount > self.reserve_fund:
                return False
                
            claim.status = ClaimStatus.APPROVED
            claim.approved_amount = approved_amount
            claim.reviewed_at = int(time.time())
            
            # Update policy and reserve fund
            policy = self.policies[claim.policy_id]
            policy.total_claims_paid += approved_amount
            self.total_claims_paid += approved_amount
            self.reserve_fund -= approved_amount
            
            self.emit_event("ClaimApproved", {
                "claim_id": claim_id,
                "policy_id": claim.policy_id,
                "approved_amount": approved_amount,
                "claimant": claim.claimant
            })
        else:
            claim.status = ClaimStatus.REJECTED
            claim.reviewed_at = int(time.time())
            
            self.emit_event("ClaimRejected", {
                "claim_id": claim_id,
                "policy_id": claim.policy_id,
                "claimant": claim.claimant,
                "reason": "Claim rejected by underwriter"
            })
        
        return True
    
    def pay_claim(self, claim_id: str) -> bool:
        """Pay out an approved claim"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller != self.owner:
            return False
            
        if claim_id not in self.claims:
            return False
            
        claim = self.claims[claim_id]
        
        if claim.status != ClaimStatus.APPROVED:
            return False
            
        claim.status = ClaimStatus.PAID
        
        self.emit_event("ClaimPaid", {
            "claim_id": claim_id,
            "policy_id": claim.policy_id,
            "amount_paid": claim.approved_amount,
            "claimant": claim.claimant
        })
        
        return True
    
    def cancel_policy(self, policy_id: str) -> bool:
        """Cancel a policy"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if policy_id not in self.policies:
            return False
            
        policy = self.policies[policy_id]
        
        if policy.policyholder != caller and caller != self.owner:
            return False
            
        if policy.status != PolicyStatus.ACTIVE:
            return False
            
        policy.status = PolicyStatus.CANCELLED
        
        # Calculate refund (simplified - in reality would be more complex)
        refund_amount = policy.premium_amount // 2  # 50% refund
        self.reserve_fund -= refund_amount
        
        self.emit_event("PolicyCancelled", {
            "policy_id": policy_id,
            "policyholder": policy.policyholder,
            "refund_amount": refund_amount
        })
        
        return True
    
    def get_policy(self, policy_id: str) -> Optional[Policy]:
        """Get policy details"""
        return self.policies.get(policy_id)
    
    def get_claim(self, claim_id: str) -> Optional[Claim]:
        """Get claim details"""
        return self.claims.get(claim_id)
    
    def get_policies_by_holder(self, policyholder: str) -> List[Policy]:
        """Get all policies for a policyholder"""
        return [policy for policy in self.policies.values() 
                if policy.policyholder == policyholder]
    
    def get_claims_by_policy(self, policy_id: str) -> List[Claim]:
        """Get all claims for a policy"""
        return [claim for claim in self.claims.values() 
                if claim.policy_id == policy_id]
    
    def calculate_premium(self, coverage_amount: int, risk_category: str, 
                         duration_days: int) -> int:
        """Calculate premium for given parameters"""
        if risk_category not in self.risk_profiles:
            return 0
            
        risk_profile = self.risk_profiles[risk_category]
        base_premium = int(coverage_amount * risk_profile.base_premium_rate * risk_profile.risk_multiplier)
        
        # Adjust for duration (longer policies get discount)
        if duration_days > 365:
            base_premium = int(base_premium * 0.9)  # 10% discount for annual policies
        elif duration_days > 180:
            base_premium = int(base_premium * 0.95)  # 5% discount for 6+ month policies
            
        return max(base_premium, self.min_premium)
    
    def get_contract_stats(self) -> Dict:
        """Get contract statistics"""
        active_policies = sum(1 for policy in self.policies.values() 
                            if policy.status == PolicyStatus.ACTIVE)
        pending_claims = sum(1 for claim in self.claims.values() 
                          if claim.status == ClaimStatus.PENDING)
        
        return {
            "total_policies": len(self.policies),
            "active_policies": active_policies,
            "total_claims": len(self.claims),
            "pending_claims": pending_claims,
            "total_premiums_collected": self.total_premiums_collected,
            "total_claims_paid": self.total_claims_paid,
            "reserve_fund": self.reserve_fund,
            "owner": self.owner
        }
    
    def set_risk_profile(self, category: str, base_rate: float, 
                       multiplier: float, max_coverage: int) -> bool:
        """Set risk profile (owner only)"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller != self.owner:
            return False
            
        self.risk_profiles[category] = RiskProfile(
            category, base_rate, multiplier, max_coverage
        )
        
        self.emit_event("RiskProfileUpdated", {
            "category": category,
            "base_rate": base_rate,
            "multiplier": multiplier,
            "max_coverage": max_coverage
        })
        
        return True
    
    def emit_event(self, event_type: str, data: Dict):
        """Emit an event"""
        print(f"Event: {event_type} - {json.dumps(data)}")

# Test functions
def test_insurance_creation():
    """Test insurance contract creation"""
    insurance = InsuranceContract()
    success = insurance.initialize("0xowner")
    assert success, "Failed to initialize insurance contract"
    print("Insurance contract created successfully")

def test_policy_creation():
    """Test policy creation"""
    insurance = InsuranceContract()
    insurance.initialize("0xowner")
    
    policy_id = insurance.create_policy("0xholder", 10000, 365, "medium")
    assert policy_id is not None, "Failed to create policy"
    print(f"Policy created with ID: {policy_id}")

def test_claim_submission():
    """Test claim submission"""
    insurance = InsuranceContract()
    insurance.initialize("0xowner")
    insurance.create_policy("0xholder", 10000, 365, "medium")
    
    claim_id = insurance.submit_claim("POL_000001", 5000, "Test claim", "evidence.pdf")
    assert claim_id is not None, "Failed to submit claim"
    print(f"Claim submitted with ID: {claim_id}")

if __name__ == "__main__":
    test_insurance_creation()
    test_policy_creation()
    test_claim_submission()
