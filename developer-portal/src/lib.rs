//! Contrakt Developer Portal
//! 
//! Web-based developer portal with contract registry, documentation,
//! and development tools for the Contrakt ecosystem.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Contract registry entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractRegistryEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub language: String,
    pub source_code: String,
    pub abi: String,
    pub verified: bool,
    pub downloads: u64,
    pub rating: f64,
    pub tags: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Developer portal
pub struct DeveloperPortal {
    contracts: HashMap<String, ContractRegistryEntry>,
    tutorials: Vec<Tutorial>,
    documentation: HashMap<String, String>,
}

/// Tutorial
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tutorial {
    pub id: String,
    pub title: String,
    pub description: String,
    pub content: String,
    pub difficulty: Difficulty,
    pub estimated_time: u32, // minutes
    pub prerequisites: Vec<String>,
}

/// Tutorial difficulty
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl DeveloperPortal {
    /// Create a new developer portal
    pub fn new() -> Self {
        let mut portal = Self {
            contracts: HashMap::new(),
            tutorials: Vec::new(),
            documentation: HashMap::new(),
        };
        
        portal.initialize_content();
        portal
    }

    /// Register a new contract
    pub fn register_contract(&mut self, contract: ContractRegistryEntry) -> Result<()> {
        self.contracts.insert(contract.id.clone(), contract);
        Ok(())
    }

    /// Search contracts
    pub fn search_contracts(&self, query: &str) -> Vec<ContractRegistryEntry> {
        self.contracts
            .values()
            .filter(|contract| {
                contract.name.to_lowercase().contains(&query.to_lowercase()) ||
                contract.description.to_lowercase().contains(&query.to_lowercase()) ||
                contract.tags.iter().any(|tag| tag.to_lowercase().contains(&query.to_lowercase()))
            })
            .cloned()
            .collect()
    }

    /// Get contract by ID
    pub fn get_contract(&self, id: &str) -> Option<ContractRegistryEntry> {
        self.contracts.get(id).cloned()
    }

    /// Initialize portal content
    fn initialize_content(&mut self) {
        // Add sample tutorials
        self.tutorials.push(Tutorial {
            id: "getting-started".to_string(),
            title: "Getting Started with Contrakt".to_string(),
            description: "Learn the basics of smart contract development on Contrakt".to_string(),
            content: "Welcome to Contrakt! This tutorial will guide you through...".to_string(),
            difficulty: Difficulty::Beginner,
            estimated_time: 30,
            prerequisites: vec![],
        });

        // Add documentation
        self.documentation.insert(
            "api-reference".to_string(),
            "Complete API reference for Contrakt development".to_string(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_developer_portal_creation() {
        let portal = DeveloperPortal::new();
        assert!(!portal.tutorials.is_empty());
    }

    #[test]
    fn test_contract_registration() {
        let mut portal = DeveloperPortal::new();
        let contract = ContractRegistryEntry {
            id: "test-contract".to_string(),
            name: "Test Contract".to_string(),
            description: "A test contract".to_string(),
            author: "Test Author".to_string(),
            version: "1.0.0".to_string(),
            language: "rust".to_string(),
            source_code: "contract Test {}".to_string(),
            abi: "[]".to_string(),
            verified: true,
            downloads: 0,
            rating: 5.0,
            tags: vec!["test".to_string()],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        
        let result = portal.register_contract(contract);
        assert!(result.is_ok());
    }
}
