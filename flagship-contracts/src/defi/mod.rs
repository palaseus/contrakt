//! Contrakt DeFi Contract (AMM)
//! 
//! An automated market maker implementation similar to Uniswap V2
//! with liquidity pools, swaps, and yield farming.

use contrakt_sdk::*;
use serde::{Deserialize, Serialize};

/// Liquidity pool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pool {
    pub token_a: String,
    pub token_b: String,
    pub reserve_a: u64,
    pub reserve_b: u64,
    pub total_supply: u64,
    pub fee_rate: u64, // Basis points (e.g., 30 = 0.3%)
    pub created_at: u64,
}

/// Liquidity position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub owner: String,
    pub pool_id: String,
    pub liquidity: u64,
    pub token_a_amount: u64,
    pub token_b_amount: u64,
    pub created_at: u64,
}

/// Swap event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapEvent {
    pub sender: String,
    pub token_in: String,
    pub token_out: String,
    pub amount_in: u64,
    pub amount_out: u64,
    pub timestamp: u64,
}

/// Add liquidity event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddLiquidityEvent {
    pub provider: String,
    pub token_a: String,
    pub token_b: String,
    pub amount_a: u64,
    pub amount_b: u64,
    pub liquidity: u64,
    pub timestamp: u64,
}

/// Remove liquidity event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveLiquidityEvent {
    pub provider: String,
    pub token_a: String,
    pub token_b: String,
    pub amount_a: u64,
    pub amount_b: u64,
    pub liquidity: u64,
    pub timestamp: u64,
}

/// Contrakt AMM Contract
pub struct ContraktAMM {
    pools: MapStorage<String, Pool>,
    positions: MapStorage<String, Position>,
    next_pool_id: u64,
    protocol_fee_rate: u64, // Protocol fee in basis points
    _fee_recipient: String,
}

impl ContraktAMM {
    /// Create a new AMM
    pub fn new(fee_recipient: String) -> Self {
        Self {
            pools: MapStorage::new("pools"),
            positions: MapStorage::new("positions"),
            next_pool_id: 1,
            protocol_fee_rate: 5, // 0.05%
            _fee_recipient: fee_recipient,
        }
    }

    /// Create a new liquidity pool
    pub fn create_pool(
        &mut self,
        token_a: String,
        token_b: String,
        initial_amount_a: u64,
        initial_amount_b: u64,
        fee_rate: u64,
    ) -> Result<String, String> {
        // Validate inputs
        if token_a == token_b {
            return Err("Cannot create pool with same token".to_string());
        }

        if initial_amount_a == 0 || initial_amount_b == 0 {
            return Err("Initial amounts must be greater than 0".to_string());
        }

        if fee_rate > 1000 {
            return Err("Fee rate cannot exceed 10%".to_string());
        }

        let pool_id = format!("pool_{}", self.next_pool_id);
        self.next_pool_id += 1;

        let pool = Pool {
            token_a: token_a.clone(),
            token_b: token_b.clone(),
            reserve_a: initial_amount_a,
            reserve_b: initial_amount_b,
            total_supply: 0, // Will be set when first liquidity is added
            fee_rate,
            created_at: chrono::Utc::now().timestamp() as u64,
        };

        self.pools.set_typed(&pool_id, &pool);

        // Emit pool created event
        EventLogger::log("PoolCreated", &serde_json::json!({
            "pool_id": pool_id,
            "token_a": token_a,
            "token_b": token_b,
            "fee_rate": fee_rate
        }));

        Ok(pool_id)
    }

    /// Add liquidity to a pool
    pub fn add_liquidity(
        &mut self,
        pool_id: &str,
        amount_a: u64,
        amount_b: u64,
    ) -> Result<u64, String> {
        let mut pool = self.pools.get_typed::<Pool>(pool_id)
            .ok_or("Pool not found")?;

        let provider = "msg.sender"; // In a real implementation, this would be the caller's address

        // Calculate liquidity to mint
        let liquidity = if pool.total_supply == 0 {
            // First liquidity provision
            ((amount_a * amount_b) as f64).sqrt() as u64
        } else {
            // Calculate based on existing reserves
            let liquidity_a = (amount_a * pool.total_supply) / pool.reserve_a;
            let liquidity_b = (amount_b * pool.total_supply) / pool.reserve_b;
            liquidity_a.min(liquidity_b)
        };

        if liquidity == 0 {
            return Err("Insufficient liquidity".to_string());
        }

        // Update pool reserves
        pool.reserve_a += amount_a;
        pool.reserve_b += amount_b;
        pool.total_supply += liquidity;

        self.pools.set_typed(pool_id, &pool);

        // Create position
        let position = Position {
            owner: provider.to_string(),
            pool_id: pool_id.to_string(),
            liquidity,
            token_a_amount: amount_a,
            token_b_amount: amount_b,
            created_at: chrono::Utc::now().timestamp() as u64,
        };

        let position_key = format!("{}:{}", provider, pool_id);
        self.positions.set_typed(&position_key, &position);

        // Emit add liquidity event
        EventLogger::log("AddLiquidity", &serde_json::json!({
            "provider": provider,
            "pool_id": pool_id,
            "amount_a": amount_a,
            "amount_b": amount_b,
            "liquidity": liquidity
        }));

        Ok(liquidity)
    }

    /// Remove liquidity from a pool
    pub fn remove_liquidity(
        &mut self,
        pool_id: &str,
        liquidity: u64,
    ) -> Result<(u64, u64), String> {
        let mut pool = self.pools.get_typed::<Pool>(pool_id)
            .ok_or("Pool not found")?;

        let provider = "msg.sender"; // In a real implementation, this would be the caller's address
        let position_key = format!("{}:{}", provider, pool_id);

        let mut position = self.positions.get_typed::<Position>(&position_key)
            .ok_or("Position not found")?;

        if position.liquidity < liquidity {
            return Err("Insufficient liquidity".to_string());
        }

        // Calculate amounts to return
        let amount_a = (liquidity * pool.reserve_a) / pool.total_supply;
        let amount_b = (liquidity * pool.reserve_b) / pool.total_supply;

        // Update pool reserves
        pool.reserve_a -= amount_a;
        pool.reserve_b -= amount_b;
        pool.total_supply -= liquidity;

        self.pools.set_typed(pool_id, &pool);

        // Update position
        position.liquidity -= liquidity;
        position.token_a_amount -= amount_a;
        position.token_b_amount -= amount_b;

        if position.liquidity == 0 {
            self.positions.remove(&position_key);
        } else {
            self.positions.set_typed(&position_key, &position);
        }

        // Emit remove liquidity event
        EventLogger::log("RemoveLiquidity", &serde_json::json!({
            "provider": provider,
            "pool_id": pool_id,
            "amount_a": amount_a,
            "amount_b": amount_b,
            "liquidity": liquidity
        }));

        Ok((amount_a, amount_b))
    }

    /// Swap tokens
    pub fn swap(
        &mut self,
        pool_id: &str,
        token_in: &str,
        amount_in: u64,
        min_amount_out: u64,
    ) -> Result<u64, String> {
        let mut pool = self.pools.get_typed::<Pool>(pool_id)
            .ok_or("Pool not found")?;

        let sender = "msg.sender"; // In a real implementation, this would be the caller's address

        // Determine swap direction
        let (reserve_in, reserve_out) = if token_in == pool.token_a {
            (pool.reserve_a, pool.reserve_b)
        } else if token_in == pool.token_b {
            (pool.reserve_b, pool.reserve_a)
        } else {
            return Err("Token not found in pool".to_string());
        };

        // Calculate output amount using constant product formula
        let amount_in_with_fee = amount_in * (10000 - pool.fee_rate) / 10000;
        let amount_out = (amount_in_with_fee * reserve_out) / (reserve_in + amount_in_with_fee);

        if amount_out < min_amount_out {
            return Err("Insufficient output amount".to_string());
        }

        // Update reserves
        if token_in == pool.token_a {
            pool.reserve_a += amount_in;
            pool.reserve_b -= amount_out;
        } else {
            pool.reserve_b += amount_in;
            pool.reserve_a -= amount_out;
        }

        self.pools.set_typed(pool_id, &pool);

        // Calculate protocol fee
        let protocol_fee = (amount_in * self.protocol_fee_rate) / 10000;
        // In a real implementation, this would transfer the fee to the fee recipient

        // Emit swap event
        EventLogger::log("Swap", &serde_json::json!({
            "sender": sender,
            "pool_id": pool_id,
            "token_in": token_in,
            "amount_in": amount_in,
            "amount_out": amount_out,
            "protocol_fee": protocol_fee
        }));

        Ok(amount_out)
    }

    /// Get pool information
    pub fn get_pool_info(&self, pool_id: &str) -> Result<serde_json::Value, String> {
        let pool = self.pools.get_typed::<Pool>(pool_id)
            .ok_or("Pool not found")?;

        Ok(serde_json::json!({
            "pool_id": pool_id,
            "token_a": pool.token_a,
            "token_b": pool.token_b,
            "reserve_a": pool.reserve_a,
            "reserve_b": pool.reserve_b,
            "total_supply": pool.total_supply,
            "fee_rate": pool.fee_rate,
            "created_at": pool.created_at
        }))
    }

    /// Get position information
    pub fn get_position_info(&self, provider: &str, pool_id: &str) -> Result<serde_json::Value, String> {
        let position_key = format!("{}:{}", provider, pool_id);
        let position = self.positions.get_typed::<Position>(&position_key)
            .ok_or("Position not found")?;

        Ok(serde_json::json!({
            "owner": position.owner,
            "pool_id": position.pool_id,
            "liquidity": position.liquidity,
            "token_a_amount": position.token_a_amount,
            "token_b_amount": position.token_b_amount,
            "created_at": position.created_at
        }))
    }

    /// Calculate swap output
    pub fn calculate_swap_output(
        &self,
        pool_id: &str,
        token_in: &str,
        amount_in: u64,
    ) -> Result<u64, String> {
        let pool = self.pools.get_typed::<Pool>(pool_id)
            .ok_or("Pool not found")?;

        let (reserve_in, reserve_out) = if token_in == pool.token_a {
            (pool.reserve_a, pool.reserve_b)
        } else if token_in == pool.token_b {
            (pool.reserve_b, pool.reserve_a)
        } else {
            return Err("Token not found in pool".to_string());
        };

        let amount_in_with_fee = amount_in * (10000 - pool.fee_rate) / 10000;
        let amount_out = (amount_in_with_fee * reserve_out) / (reserve_in + amount_in_with_fee);

        Ok(amount_out)
    }

    /// Get all pools
    pub fn get_all_pools(&self) -> Vec<serde_json::Value> {
        // In a real implementation, this would iterate through all pools
        vec![]
    }

    /// Get user positions
    pub fn get_user_positions(&self, _user: &str) -> Vec<serde_json::Value> {
        // In a real implementation, this would find all positions for the user
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_amm_creation() {
        let amm = ContraktAMM::new("0xfee_recipient".to_string());
        assert_eq!(amm.protocol_fee_rate, 5);
        assert_eq!(amm._fee_recipient, "0xfee_recipient");
    }

    #[test]
    fn test_pool_creation() {
        let mut amm = ContraktAMM::new("0xfee_recipient".to_string());
        
        let result = amm.create_pool(
            "0xtoken_a".to_string(),
            "0xtoken_b".to_string(),
            1000,
            2000,
            30, // 0.3%
        );

        assert!(result.is_ok());
        let pool_id = result.unwrap();
        assert!(!pool_id.is_empty());
    }

    #[test]
    fn test_add_liquidity() {
        let mut amm = ContraktAMM::new("0xfee_recipient".to_string());
        
        // Create pool first
        let pool_id = amm.create_pool(
            "0xtoken_a".to_string(),
            "0xtoken_b".to_string(),
            1000,
            2000,
            30,
        ).unwrap();

        // Add liquidity
        let result = amm.add_liquidity(&pool_id, 500, 1000);
        assert!(result.is_ok());
        let liquidity = result.unwrap();
        assert!(liquidity > 0);
    }

    #[test]
    fn test_swap() {
        let mut amm = ContraktAMM::new("0xfee_recipient".to_string());
        
        // Create pool and add liquidity
        let pool_id = amm.create_pool(
            "0xtoken_a".to_string(),
            "0xtoken_b".to_string(),
            1000,
            2000,
            30,
        ).unwrap();

        amm.add_liquidity(&pool_id, 1000, 2000).unwrap();

        // Perform swap
        let result = amm.swap(&pool_id, "0xtoken_a", 100, 0);
        assert!(result.is_ok());
        let amount_out = result.unwrap();
        assert!(amount_out > 0);
    }
}
