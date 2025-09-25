# Python Auction Contract - A sophisticated auction system
# This contract demonstrates:
# - Complex state management
# - Time-based logic
# - Bid management
# - Event emission
# - Access control

import time
import json
from typing import Dict, List, Optional

class Bid:
    def __init__(self, bidder: str, amount: int, timestamp: int):
        self.bidder = bidder
        self.amount = amount
        self.timestamp = timestamp
    
    def to_dict(self):
        return {
            "bidder": self.bidder,
            "amount": self.amount,
            "timestamp": self.timestamp
        }

class AuctionContract:
    def __init__(self):
        self.owner = ""
        self.item_name = ""
        self.item_description = ""
        self.start_price = 0
        self.reserve_price = 0
        self.start_time = 0
        self.end_time = 0
        self.highest_bid = None
        self.bids = []
        self.bidders = set()
        self.auction_ended = False
        self.winner = ""
        self.final_price = 0
    
    def init(self, owner: str, item_name: str, item_description: str, 
             start_price: int, reserve_price: int, duration_hours: int) -> bool:
        """Initialize the auction contract"""
        if self.owner != "":
            return False
        
        self.owner = owner
        self.item_name = item_name
        self.item_description = item_description
        self.start_price = start_price
        self.reserve_price = reserve_price
        self.start_time = int(time.time())
        self.end_time = self.start_time + (duration_hours * 3600)
        self.auction_ended = False
        
        self.emit_event("AuctionCreated", {
            "owner": owner,
            "item_name": item_name,
            "start_price": start_price,
            "reserve_price": reserve_price,
            "end_time": self.end_time
        })
        
        return True
    
    def place_bid(self, bidder: str, amount: int) -> bool:
        """Place a bid on the auction"""
        if self.auction_ended:
            return False
        
        current_time = int(time.time())
        if current_time < self.start_time:
            return False
        
        if current_time >= self.end_time:
            return False
        
        if amount < self.start_price:
            return False
        
        if self.highest_bid is not None and amount <= self.highest_bid.amount:
            return False
        
        # Create new bid
        new_bid = Bid(bidder, amount, current_time)
        self.bids.append(new_bid)
        self.highest_bid = new_bid
        self.bidders.add(bidder)
        
        self.emit_event("BidPlaced", {
            "bidder": bidder,
            "amount": amount,
            "timestamp": current_time
        })
        
        return True
    
    def end_auction(self) -> bool:
        """End the auction and determine winner"""
        if self.auction_ended:
            return False
        
        current_time = int(time.time())
        if current_time < self.end_time:
            return False
        
        self.auction_ended = True
        
        if self.highest_bid is None:
            self.emit_event("AuctionEnded", {
                "winner": "",
                "final_price": 0,
                "reserve_met": False
            })
            return True
        
        # Check if reserve price was met
        reserve_met = self.highest_bid.amount >= self.reserve_price
        
        if reserve_met:
            self.winner = self.highest_bid.bidder
            self.final_price = self.highest_bid.amount
        else:
            self.winner = ""
            self.final_price = 0
        
        self.emit_event("AuctionEnded", {
            "winner": self.winner,
            "final_price": self.final_price,
            "reserve_met": reserve_met
        })
        
        return True
    
    def get_auction_info(self) -> Dict:
        """Get current auction information"""
        current_time = int(time.time())
        return {
            "owner": self.owner,
            "item_name": self.item_name,
            "item_description": self.item_description,
            "start_price": self.start_price,
            "reserve_price": self.reserve_price,
            "start_time": self.start_time,
            "end_time": self.end_time,
            "current_time": current_time,
            "highest_bid": self.highest_bid.to_dict() if self.highest_bid else None,
            "total_bids": len(self.bids),
            "auction_ended": self.auction_ended,
            "winner": self.winner,
            "final_price": self.final_price
        }
    
    def get_bids(self) -> List[Dict]:
        """Get all bids placed"""
        return [bid.to_dict() for bid in self.bids]
    
    def get_bidders(self) -> List[str]:
        """Get list of all bidders"""
        return list(self.bidders)
    
    def is_auction_active(self) -> bool:
        """Check if auction is currently active"""
        current_time = int(time.time())
        return (not self.auction_ended and 
                current_time >= self.start_time and 
                current_time < self.end_time)
    
    def emit_event(self, event_type: str, data: Dict):
        """Emit an event (in real implementation, this would go to blockchain)"""
        print(f"Event: {event_type} - {json.dumps(data, indent=2)}")
