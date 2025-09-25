// Go NFT Marketplace Contract - A comprehensive NFT trading platform
// This contract demonstrates:
// - NFT creation and management
// - Marketplace functionality
// - Auction system
// - Royalty management
// - Event emission

package main

import (
	"fmt"
	"time"
)

type NFT struct {
	TokenID     uint64 `json:"token_id"`
	Owner       string `json:"owner"`
	Creator     string `json:"creator"`
	TokenURI    string `json:"token_uri"`
	Metadata    string `json:"metadata"`
	CreatedAt   int64  `json:"created_at"`
	RoyaltyRate uint64 `json:"royalty_rate"` // in basis points
}

type Listing struct {
	ListingID uint64 `json:"listing_id"`
	TokenID   uint64 `json:"token_id"`
	Seller    string `json:"seller"`
	Price     uint64 `json:"price"`
	StartTime int64  `json:"start_time"`
	EndTime   int64  `json:"end_time"`
	IsActive  bool   `json:"is_active"`
	CreatedAt int64  `json:"created_at"`
}

type Auction struct {
	AuctionID     uint64 `json:"auction_id"`
	TokenID       uint64 `json:"token_id"`
	Seller        string `json:"seller"`
	StartPrice    uint64 `json:"start_price"`
	ReservePrice  uint64 `json:"reserve_price"`
	StartTime     int64  `json:"start_time"`
	EndTime       int64  `json:"end_time"`
	HighestBid    uint64 `json:"highest_bid"`
	HighestBidder string `json:"highest_bidder"`
	IsActive      bool   `json:"is_active"`
	CreatedAt     int64  `json:"created_at"`
}

type Bid struct {
	Bidder    string `json:"bidder"`
	AuctionID uint64 `json:"auction_id"`
	Amount    uint64 `json:"amount"`
	Timestamp int64  `json:"timestamp"`
}

type NFTMarketplace struct {
	Owner          string             `json:"owner"`
	NFTs           map[uint64]NFT     `json:"nfts"`
	Listings       map[uint64]Listing `json:"listings"`
	Auctions       map[uint64]Auction `json:"auctions"`
	Bids           []Bid              `json:"bids"`
	NextTokenID    uint64             `json:"next_token_id"`
	NextListingID  uint64             `json:"next_listing_id"`
	NextAuctionID  uint64             `json:"next_auction_id"`
	PlatformFee    uint64             `json:"platform_fee"` // in basis points
	MinListingTime int64              `json:"min_listing_time"`
	MinAuctionTime int64              `json:"min_auction_time"`
}

func NewNFTMarketplace() *NFTMarketplace {
	return &NFTMarketplace{
		Owner:          "",
		NFTs:           make(map[uint64]NFT),
		Listings:       make(map[uint64]Listing),
		Auctions:       make(map[uint64]Auction),
		Bids:           make([]Bid, 0),
		NextTokenID:    1,
		NextListingID:  1,
		NextAuctionID:  1,
		PlatformFee:    250,   // 2.5%
		MinListingTime: 3600,  // 1 hour
		MinAuctionTime: 86400, // 24 hours
	}
}

func (marketplace *NFTMarketplace) Initialize(owner string) error {
	if marketplace.Owner != "" {
		return fmt.Errorf("marketplace already initialized")
	}

	marketplace.Owner = owner
	marketplace.emitEvent("MarketplaceInitialized", map[string]interface{}{
		"owner":        owner,
		"platform_fee": marketplace.PlatformFee,
	})

	return nil
}

func (marketplace *NFTMarketplace) MintNFT(creator, tokenURI, metadata string, royaltyRate uint64) (uint64, error) {
	caller := "msg.sender" // In real implementation, get from context

	if royaltyRate > 1000 { // Max 10%
		return 0, fmt.Errorf("royalty rate too high")
	}

	tokenID := marketplace.NextTokenID
	nft := NFT{
		TokenID:     tokenID,
		Owner:       caller,
		Creator:     creator,
		TokenURI:    tokenURI,
		Metadata:    metadata,
		CreatedAt:   time.Now().Unix(),
		RoyaltyRate: royaltyRate,
	}

	marketplace.NFTs[tokenID] = nft
	marketplace.NextTokenID++

	marketplace.emitEvent("NFTMinted", map[string]interface{}{
		"token_id":     tokenID,
		"owner":        caller,
		"creator":      creator,
		"token_uri":    tokenURI,
		"royalty_rate": royaltyRate,
	})

	return tokenID, nil
}

func (marketplace *NFTMarketplace) TransferNFT(tokenID uint64, to string) error {
	caller := "msg.sender" // In real implementation, get from context

	nft, exists := marketplace.NFTs[tokenID]
	if !exists {
		return fmt.Errorf("NFT does not exist")
	}

	if nft.Owner != caller {
		return fmt.Errorf("not the owner of this NFT")
	}

	nft.Owner = to
	marketplace.NFTs[tokenID] = nft

	marketplace.emitEvent("NFTTransferred", map[string]interface{}{
		"token_id": tokenID,
		"from":     caller,
		"to":       to,
	})

	return nil
}

func (marketplace *NFTMarketplace) CreateListing(tokenID uint64, price uint64, duration int64) (uint64, error) {
	caller := "msg.sender" // In real implementation, get from context

	nft, exists := marketplace.NFTs[tokenID]
	if !exists {
		return 0, fmt.Errorf("NFT does not exist")
	}

	if nft.Owner != caller {
		return 0, fmt.Errorf("not the owner of this NFT")
	}

	if duration < marketplace.MinListingTime {
		return 0, fmt.Errorf("listing duration too short")
	}

	// Check if NFT is already listed or in auction
	for _, listing := range marketplace.Listings {
		if listing.TokenID == tokenID && listing.IsActive {
			return 0, fmt.Errorf("NFT already listed")
		}
	}

	for _, auction := range marketplace.Auctions {
		if auction.TokenID == tokenID && auction.IsActive {
			return 0, fmt.Errorf("NFT already in auction")
		}
	}

	listingID := marketplace.NextListingID
	listing := Listing{
		ListingID: listingID,
		TokenID:   tokenID,
		Seller:    caller,
		Price:     price,
		StartTime: time.Now().Unix(),
		EndTime:   time.Now().Unix() + duration,
		IsActive:  true,
		CreatedAt: time.Now().Unix(),
	}

	marketplace.Listings[listingID] = listing
	marketplace.NextListingID++

	marketplace.emitEvent("ListingCreated", map[string]interface{}{
		"listing_id": listingID,
		"token_id":   tokenID,
		"seller":     caller,
		"price":      price,
		"end_time":   listing.EndTime,
	})

	return listingID, nil
}

func (marketplace *NFTMarketplace) BuyNFT(listingID uint64) error {
	caller := "msg.sender" // In real implementation, get from context

	listing, exists := marketplace.Listings[listingID]
	if !exists {
		return fmt.Errorf("listing does not exist")
	}

	if !listing.IsActive {
		return fmt.Errorf("listing is not active")
	}

	if time.Now().Unix() > listing.EndTime {
		return fmt.Errorf("listing has expired")
	}

	nft := marketplace.NFTs[listing.TokenID]
	if nft.Owner != listing.Seller {
		return fmt.Errorf("NFT ownership has changed")
	}

	// Calculate fees
	platformFee := (listing.Price * marketplace.PlatformFee) / 10000
	royaltyFee := (listing.Price * nft.RoyaltyRate) / 10000
	sellerAmount := listing.Price - platformFee - royaltyFee

	// Transfer NFT
	nft.Owner = caller
	marketplace.NFTs[listing.TokenID] = nft

	// Deactivate listing
	listing.IsActive = false
	marketplace.Listings[listingID] = listing

	marketplace.emitEvent("NFTSold", map[string]interface{}{
		"listing_id":    listingID,
		"token_id":      listing.TokenID,
		"buyer":         caller,
		"seller":        listing.Seller,
		"price":         listing.Price,
		"platform_fee":  platformFee,
		"royalty_fee":   royaltyFee,
		"seller_amount": sellerAmount,
	})

	return nil
}

func (marketplace *NFTMarketplace) CancelListing(listingID uint64) error {
	caller := "msg.sender" // In real implementation, get from context

	listing, exists := marketplace.Listings[listingID]
	if !exists {
		return fmt.Errorf("listing does not exist")
	}

	if listing.Seller != caller {
		return fmt.Errorf("not the seller of this listing")
	}

	if !listing.IsActive {
		return fmt.Errorf("listing is not active")
	}

	listing.IsActive = false
	marketplace.Listings[listingID] = listing

	marketplace.emitEvent("ListingCancelled", map[string]interface{}{
		"listing_id": listingID,
		"token_id":   listing.TokenID,
		"seller":     caller,
	})

	return nil
}

func (marketplace *NFTMarketplace) CreateAuction(tokenID uint64, startPrice, reservePrice uint64, duration int64) (uint64, error) {
	caller := "msg.sender" // In real implementation, get from context

	nft, exists := marketplace.NFTs[tokenID]
	if !exists {
		return 0, fmt.Errorf("NFT does not exist")
	}

	if nft.Owner != caller {
		return 0, fmt.Errorf("not the owner of this NFT")
	}

	if duration < marketplace.MinAuctionTime {
		return 0, fmt.Errorf("auction duration too short")
	}

	if reservePrice < startPrice {
		return 0, fmt.Errorf("reserve price must be >= start price")
	}

	// Check if NFT is already listed or in auction
	for _, listing := range marketplace.Listings {
		if listing.TokenID == tokenID && listing.IsActive {
			return 0, fmt.Errorf("NFT already listed")
		}
	}

	for _, auction := range marketplace.Auctions {
		if auction.TokenID == tokenID && auction.IsActive {
			return 0, fmt.Errorf("NFT already in auction")
		}
	}

	auctionID := marketplace.NextAuctionID
	auction := Auction{
		AuctionID:     auctionID,
		TokenID:       tokenID,
		Seller:        caller,
		StartPrice:    startPrice,
		ReservePrice:  reservePrice,
		StartTime:     time.Now().Unix(),
		EndTime:       time.Now().Unix() + duration,
		HighestBid:    0,
		HighestBidder: "",
		IsActive:      true,
		CreatedAt:     time.Now().Unix(),
	}

	marketplace.Auctions[auctionID] = auction
	marketplace.NextAuctionID++

	marketplace.emitEvent("AuctionCreated", map[string]interface{}{
		"auction_id":    auctionID,
		"token_id":      tokenID,
		"seller":        caller,
		"start_price":   startPrice,
		"reserve_price": reservePrice,
		"end_time":      auction.EndTime,
	})

	return auctionID, nil
}

func (marketplace *NFTMarketplace) PlaceBid(auctionID uint64, amount uint64) error {
	caller := "msg.sender" // In real implementation, get from context

	auction, exists := marketplace.Auctions[auctionID]
	if !exists {
		return fmt.Errorf("auction does not exist")
	}

	if !auction.IsActive {
		return fmt.Errorf("auction is not active")
	}

	if time.Now().Unix() > auction.EndTime {
		return fmt.Errorf("auction has ended")
	}

	if amount <= auction.HighestBid {
		return fmt.Errorf("bid must be higher than current highest bid")
	}

	if amount < auction.StartPrice {
		return fmt.Errorf("bid must be at least the start price")
	}

	// Record bid
	bid := Bid{
		Bidder:    caller,
		AuctionID: auctionID,
		Amount:    amount,
		Timestamp: time.Now().Unix(),
	}
	marketplace.Bids = append(marketplace.Bids, bid)

	// Update auction
	auction.HighestBid = amount
	auction.HighestBidder = caller
	marketplace.Auctions[auctionID] = auction

	marketplace.emitEvent("BidPlaced", map[string]interface{}{
		"auction_id": auctionID,
		"bidder":     caller,
		"amount":     amount,
		"token_id":   auction.TokenID,
	})

	return nil
}

func (marketplace *NFTMarketplace) EndAuction(auctionID uint64) error {
	caller := "msg.sender" // In real implementation, get from context

	auction, exists := marketplace.Auctions[auctionID]
	if !exists {
		return fmt.Errorf("auction does not exist")
	}

	if !auction.IsActive {
		return fmt.Errorf("auction is not active")
	}

	if time.Now().Unix() <= auction.EndTime {
		return fmt.Errorf("auction has not ended yet")
	}

	// Check if reserve price was met
	if auction.HighestBid < auction.ReservePrice {
		// Reserve price not met, return NFT to seller
		auction.IsActive = false
		marketplace.Auctions[auctionID] = auction

		marketplace.emitEvent("AuctionEndedNoSale", map[string]interface{}{
			"auction_id":    auctionID,
			"token_id":      auction.TokenID,
			"highest_bid":   auction.HighestBid,
			"reserve_price": auction.ReservePrice,
		})
	} else {
		// Reserve price met, transfer NFT to winner
		nft := marketplace.NFTs[auction.TokenID]
		nft.Owner = auction.HighestBidder
		marketplace.NFTs[auction.TokenID] = nft

		// Calculate fees
		platformFee := (auction.HighestBid * marketplace.PlatformFee) / 10000
		royaltyFee := (auction.HighestBid * nft.RoyaltyRate) / 10000
		sellerAmount := auction.HighestBid - platformFee - royaltyFee

		auction.IsActive = false
		marketplace.Auctions[auctionID] = auction

		marketplace.emitEvent("AuctionEndedWithSale", map[string]interface{}{
			"auction_id":    auctionID,
			"token_id":      auction.TokenID,
			"winner":        auction.HighestBidder,
			"winning_bid":   auction.HighestBid,
			"seller":        auction.Seller,
			"platform_fee":  platformFee,
			"royalty_fee":   royaltyFee,
			"seller_amount": sellerAmount,
		})
	}

	return nil
}

func (marketplace *NFTMarketplace) GetNFT(tokenID uint64) (NFT, error) {
	nft, exists := marketplace.NFTs[tokenID]
	if !exists {
		return NFT{}, fmt.Errorf("NFT does not exist")
	}
	return nft, nil
}

func (marketplace *NFTMarketplace) GetListing(listingID uint64) (Listing, error) {
	listing, exists := marketplace.Listings[listingID]
	if !exists {
		return Listing{}, fmt.Errorf("listing does not exist")
	}
	return listing, nil
}

func (marketplace *NFTMarketplace) GetAuction(auctionID uint64) (Auction, error) {
	auction, exists := marketplace.Auctions[auctionID]
	if !exists {
		return Auction{}, fmt.Errorf("auction does not exist")
	}
	return auction, nil
}

func (marketplace *NFTMarketplace) SetPlatformFee(newFee uint64) error {
	caller := "msg.sender" // In real implementation, get from context
	if caller != marketplace.Owner {
		return fmt.Errorf("only owner can set platform fee")
	}

	if newFee > 1000 { // Max 10%
		return fmt.Errorf("platform fee too high")
	}

	marketplace.PlatformFee = newFee

	marketplace.emitEvent("PlatformFeeChanged", map[string]interface{}{
		"new_fee": newFee,
	})

	return nil
}

func (marketplace *NFTMarketplace) emitEvent(eventType string, data map[string]interface{}) {
	fmt.Printf("Event: %s - %+v\n", eventType, data)
}

// Test functions
func TestMarketplaceCreation() {
	marketplace := NewNFTMarketplace()
	err := marketplace.Initialize("0xowner")
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}
	fmt.Println("Marketplace created successfully")
}

func TestNFTMinting() {
	marketplace := NewNFTMarketplace()
	marketplace.Initialize("0xowner")

	tokenID, err := marketplace.MintNFT("0xcreator", "https://example.com/metadata", "Test NFT", 500)
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}
	fmt.Printf("NFT minted with token ID: %d\n", tokenID)
}

func TestListingCreation() {
	marketplace := NewNFTMarketplace()
	marketplace.Initialize("0xowner")
	marketplace.MintNFT("0xcreator", "https://example.com/metadata", "Test NFT", 500)

	listingID, err := marketplace.CreateListing(1, 1000, 3600)
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}
	fmt.Printf("Listing created with ID: %d\n", listingID)
}
