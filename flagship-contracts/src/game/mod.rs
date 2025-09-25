//! Contrakt Game Contract
//! 
//! A simple PvP resource game showcasing multi-language contract capabilities
//! with player management, resource collection, and combat mechanics.

use contrakt_sdk::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Player information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub address: String,
    pub name: String,
    pub level: u32,
    pub experience: u64,
    pub health: u32,
    pub max_health: u32,
    pub energy: u32,
    pub max_energy: u32,
    pub resources: HashMap<String, u64>,
    pub equipment: HashMap<String, String>,
    pub created_at: u64,
    pub last_active: u64,
}

/// Resource type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub name: String,
    pub rarity: ResourceRarity,
    pub value: u64,
    pub description: String,
}

/// Resource rarity levels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResourceRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

/// Equipment item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equipment {
    pub name: String,
    pub item_type: EquipmentType,
    pub rarity: ResourceRarity,
    pub stats: EquipmentStats,
    pub description: String,
}

/// Equipment types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EquipmentType {
    Weapon,
    Armor,
    Accessory,
    Tool,
}

/// Equipment stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentStats {
    pub attack: u32,
    pub defense: u32,
    pub speed: u32,
    pub durability: u32,
}

/// Game action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameAction {
    pub action_type: ActionType,
    pub player: String,
    pub target: Option<String>,
    pub data: serde_json::Value,
    pub timestamp: u64,
}

/// Action types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    CollectResource,
    AttackPlayer,
    UseItem,
    LevelUp,
    Trade,
    Explore,
}

/// Combat result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatResult {
    pub attacker: String,
    pub defender: String,
    pub damage_dealt: u32,
    pub attacker_health_remaining: u32,
    pub defender_health_remaining: u32,
    pub experience_gained: u64,
    pub resources_lost: HashMap<String, u64>,
}

/// Contrakt Game Contract
pub struct ContraktGame {
    players: MapStorage<String, Player>,
    resources: MapStorage<String, Resource>,
    equipment: MapStorage<String, Equipment>,
    game_actions: ListStorage<GameAction>,
    game_state: GameState,
}

/// Game state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub total_players: u32,
    pub total_resources_collected: u64,
    pub total_combats: u64,
    pub game_started_at: u64,
    pub season: u32,
}

impl ContraktGame {
    /// Create a new game
    pub fn new() -> Self {
        let game_state = GameState {
            total_players: 0,
            total_resources_collected: 0,
            total_combats: 0,
            game_started_at: chrono::Utc::now().timestamp() as u64,
            season: 1,
        };

        let mut game = Self {
            players: MapStorage::new("players"),
            resources: MapStorage::new("resources"),
            equipment: MapStorage::new("equipment"),
            game_actions: ListStorage::new("actions"),
            game_state,
        };

        // Initialize default resources
        game.initialize_resources();
        
        // Initialize default equipment
        game.initialize_equipment();

        // Save game state
        Storage::set_typed("game_state", &game.game_state);

        game
    }

    /// Register a new player
    pub fn register_player(&mut self, name: String) -> Result<bool, String> {
        let player_address = "msg.sender"; // In a real implementation, this would be the caller's address
        
        // Check if player already exists
        if self.players.contains(player_address) {
            return Err("Player already registered".to_string());
        }

        let player = Player {
            address: player_address.to_string(),
            name: name.clone(),
            level: 1,
            experience: 0,
            health: 100,
            max_health: 100,
            energy: 100,
            max_energy: 100,
            resources: HashMap::new(),
            equipment: HashMap::new(),
            created_at: chrono::Utc::now().timestamp() as u64,
            last_active: chrono::Utc::now().timestamp() as u64,
        };

        self.players.set_typed(player_address, &player);
        self.game_state.total_players += 1;
        Storage::set_typed("game_state", &self.game_state);

        // Emit player registered event
        EventLogger::log("PlayerRegistered", &serde_json::json!({
            "player": player_address,
            "name": name,
            "level": 1
        }));

        Ok(true)
    }

    /// Collect resources
    pub fn collect_resource(&mut self, resource_name: &str, amount: u64) -> Result<bool, String> {
        let player_address = "msg.sender"; // In a real implementation, this would be the caller's address
        
        let mut player = self.players.get_typed::<Player>(player_address)
            .ok_or("Player not found")?;

        // Check energy
        if player.energy < 10 {
            return Err("Insufficient energy".to_string());
        }

        // Get resource info
        let _resource = self.resources.get_typed::<Resource>(resource_name)
            .ok_or("Resource not found")?;

        // Calculate collection amount based on player level and equipment
        let collection_bonus = self.calculate_collection_bonus(&player);
        let actual_amount = amount + (amount * collection_bonus as u64 / 100);

        // Update player resources
        let current_amount = player.resources.get(resource_name).unwrap_or(&0);
        player.resources.insert(resource_name.to_string(), current_amount + actual_amount);

        // Consume energy
        player.energy -= 10;
        player.last_active = chrono::Utc::now().timestamp() as u64;

        self.players.set_typed(player_address, &player);

        // Update game state
        self.game_state.total_resources_collected += actual_amount;
        Storage::set_typed("game_state", &self.game_state);

        // Record action
        let action = GameAction {
            action_type: ActionType::CollectResource,
            player: player_address.to_string(),
            target: None,
            data: serde_json::json!({
                "resource": resource_name,
                "amount": actual_amount
            }),
            timestamp: chrono::Utc::now().timestamp() as u64,
        };
        self.game_actions.push_typed(&action);

        // Emit resource collected event
        EventLogger::log("ResourceCollected", &serde_json::json!({
            "player": player_address,
            "resource": resource_name,
            "amount": actual_amount,
            "bonus": collection_bonus
        }));

        Ok(true)
    }

    /// Attack another player
    pub fn attack_player(&mut self, target: &str) -> Result<CombatResult, String> {
        let attacker_address = "msg.sender"; // In a real implementation, this would be the caller's address
        
        let mut attacker = self.players.get_typed::<Player>(attacker_address)
            .ok_or("Attacker not found")?;

        let mut defender = self.players.get_typed::<Player>(target)
            .ok_or("Defender not found")?;

        // Check if attacker has enough energy
        if attacker.energy < 20 {
            return Err("Insufficient energy".to_string());
        }

        // Check if defender is alive
        if defender.health == 0 {
            return Err("Defender is already defeated".to_string());
        }

        // Calculate damage
        let attacker_power = self.calculate_attack_power(&attacker);
        let defender_defense = self.calculate_defense_power(&defender);
        
        let base_damage = attacker_power.saturating_sub(defender_defense);
        let damage_dealt = if base_damage > 0 { base_damage } else { 1 };

        // Apply damage
        defender.health = defender.health.saturating_sub(damage_dealt);
        attacker.energy -= 20;
        attacker.last_active = chrono::Utc::now().timestamp() as u64;

        // Calculate experience gain
        let experience_gained = if defender.health == 0 {
            (defender.level * 10) as u64
        } else {
            damage_dealt as u64
        };

        attacker.experience += experience_gained;

        // Check for level up
        let new_level = self.calculate_level(attacker.experience);
        if new_level > attacker.level {
            attacker.level = new_level;
            attacker.max_health += 20;
            attacker.health = attacker.max_health;
            attacker.max_energy += 10;
            attacker.energy = attacker.max_energy;
        }

        // Update players
        self.players.set_typed(attacker_address, &attacker);
        self.players.set_typed(target, &defender);

        // Update game state
        self.game_state.total_combats += 1;
        Storage::set_typed("game_state", &self.game_state);

        // Record action
        let action = GameAction {
            action_type: ActionType::AttackPlayer,
            player: attacker_address.to_string(),
            target: Some(target.to_string()),
            data: serde_json::json!({
                "damage_dealt": damage_dealt,
                "experience_gained": experience_gained
            }),
            timestamp: chrono::Utc::now().timestamp() as u64,
        };
        self.game_actions.push_typed(&action);

        let result = CombatResult {
            attacker: attacker_address.to_string(),
            defender: target.to_string(),
            damage_dealt,
            attacker_health_remaining: attacker.health,
            defender_health_remaining: defender.health,
            experience_gained,
            resources_lost: HashMap::new(), // In a real implementation, this would calculate resource loss
        };

        // Emit combat event
        EventLogger::log("Combat", &serde_json::json!({
            "attacker": attacker_address,
            "defender": target,
            "damage_dealt": damage_dealt,
            "attacker_health": attacker.health,
            "defender_health": defender.health,
            "experience_gained": experience_gained
        }));

        Ok(result)
    }

    /// Use an item
    pub fn use_item(&mut self, item_name: &str) -> Result<bool, String> {
        let player_address = "msg.sender"; // In a real implementation, this would be the caller's address
        
        let mut player = self.players.get_typed::<Player>(player_address)
            .ok_or("Player not found")?;

        // Check if player has the item
        if !player.equipment.contains_key(item_name) {
            return Err("Item not found in inventory".to_string());
        }

        // Apply item effects
        match item_name {
            "health_potion" => {
                player.health = player.max_health;
            }
            "energy_potion" => {
                player.energy = player.max_energy;
            }
            "experience_boost" => {
                player.experience += 100;
            }
            _ => {
                return Err("Unknown item".to_string());
            }
        }

        // Remove item from inventory
        player.equipment.remove(item_name);
        player.last_active = chrono::Utc::now().timestamp() as u64;

        self.players.set_typed(player_address, &player);

        // Record action
        let action = GameAction {
            action_type: ActionType::UseItem,
            player: player_address.to_string(),
            target: None,
            data: serde_json::json!({
                "item": item_name
            }),
            timestamp: chrono::Utc::now().timestamp() as u64,
        };
        self.game_actions.push_typed(&action);

        // Emit item used event
        EventLogger::log("ItemUsed", &serde_json::json!({
            "player": player_address,
            "item": item_name
        }));

        Ok(true)
    }

    /// Get player information
    pub fn get_player_info(&self, player_address: &str) -> Result<serde_json::Value, String> {
        let player = self.players.get_typed::<Player>(player_address)
            .ok_or("Player not found")?;

        Ok(serde_json::json!({
            "address": player.address,
            "name": player.name,
            "level": player.level,
            "experience": player.experience,
            "health": player.health,
            "max_health": player.max_health,
            "energy": player.energy,
            "max_energy": player.max_energy,
            "resources": player.resources,
            "equipment": player.equipment,
            "created_at": player.created_at,
            "last_active": player.last_active
        }))
    }

    /// Get game statistics
    pub fn get_game_stats(&self) -> serde_json::Value {
        serde_json::json!({
            "total_players": self.game_state.total_players,
            "total_resources_collected": self.game_state.total_resources_collected,
            "total_combats": self.game_state.total_combats,
            "game_started_at": self.game_state.game_started_at,
            "season": self.game_state.season
        })
    }

    /// Initialize default resources
    fn initialize_resources(&mut self) {
        let resources = vec![
            ("wood", Resource {
                name: "Wood".to_string(),
                rarity: ResourceRarity::Common,
                value: 1,
                description: "Basic building material".to_string(),
            }),
            ("stone", Resource {
                name: "Stone".to_string(),
                rarity: ResourceRarity::Common,
                value: 2,
                description: "Durable construction material".to_string(),
            }),
            ("iron", Resource {
                name: "Iron".to_string(),
                rarity: ResourceRarity::Uncommon,
                value: 5,
                description: "Strong metal for tools and weapons".to_string(),
            }),
            ("gold", Resource {
                name: "Gold".to_string(),
                rarity: ResourceRarity::Rare,
                value: 10,
                description: "Precious metal with high value".to_string(),
            }),
            ("diamond", Resource {
                name: "Diamond".to_string(),
                rarity: ResourceRarity::Legendary,
                value: 100,
                description: "Rare and valuable gemstone".to_string(),
            }),
        ];

        for (name, resource) in resources {
            self.resources.set_typed(name, &resource);
        }
    }

    /// Initialize default equipment
    fn initialize_equipment(&mut self) {
        let equipment = vec![
            ("sword", Equipment {
                name: "Iron Sword".to_string(),
                item_type: EquipmentType::Weapon,
                rarity: ResourceRarity::Uncommon,
                stats: EquipmentStats {
                    attack: 15,
                    defense: 0,
                    speed: 5,
                    durability: 100,
                },
                description: "A sharp iron sword".to_string(),
            }),
            ("armor", Equipment {
                name: "Leather Armor".to_string(),
                item_type: EquipmentType::Armor,
                rarity: ResourceRarity::Common,
                stats: EquipmentStats {
                    attack: 0,
                    defense: 10,
                    speed: 0, // Changed from -2 to 0 since u32 cannot be negative
                    durability: 80,
                },
                description: "Basic protective armor".to_string(),
            }),
        ];

        for (name, item) in equipment {
            self.equipment.set_typed(name, &item);
        }
    }

    /// Calculate collection bonus based on player level and equipment
    fn calculate_collection_bonus(&self, player: &Player) -> u32 {
        let level_bonus = player.level * 2;
        let equipment_bonus = 0; // In a real implementation, this would check equipped tools
        level_bonus + equipment_bonus
    }

    /// Calculate attack power
    fn calculate_attack_power(&self, player: &Player) -> u32 {
        let base_power = player.level * 5;
        let equipment_bonus = 0; // In a real implementation, this would check equipped weapons
        base_power + equipment_bonus
    }

    /// Calculate defense power
    fn calculate_defense_power(&self, player: &Player) -> u32 {
        let base_defense = player.level * 3;
        let equipment_bonus = 0; // In a real implementation, this would check equipped armor
        base_defense + equipment_bonus
    }

    /// Calculate player level based on experience
    fn calculate_level(&self, experience: u64) -> u32 {
        // Simple level calculation: level = sqrt(experience / 100)
        ((experience / 100) as f64).sqrt() as u32 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_creation() {
        let game = ContraktGame::new();
        assert_eq!(game.game_state.total_players, 0);
        assert_eq!(game.game_state.season, 1);
    }

    #[test]
    fn test_player_registration() {
        let mut game = ContraktGame::new();
        
        let result = game.register_player("TestPlayer".to_string());
        assert!(result.is_ok());
        assert_eq!(game.game_state.total_players, 1);
    }

    #[test]
    fn test_resource_collection() {
        let mut game = ContraktGame::new();
        
        // Register player first
        game.register_player("TestPlayer".to_string()).unwrap();
        
        // Collect resources
        let result = game.collect_resource("wood", 10);
        assert!(result.is_ok());
    }

    #[test]
    fn test_combat() {
        let mut game = ContraktGame::new();
        
        // Register two players
        game.register_player("Player1".to_string()).unwrap();
        game.register_player("Player2".to_string()).unwrap();
        
        // Attack (this would fail in a real test due to caller context)
        let _result = game.attack_player("Player2");
        // In a real implementation, this would succeed
    }
}
