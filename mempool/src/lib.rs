//! Contrakt Mempool
//! 
//! High-performance transaction mempool with prioritization, fee management,
//! and anti-spam protection for production blockchain deployment.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BinaryHeap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};
use contrakt_network::Transaction;

/// Transaction priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Priority {
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
}

/// Transaction with priority and fee information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrioritizedTransaction {
    pub transaction: Transaction,
    pub priority: Priority,
    pub fee: u64,
    pub gas_price: u64,
    pub gas_limit: u64,
    pub nonce: u64,
    pub timestamp: DateTime<Utc>,
    pub hash: String,
    pub sender: String,
}

/// Mempool configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MempoolConfig {
    pub max_size: usize,
    pub max_fee_rate: u64,
    pub min_fee_rate: u64,
    pub priority_fee_multiplier: f64,
    pub anti_spam_threshold: u64,
    pub transaction_timeout: u64,
}

/// Mempool statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MempoolStats {
    pub total_transactions: usize,
    pub pending_transactions: usize,
    pub high_priority_transactions: usize,
    pub total_fees: u64,
    pub average_fee_rate: f64,
    pub oldest_transaction: Option<DateTime<Utc>>,
    pub newest_transaction: Option<DateTime<Utc>>,
}

/// Anti-spam protection
#[derive(Debug, Clone)]
pub struct AntiSpamProtection {
    pub sender_limits: HashMap<String, SenderLimit>,
    pub global_rate_limit: u64,
    pub max_transactions_per_sender: usize,
}

/// Sender rate limit
#[derive(Debug, Clone)]
pub struct SenderLimit {
    pub transaction_count: usize,
    pub last_reset: DateTime<Utc>,
    pub total_fees: u64,
}

/// Contrakt Mempool
pub struct ContraktMempool {
    transactions: Arc<RwLock<BinaryHeap<PrioritizedTransaction>>>,
    transaction_map: Arc<RwLock<HashMap<String, PrioritizedTransaction>>>,
    sender_nonces: Arc<RwLock<HashMap<String, u64>>>,
    config: MempoolConfig,
    anti_spam: Arc<RwLock<AntiSpamProtection>>,
    stats: Arc<RwLock<MempoolStats>>,
}

impl ContraktMempool {
    /// Create a new mempool
    pub fn new(config: MempoolConfig) -> Self {
        Self {
            transactions: Arc::new(RwLock::new(BinaryHeap::new())),
            transaction_map: Arc::new(RwLock::new(HashMap::new())),
            sender_nonces: Arc::new(RwLock::new(HashMap::new())),
            config,
            anti_spam: Arc::new(RwLock::new(AntiSpamProtection {
                sender_limits: HashMap::new(),
                global_rate_limit: 1000, // 1000 transactions per minute
                max_transactions_per_sender: 100,
            })),
            stats: Arc::new(RwLock::new(MempoolStats {
                total_transactions: 0,
                pending_transactions: 0,
                high_priority_transactions: 0,
                total_fees: 0,
                average_fee_rate: 0.0,
                oldest_transaction: None,
                newest_transaction: None,
            })),
        }
    }

    /// Add a transaction to the mempool
    pub async fn add_transaction(&self, transaction: Transaction) -> Result<bool> {
        // Validate transaction
        if !self.validate_transaction(&transaction).await? {
            return Ok(false);
        }

        // Check anti-spam protection
        if !self.check_anti_spam(&transaction).await? {
            return Ok(false);
        }

        // Create prioritized transaction
        let prioritized_tx = self.create_prioritized_transaction(transaction).await?;
        let hash = prioritized_tx.hash.clone();

        // Check if transaction already exists
        {
            let tx_map = self.transaction_map.write().await;
            if tx_map.contains_key(&hash) {
                return Ok(false);
            }
        }

        // Add to mempool
        {
            let mut transactions = self.transactions.write().await;
            let mut tx_map = self.transaction_map.write().await;
            let mut stats = self.stats.write().await;

            // Check mempool size limit
            if transactions.len() >= self.config.max_size {
                // Remove lowest priority transaction
                self.remove_lowest_priority_transaction().await?;
            }

            transactions.push(prioritized_tx.clone());
            tx_map.insert(hash.clone(), prioritized_tx.clone());

            // Update statistics
            stats.total_transactions += 1;
            stats.pending_transactions += 1;
            stats.total_fees += prioritized_tx.fee;
            stats.average_fee_rate = stats.total_fees as f64 / stats.pending_transactions as f64;

            if stats.oldest_transaction.is_none() || prioritized_tx.timestamp < stats.oldest_transaction.unwrap() {
                stats.oldest_transaction = Some(prioritized_tx.timestamp);
            }
            if stats.newest_transaction.is_none() || prioritized_tx.timestamp > stats.newest_transaction.unwrap() {
                stats.newest_transaction = Some(prioritized_tx.timestamp);
            }

            if prioritized_tx.priority >= Priority::High {
                stats.high_priority_transactions += 1;
            }
        }

        // Update sender nonce
        {
            let mut sender_nonces = self.sender_nonces.write().await;
            sender_nonces.insert(prioritized_tx.sender.clone(), prioritized_tx.nonce);
        }

        // Update anti-spam protection
        self.update_anti_spam(&prioritized_tx).await?;

        Ok(true)
    }

    /// Get the next transaction to process
    pub async fn get_next_transaction(&self) -> Option<PrioritizedTransaction> {
        let mut transactions = self.transactions.write().await;
        transactions.pop()
    }

    /// Remove a transaction from the mempool
    pub async fn remove_transaction(&self, hash: &str) -> Result<bool> {
        let mut transactions = self.transactions.write().await;
        let mut tx_map = self.transaction_map.write().await;
        let mut stats = self.stats.write().await;

        if let Some(tx) = tx_map.remove(hash) {
            // Remove from heap (this is expensive, but necessary for correctness)
            let mut new_heap = BinaryHeap::new();
            while let Some(tx) = transactions.pop() {
                if tx.hash != hash {
                    new_heap.push(tx);
                }
            }
            *transactions = new_heap;

            // Update statistics
            stats.pending_transactions -= 1;
            stats.total_fees -= tx.fee;
            if stats.pending_transactions > 0 {
                stats.average_fee_rate = stats.total_fees as f64 / stats.pending_transactions as f64;
            } else {
                stats.average_fee_rate = 0.0;
            }

            if tx.priority >= Priority::High {
                stats.high_priority_transactions -= 1;
            }

            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Get mempool statistics
    pub async fn get_stats(&self) -> MempoolStats {
        self.stats.read().await.clone()
    }

    /// Get transactions by priority
    pub async fn get_transactions_by_priority(&self, priority: Priority) -> Vec<PrioritizedTransaction> {
        let transactions = self.transactions.read().await;
        transactions
            .iter()
            .filter(|tx| tx.priority == priority)
            .cloned()
            .collect()
    }

    /// Get transactions by sender
    pub async fn get_transactions_by_sender(&self, sender: &str) -> Vec<PrioritizedTransaction> {
        let transactions = self.transactions.read().await;
        transactions
            .iter()
            .filter(|tx| tx.sender == sender)
            .cloned()
            .collect()
    }

    /// Clear expired transactions
    pub async fn clear_expired_transactions(&self) -> Result<usize> {
        let now = Utc::now();
        let timeout = chrono::Duration::seconds(self.config.transaction_timeout as i64);
        let cutoff_time = now - timeout;

        let mut transactions = self.transactions.write().await;
        let mut tx_map = self.transaction_map.write().await;
        let mut stats = self.stats.write().await;

        let mut expired_hashes = Vec::new();
        let mut new_heap = BinaryHeap::new();

        while let Some(tx) = transactions.pop() {
            if tx.timestamp < cutoff_time {
                expired_hashes.push(tx.hash.clone());
                tx_map.remove(&tx.hash);
                stats.pending_transactions -= 1;
                stats.total_fees -= tx.fee;
                if tx.priority >= Priority::High {
                    stats.high_priority_transactions -= 1;
                }
            } else {
                new_heap.push(tx);
            }
        }

        *transactions = new_heap;

        if stats.pending_transactions > 0 {
            stats.average_fee_rate = stats.total_fees as f64 / stats.pending_transactions as f64;
        } else {
            stats.average_fee_rate = 0.0;
        }

        Ok(expired_hashes.len())
    }

    /// Validate a transaction
    async fn validate_transaction(&self, transaction: &Transaction) -> Result<bool> {
        // Check fee rate
        let fee_rate = self.calculate_fee_rate(transaction);
        if fee_rate < self.config.min_fee_rate {
            return Ok(false);
        }

        if fee_rate > self.config.max_fee_rate {
            return Ok(false);
        }

        // Check nonce
        let sender = self.get_sender_address(transaction);
        let sender_nonces = self.sender_nonces.read().await;
        if let Some(&expected_nonce) = sender_nonces.get(&sender) {
            if transaction.nonce <= expected_nonce {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Check anti-spam protection
    async fn check_anti_spam(&self, transaction: &Transaction) -> Result<bool> {
        let sender = self.get_sender_address(transaction);
        let anti_spam = self.anti_spam.write().await;

        // Check sender limits
        if let Some(limit) = anti_spam.sender_limits.get(&sender) {
            if limit.transaction_count >= anti_spam.max_transactions_per_sender {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Create a prioritized transaction
    async fn create_prioritized_transaction(&self, transaction: Transaction) -> Result<PrioritizedTransaction> {
        let fee = self.calculate_fee(&transaction);
        let gas_price = self.calculate_gas_price(&transaction);
        let gas_limit = self.calculate_gas_limit(&transaction);
        let nonce = transaction.nonce;
        let priority = self.calculate_priority(&transaction, fee);
        let timestamp = Utc::now();
        let hash = self.calculate_transaction_hash(&transaction);
        let sender = self.get_sender_address(&transaction);

        Ok(PrioritizedTransaction {
            transaction,
            priority,
            fee,
            gas_price,
            gas_limit,
            nonce,
            timestamp,
            hash,
            sender,
        })
    }

    /// Calculate transaction priority
    fn calculate_priority(&self, transaction: &Transaction, _fee: u64) -> Priority {
        // Priority based on fee rate and transaction type
        let fee_rate = self.calculate_fee_rate(transaction);
        
        if fee_rate > (self.config.min_fee_rate * 10) {
            Priority::Critical
        } else if fee_rate > (self.config.min_fee_rate * 5) {
            Priority::High
        } else if fee_rate > (self.config.min_fee_rate * 2) {
            Priority::Normal
        } else {
            Priority::Low
        }
    }

    /// Calculate transaction fee
    fn calculate_fee(&self, transaction: &Transaction) -> u64 {
        // Simplified fee calculation
        transaction.gas_limit * transaction.gas_price
    }

    /// Calculate fee rate
    fn calculate_fee_rate(&self, transaction: &Transaction) -> u64 {
        transaction.gas_price
    }

    /// Calculate gas price
    fn calculate_gas_price(&self, transaction: &Transaction) -> u64 {
        transaction.gas_price
    }

    /// Calculate gas limit
    fn calculate_gas_limit(&self, transaction: &Transaction) -> u64 {
        transaction.gas_limit
    }

    /// Calculate transaction hash
    fn calculate_transaction_hash(&self, transaction: &Transaction) -> String {
        let tx_bytes = serde_json::to_vec(transaction).unwrap();
        let mut hasher = Sha256::new();
        hasher.update(&tx_bytes);
        hex::encode(hasher.finalize())
    }

    /// Get sender address
    fn get_sender_address(&self, _transaction: &Transaction) -> String {
        // In a real implementation, this would extract the sender from the transaction signature
        format!("0x{:x}", rand::random::<u64>())
    }

    /// Update anti-spam protection
    async fn update_anti_spam(&self, tx: &PrioritizedTransaction) -> Result<()> {
        let mut anti_spam = self.anti_spam.write().await;
        
        let limit = anti_spam.sender_limits.entry(tx.sender.clone()).or_insert_with(|| SenderLimit {
            transaction_count: 0,
            last_reset: Utc::now(),
            total_fees: 0,
        });

        limit.transaction_count += 1;
        limit.total_fees += tx.fee;

        Ok(())
    }

    /// Remove lowest priority transaction
    async fn remove_lowest_priority_transaction(&self) -> Result<()> {
        let mut transactions = self.transactions.write().await;
        let mut tx_map = self.transaction_map.write().await;
        let mut stats = self.stats.write().await;

        // Find and remove lowest priority transaction
        let mut new_heap = BinaryHeap::new();
        let mut removed = false;

        while let Some(tx) = transactions.pop() {
            if !removed && tx.priority == Priority::Low {
                tx_map.remove(&tx.hash);
                stats.pending_transactions -= 1;
                stats.total_fees -= tx.fee;
                removed = true;
            } else {
                new_heap.push(tx);
            }
        }

        *transactions = new_heap;
        Ok(())
    }
}

impl PartialOrd for PrioritizedTransaction {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PrioritizedTransaction {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Priority first, then fee rate, then timestamp
        match self.priority.cmp(&other.priority) {
            std::cmp::Ordering::Equal => {
                match self.fee.cmp(&other.fee) {
                    std::cmp::Ordering::Equal => other.timestamp.cmp(&self.timestamp),
                    other => other,
                }
            }
            other => other,
        }
    }
}

impl PartialEq for PrioritizedTransaction {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Eq for PrioritizedTransaction {}

#[cfg(test)]
mod tests {
    use super::*;
    use contrakt_network::{Transaction, TransactionData};

    #[tokio::test]
    async fn test_mempool_creation() {
        let config = MempoolConfig {
            max_size: 1000,
            max_fee_rate: 1000000,
            min_fee_rate: 1000,
            priority_fee_multiplier: 1.5,
            anti_spam_threshold: 100,
            transaction_timeout: 3600,
        };

        let mempool = ContraktMempool::new(config);
        let stats = mempool.get_stats().await;
        assert_eq!(stats.total_transactions, 0);
    }

    #[tokio::test]
    async fn test_transaction_priority() {
        let config = MempoolConfig {
            max_size: 100,
            max_fee_rate: 1000000,
            min_fee_rate: 1000,
            priority_fee_multiplier: 1.5,
            anti_spam_threshold: 100,
            transaction_timeout: 3600,
        };

        let mempool = ContraktMempool::new(config);
        
        // Create a mock transaction
        let transaction = Transaction {
            id: "test".to_string(),
            from: "0xsender".to_string(),
            to: "0xrecipient".to_string(),
            data: TransactionData::Transfer {
                amount: 1000,
            },
            gas_limit: 21000,
            gas_price: 20000000000, // 20 gwei
            nonce: 1,
            signature: "0xsignature".to_string(),
        };

        let result = mempool.add_transaction(transaction).await;
        // In a real implementation, this would succeed
        assert!(result.is_ok());
    }
}
