// C++ Game Contract - A sophisticated game with multiple players
// This contract demonstrates:
// - Complex state management
// - Player management
// - Game logic
// - Event emission
// - Access control

#include <string>
#include <vector>
#include <map>
#include <set>
#include <chrono>
#include <random>

struct Player {
    std::string address;
    std::string name;
    int level;
    int experience;
    int health;
    int max_health;
    int attack;
    int defense;
    int gold;
    std::set<std::string> items;
    bool is_online;
    int last_action_time;
    
    Player() : level(1), experience(0), health(100), max_health(100), 
               attack(10), defense(5), gold(0), is_online(false), last_action_time(0) {}
};

struct GameAction {
    std::string action_type;
    std::string player;
    std::string target;
    int value;
    int timestamp;
    
    GameAction(const std::string& type, const std::string& p, const std::string& t, int v)
        : action_type(type), player(p), target(t), value(v), timestamp(static_cast<int>(std::time(nullptr))) {}
};

class GameContract {
private:
    std::string owner;
    std::map<std::string, Player> players;
    std::vector<GameAction> game_actions;
    std::set<std::string> online_players;
    int game_start_time;
    bool game_active;
    int max_players;
    int current_players;
    
public:
    GameContract() : game_start_time(0), game_active(false), max_players(100), current_players(0) {}
    
    bool init(const std::string& owner_address, int max_players_count) {
        if (owner != "") {
            return false;
        }
        
        owner = owner_address;
        max_players = max_players_count;
        game_start_time = static_cast<int>(std::time(nullptr));
        game_active = true;
        
        emit_event("GameInitialized", {
            {"owner", owner},
            {"max_players", max_players},
            {"start_time", game_start_time}
        });
        
        return true;
    }
    
    bool register_player(const std::string& player_address, const std::string& player_name) {
        if (!game_active) {
            return false;
        }
        
        if (current_players >= max_players) {
            return false;
        }
        
        if (players.find(player_address) != players.end()) {
            return false;
        }
        
        Player new_player;
        new_player.address = player_address;
        new_player.name = player_name;
        new_player.level = 1;
        new_player.experience = 0;
        new_player.health = 100;
        new_player.max_health = 100;
        new_player.attack = 10;
        new_player.defense = 5;
        new_player.gold = 100; // Starting gold
        new_player.is_online = true;
        new_player.last_action_time = static_cast<int>(std::time(nullptr));
        
        players[player_address] = new_player;
        online_players.insert(player_address);
        current_players++;
        
        game_actions.emplace_back("player_registered", player_address, "", 0);
        
        emit_event("PlayerRegistered", {
            {"player", player_address},
            {"name", player_name},
            {"level", 1},
            {"gold", 100}
        });
        
        return true;
    }
    
    bool attack_player(const std::string& attacker, const std::string& target) {
        if (!game_active) {
            return false;
        }
        
        auto attacker_it = players.find(attacker);
        auto target_it = players.find(target);
        
        if (attacker_it == players.end() || target_it == players.end()) {
            return false;
        }
        
        if (!attacker_it->second.is_online || !target_it->second.is_online) {
            return false;
        }
        
        if (attacker_it->second.health <= 0 || target_it->second.health <= 0) {
            return false;
        }
        
        // Calculate damage
        int damage = attacker_it->second.attack - target_it->second.defense;
        if (damage < 1) damage = 1;
        
        target_it->second.health -= damage;
        if (target_it->second.health < 0) target_it->second.health = 0;
        
        // Give experience to attacker
        int exp_gained = damage * 2;
        attacker_it->second.experience += exp_gained;
        
        // Check for level up
        int exp_needed = attacker_it->second.level * 100;
        if (attacker_it->second.experience >= exp_needed) {
            attacker_it->second.level++;
            attacker_it->second.max_health += 20;
            attacker_it->second.health = attacker_it->second.max_health;
            attacker_it->second.attack += 5;
            attacker_it->second.defense += 2;
            
            emit_event("PlayerLevelUp", {
                {"player", attacker},
                {"new_level", attacker_it->second.level},
                {"new_health", attacker_it->second.max_health}
            });
        }
        
        game_actions.emplace_back("attack", attacker, target, damage);
        
        emit_event("PlayerAttacked", {
            {"attacker", attacker},
            {"target", target},
            {"damage", damage},
            {"target_health", target_it->second.health}
        });
        
        return true;
    }
    
    bool collect_gold(const std::string& player_address, int amount) {
        if (!game_active) {
            return false;
        }
        
        auto player_it = players.find(player_address);
        if (player_it == players.end()) {
            return false;
        }
        
        if (!player_it->second.is_online) {
            return false;
        }
        
        player_it->second.gold += amount;
        game_actions.emplace_back("collect_gold", player_address, "", amount);
        
        emit_event("GoldCollected", {
            {"player", player_address},
            {"amount", amount},
            {"total_gold", player_it->second.gold}
        });
        
        return true;
    }
    
    bool buy_item(const std::string& player_address, const std::string& item_name, int cost) {
        if (!game_active) {
            return false;
        }
        
        auto player_it = players.find(player_address);
        if (player_it == players.end()) {
            return false;
        }
        
        if (!player_it->second.is_online) {
            return false;
        }
        
        if (player_it->second.gold < cost) {
            return false;
        }
        
        player_it->second.gold -= cost;
        player_it->second.items.insert(item_name);
        
        game_actions.emplace_back("buy_item", player_address, item_name, cost);
        
        emit_event("ItemPurchased", {
            {"player", player_address},
            {"item", item_name},
            {"cost", cost},
            {"remaining_gold", player_it->second.gold}
        });
        
        return true;
    }
    
    Player get_player(const std::string& player_address) const {
        auto it = players.find(player_address);
        if (it != players.end()) {
            return it->second;
        }
        return Player();
    }
    
    std::vector<Player> get_all_players() const {
        std::vector<Player> result;
        for (const auto& pair : players) {
            result.push_back(pair.second);
        }
        return result;
    }
    
    std::vector<GameAction> get_recent_actions(int count = 10) const {
        std::vector<GameAction> result;
        int start = std::max(0, static_cast<int>(game_actions.size()) - count);
        for (int i = start; i < static_cast<int>(game_actions.size()); i++) {
            result.push_back(game_actions[i]);
        }
        return result;
    }
    
    int get_game_stats() const {
        return {
            {"total_players", current_players},
            {"online_players", static_cast<int>(online_players.size())},
            {"game_duration", static_cast<int>(std::time(nullptr)) - game_start_time},
            {"total_actions", static_cast<int>(game_actions.size())}
        };
    }
    
    bool is_game_active() const {
        return game_active;
    }
    
    void emit_event(const std::string& event_type, const std::map<std::string, std::string>& data) {
        // In a real implementation, this would emit events to the blockchain
        std::cout << "Event: " << event_type << " - ";
        for (const auto& pair : data) {
            std::cout << pair.first << ": " << pair.second << " ";
        }
        std::cout << std::endl;
    }
};
