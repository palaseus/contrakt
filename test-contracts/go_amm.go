// Go AMM Contract - A sophisticated Automated Market Maker
// This contract demonstrates:
// - Liquidity provision
// - Token swapping
// - Price discovery
// - Fee management
// - Event emission

package main

import (
	"fmt"
	"math"
	"time"
)

type TokenPair struct {
	TokenA      string `json:"token_a"`
	TokenB      string `json:"token_b"`
	ReserveA    uint64 `json:"reserve_a"`
	ReserveB    uint64 `json:"reserve_b"`
	TotalSupply uint64 `json:"total_supply"`
	FeeRate     uint64 `json:"fee_rate"` // in basis points (e.g., 30 = 0.3%)
}

type LiquidityPosition struct {
	Provider  string `json:"provider"`
	TokenA    string `json:"token_a"`
	TokenB    string `json:"token_b"`
	AmountA   uint64 `json:"amount_a"`
	AmountB   uint64 `json:"amount_b"`
	LPTokens  uint64 `json:"lp_tokens"`
	CreatedAt int64  `json:"created_at"`
}

type Swap struct {
	ID        uint64 `json:"id"`
	TokenIn   string `json:"token_in"`
	TokenOut  string `json:"token_out"`
	AmountIn  uint64 `json:"amount_in"`
	AmountOut uint64 `json:"amount_out"`
	Fee       uint64 `json:"fee"`
	Timestamp int64  `json:"timestamp"`
}

type AMMContract struct {
	Owner        string                       `json:"owner"`
	TokenPairs   map[string]TokenPair         `json:"token_pairs"`
	Positions    map[string]LiquidityPosition `json:"positions"`
	Swaps        []Swap                       `json:"swaps"`
	NextSwapID   uint64                       `json:"next_swap_id"`
	DefaultFee   uint64                       `json:"default_fee"` // in basis points
	MinLiquidity uint64                       `json:"min_liquidity"`
}

func NewAMMContract() *AMMContract {
	return &AMMContract{
		Owner:        "",
		TokenPairs:   make(map[string]TokenPair),
		Positions:    make(map[string]LiquidityPosition),
		Swaps:        make([]Swap, 0),
		NextSwapID:   0,
		DefaultFee:   30, // 0.3%
		MinLiquidity: 1000,
	}
}

func (amm *AMMContract) Initialize(owner string) error {
	if amm.Owner != "" {
		return fmt.Errorf("AMM already initialized")
	}

	amm.Owner = owner
	amm.emitEvent("AMMInitialized", map[string]interface{}{
		"owner":         owner,
		"default_fee":   amm.DefaultFee,
		"min_liquidity": amm.MinLiquidity,
	})

	return nil
}

func (amm *AMMContract) CreatePair(tokenA, tokenB string) error {
	caller := "msg.sender" // In real implementation, get from context
	if caller != amm.Owner {
		return fmt.Errorf("only owner can create pairs")
	}

	pairKey := amm.getPairKey(tokenA, tokenB)
	if _, exists := amm.TokenPairs[pairKey]; exists {
		return fmt.Errorf("pair already exists")
	}

	pair := TokenPair{
		TokenA:      tokenA,
		TokenB:      tokenB,
		ReserveA:    0,
		ReserveB:    0,
		TotalSupply: 0,
		FeeRate:     amm.DefaultFee,
	}

	amm.TokenPairs[pairKey] = pair

	amm.emitEvent("PairCreated", map[string]interface{}{
		"token_a":  tokenA,
		"token_b":  tokenB,
		"pair_key": pairKey,
	})

	return nil
}

func (amm *AMMContract) AddLiquidity(tokenA, tokenB string, amountA, amountB uint64) (uint64, error) {
	caller := "msg.sender" // In real implementation, get from context
	pairKey := amm.getPairKey(tokenA, tokenB)

	pair, exists := amm.TokenPairs[pairKey]
	if !exists {
		return 0, fmt.Errorf("pair does not exist")
	}

	// Check if this is the first liquidity provision
	if pair.TotalSupply == 0 {
		if amountA < amm.MinLiquidity || amountB < amm.MinLiquidity {
			return 0, fmt.Errorf("insufficient initial liquidity")
		}

		// First liquidity provision - mint LP tokens based on geometric mean
		lpTokens := uint64(math.Sqrt(float64(amountA * amountB)))
		pair.ReserveA = amountA
		pair.ReserveB = amountB
		pair.TotalSupply = lpTokens
	} else {
		// Calculate required amounts to maintain ratio
		requiredAmountB := (amountA * pair.ReserveB) / pair.ReserveA
		if amountB < requiredAmountB {
			return 0, fmt.Errorf("insufficient token B amount")
		}

		// Calculate LP tokens to mint
		lpTokens := (amountA * pair.TotalSupply) / pair.ReserveA
		if lpTokens == 0 {
			return 0, fmt.Errorf("insufficient liquidity provided")
		}

		pair.ReserveA += amountA
		pair.ReserveB += amountB
		pair.TotalSupply += lpTokens
	}

	amm.TokenPairs[pairKey] = pair

	// Create or update liquidity position
	positionKey := fmt.Sprintf("%s:%s:%s", caller, tokenA, tokenB)
	position := LiquidityPosition{
		Provider:  caller,
		TokenA:    tokenA,
		TokenB:    tokenB,
		AmountA:   amountA,
		AmountB:   amountB,
		LPTokens:  lpTokens,
		CreatedAt: time.Now().Unix(),
	}
	amm.Positions[positionKey] = position

	amm.emitEvent("LiquidityAdded", map[string]interface{}{
		"provider":  caller,
		"token_a":   tokenA,
		"token_b":   tokenB,
		"amount_a":  amountA,
		"amount_b":  amountB,
		"lp_tokens": lpTokens,
	})

	return lpTokens, nil
}

func (amm *AMMContract) RemoveLiquidity(tokenA, tokenB string, lpTokens uint64) (uint64, uint64, error) {
	caller := "msg.sender" // In real implementation, get from context
	pairKey := amm.getPairKey(tokenA, tokenB)

	pair, exists := amm.TokenPairs[pairKey]
	if !exists {
		return 0, 0, fmt.Errorf("pair does not exist")
	}

	positionKey := fmt.Sprintf("%s:%s:%s", caller, tokenA, tokenB)
	position, exists := amm.Positions[positionKey]
	if !exists {
		return 0, 0, fmt.Errorf("no liquidity position found")
	}

	if lpTokens > position.LPTokens {
		return 0, 0, fmt.Errorf("insufficient LP tokens")
	}

	// Calculate amounts to return
	amountA := (lpTokens * pair.ReserveA) / pair.TotalSupply
	amountB := (lpTokens * pair.ReserveB) / pair.TotalSupply

	if amountA == 0 || amountB == 0 {
		return 0, 0, fmt.Errorf("insufficient liquidity to remove")
	}

	// Update pair reserves
	pair.ReserveA -= amountA
	pair.ReserveB -= amountB
	pair.TotalSupply -= lpTokens

	amm.TokenPairs[pairKey] = pair

	// Update position
	position.LPTokens -= lpTokens
	amm.Positions[positionKey] = position

	amm.emitEvent("LiquidityRemoved", map[string]interface{}{
		"provider":  caller,
		"token_a":   tokenA,
		"token_b":   tokenB,
		"amount_a":  amountA,
		"amount_b":  amountB,
		"lp_tokens": lpTokens,
	})

	return amountA, amountB, nil
}

func (amm *AMMContract) Swap(tokenIn, tokenOut string, amountIn uint64) (uint64, error) {
	caller := "msg.sender" // In real implementation, get from context
	pairKey := amm.getPairKey(tokenIn, tokenOut)

	pair, exists := amm.TokenPairs[pairKey]
	if !exists {
		return 0, fmt.Errorf("pair does not exist")
	}

	if amountIn == 0 {
		return 0, fmt.Errorf("amount in must be greater than 0")
	}

	// Calculate amount out using constant product formula: x * y = k
	// With fee: amountOut = (amountIn * (10000 - feeRate) * reserveOut) / (reserveIn * 10000 + amountIn * (10000 - feeRate))

	var reserveIn, reserveOut uint64
	if tokenIn == pair.TokenA {
		reserveIn = pair.ReserveA
		reserveOut = pair.ReserveB
	} else {
		reserveIn = pair.ReserveB
		reserveOut = pair.ReserveA
	}

	if reserveIn == 0 || reserveOut == 0 {
		return 0, fmt.Errorf("insufficient liquidity")
	}

	// Calculate fee
	fee := (amountIn * pair.FeeRate) / 10000
	amountInAfterFee := amountIn - fee

	// Calculate amount out
	amountOut := (amountInAfterFee * reserveOut) / (reserveIn + amountInAfterFee)

	if amountOut == 0 {
		return 0, fmt.Errorf("insufficient liquidity for swap")
	}

	// Update reserves
	if tokenIn == pair.TokenA {
		pair.ReserveA += amountIn
		pair.ReserveB -= amountOut
	} else {
		pair.ReserveB += amountIn
		pair.ReserveA -= amountOut
	}

	amm.TokenPairs[pairKey] = pair

	// Record swap
	swap := Swap{
		ID:        amm.NextSwapID,
		TokenIn:   tokenIn,
		TokenOut:  tokenOut,
		AmountIn:  amountIn,
		AmountOut: amountOut,
		Fee:       fee,
		Timestamp: time.Now().Unix(),
	}
	amm.Swaps = append(amm.Swaps, swap)
	amm.NextSwapID++

	amm.emitEvent("SwapExecuted", map[string]interface{}{
		"swap_id":    swap.ID,
		"token_in":   tokenIn,
		"token_out":  tokenOut,
		"amount_in":  amountIn,
		"amount_out": amountOut,
		"fee":        fee,
	})

	return amountOut, nil
}

func (amm *AMMContract) GetReserves(tokenA, tokenB string) (uint64, uint64, error) {
	pairKey := amm.getPairKey(tokenA, tokenB)
	pair, exists := amm.TokenPairs[pairKey]
	if !exists {
		return 0, 0, fmt.Errorf("pair does not exist")
	}
	return pair.ReserveA, pair.ReserveB, nil
}

func (amm *AMMContract) GetPrice(tokenA, tokenB string) (float64, error) {
	reserveA, reserveB, err := amm.GetReserves(tokenA, tokenB)
	if err != nil {
		return 0, err
	}

	if reserveA == 0 {
		return 0, fmt.Errorf("insufficient liquidity for price calculation")
	}

	return float64(reserveB) / float64(reserveA), nil
}

func (amm *AMMContract) GetLiquidityPosition(provider, tokenA, tokenB string) (LiquidityPosition, error) {
	positionKey := fmt.Sprintf("%s:%s:%s", provider, tokenA, tokenB)
	position, exists := amm.Positions[positionKey]
	if !exists {
		return LiquidityPosition{}, fmt.Errorf("position not found")
	}
	return position, nil
}

func (amm *AMMContract) SetFeeRate(tokenA, tokenB string, newFeeRate uint64) error {
	caller := "msg.sender" // In real implementation, get from context
	if caller != amm.Owner {
		return fmt.Errorf("only owner can set fee rate")
	}

	if newFeeRate > 1000 { // Max 10%
		return fmt.Errorf("fee rate too high")
	}

	pairKey := amm.getPairKey(tokenA, tokenB)
	pair, exists := amm.TokenPairs[pairKey]
	if !exists {
		return fmt.Errorf("pair does not exist")
	}

	pair.FeeRate = newFeeRate
	amm.TokenPairs[pairKey] = pair

	amm.emitEvent("FeeRateChanged", map[string]interface{}{
		"token_a":      tokenA,
		"token_b":      tokenB,
		"new_fee_rate": newFeeRate,
	})

	return nil
}

func (amm *AMMContract) getPairKey(tokenA, tokenB string) string {
	if tokenA < tokenB {
		return fmt.Sprintf("%s:%s", tokenA, tokenB)
	}
	return fmt.Sprintf("%s:%s", tokenB, tokenA)
}

func (amm *AMMContract) emitEvent(eventType string, data map[string]interface{}) {
	fmt.Printf("Event: %s - %+v\n", eventType, data)
}

// Test functions
func TestAMMCreation() {
	amm := NewAMMContract()
	err := amm.Initialize("0xowner")
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}
	fmt.Println("AMM created successfully")
}

func TestPairCreation() {
	amm := NewAMMContract()
	amm.Initialize("0xowner")

	err := amm.CreatePair("TOKENA", "TOKENB")
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}
	fmt.Println("Pair created successfully")
}

func TestLiquidityProvision() {
	amm := NewAMMContract()
	amm.Initialize("0xowner")
	amm.CreatePair("TOKENA", "TOKENB")

	lpTokens, err := amm.AddLiquidity("TOKENA", "TOKENB", 1000, 2000)
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}
	fmt.Printf("Liquidity added, LP tokens: %d\n", lpTokens)
}
