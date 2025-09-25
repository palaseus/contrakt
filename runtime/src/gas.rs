//! Gas metering for deterministic execution

/// Gas meter to track execution costs
#[derive(Debug, Clone)]
pub struct GasMeter {
    limit: u64,
    consumed: u64,
}

impl GasMeter {
    /// Create a new gas meter with the given limit
    pub fn new(limit: u64) -> Self {
        Self {
            limit,
            consumed: 0,
        }
    }
    
    /// Consume gas for an operation
    pub fn consume(&mut self, amount: u64) -> Result<(), GasError> {
        if self.consumed + amount > self.limit {
            return Err(GasError::LimitExceeded);
        }
        self.consumed += amount;
        Ok(())
    }
    
    /// Get the amount of gas consumed
    pub fn consumed(&self) -> u64 {
        self.consumed
    }
    
    /// Get the remaining gas
    pub fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.consumed)
    }
    
    /// Check if gas is exhausted
    pub fn is_exhausted(&self) -> bool {
        self.consumed >= self.limit
    }
    
    /// Reset the gas meter
    pub fn reset(&mut self, new_limit: u64) {
        self.limit = new_limit;
        self.consumed = 0;
    }
}

/// Gas metering errors
#[derive(Debug, thiserror::Error)]
pub enum GasError {
    #[error("Gas limit exceeded")]
    LimitExceeded,
}

/// Gas costs for different operations
pub mod costs {
    pub const WASM_INSTRUCTION: u64 = 1;
    pub const STORAGE_READ: u64 = 100;
    pub const STORAGE_WRITE: u64 = 200;
    pub const CRYPTO_HASH: u64 = 50;
    pub const EVENT_LOG: u64 = 10;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_gas_meter_creation() {
        let meter = GasMeter::new(1000);
        assert_eq!(meter.limit, 1000);
        assert_eq!(meter.consumed(), 0);
        assert_eq!(meter.remaining(), 1000);
        assert!(!meter.is_exhausted());
    }
    
    #[test]
    fn test_gas_consumption() {
        let mut meter = GasMeter::new(1000);
        
        // Consume some gas
        assert!(meter.consume(100).is_ok());
        assert_eq!(meter.consumed(), 100);
        assert_eq!(meter.remaining(), 900);
        
        // Consume more gas
        assert!(meter.consume(200).is_ok());
        assert_eq!(meter.consumed(), 300);
        assert_eq!(meter.remaining(), 700);
    }
    
    #[test]
    fn test_gas_limit_exceeded() {
        let mut meter = GasMeter::new(1000);
        
        // Consume all gas
        assert!(meter.consume(1000).is_ok());
        assert!(meter.is_exhausted());
        
        // Try to consume more gas
        assert!(meter.consume(1).is_err());
    }
    
    #[test]
    fn test_gas_reset() {
        let mut meter = GasMeter::new(1000);
        
        // Consume some gas
        assert!(meter.consume(500).is_ok());
        assert_eq!(meter.consumed(), 500);
        
        // Reset gas meter
        meter.reset(2000);
        assert_eq!(meter.limit, 2000);
        assert_eq!(meter.consumed(), 0);
        assert_eq!(meter.remaining(), 2000);
    }
}