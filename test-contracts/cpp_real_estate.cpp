// C++ Real Estate Contract - A comprehensive real estate management system
// This contract demonstrates:
// - Property management
// - Ownership transfers
// - Rental agreements
// - Property valuation
// - Event emission

#include <string>
#include <vector>
#include <map>
#include <set>
#include <chrono>
#include <random>

struct Property {
    std::string property_id;
    std::string address;
    std::string description;
    std::string owner;
    std::string property_type;
    double area;
    int bedrooms;
    int bathrooms;
    double price;
    bool is_for_sale;
    bool is_for_rent;
    std::string status;
    long created_at;
    long last_updated;
};

struct RentalAgreement {
    std::string agreement_id;
    std::string property_id;
    std::string landlord;
    std::string tenant;
    double monthly_rent;
    long start_date;
    long end_date;
    double security_deposit;
    bool is_active;
    long created_at;
};

struct PropertyValuation {
    std::string valuation_id;
    std::string property_id;
    std::string appraiser;
    double estimated_value;
    std::string valuation_method;
    std::string notes;
    long valuation_date;
    bool is_verified;
};

struct PropertyInspection {
    std::string inspection_id;
    std::string property_id;
    std::string inspector;
    std::string inspection_type;
    std::string status;
    std::string notes;
    long inspection_date;
    bool passed;
};

class RealEstateContract {
private:
    std::string owner;
    std::map<std::string, Property> properties;
    std::map<std::string, RentalAgreement> rental_agreements;
    std::map<std::string, PropertyValuation> valuations;
    std::map<std::string, PropertyInspection> inspections;
    std::set<std::string> authorized_agents;
    int next_property_id;
    int next_agreement_id;
    int next_valuation_id;
    int next_inspection_id;
    double platform_fee_rate;
    double min_property_value;

public:
    RealEstateContract() : next_property_id(1), next_agreement_id(1), 
                          next_valuation_id(1), next_inspection_id(1),
                          platform_fee_rate(0.025), min_property_value(10000.0) {}

    bool initialize(const std::string& contract_owner) {
        if (!owner.empty()) {
            return false;
        }
        
        owner = contract_owner;
        authorized_agents.insert(contract_owner);
        
        emitEvent("RealEstateContractInitialized", {
            {"owner", owner},
            {"platform_fee_rate", platform_fee_rate},
            {"min_property_value", min_property_value}
        });
        
        return true;
    }

    bool addAuthorizedAgent(const std::string& agent) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return false;
        }
        
        authorized_agents.insert(agent);
        
        emitEvent("AgentAuthorized", {
            {"agent", agent},
            {"authorized_by", caller}
        });
        
        return true;
    }

    std::string createProperty(const std::string& address, const std::string& description,
                             const std::string& property_type, double area, int bedrooms, 
                             int bathrooms, double price) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_agents.find(caller) == authorized_agents.end()) {
            return "";
        }
        
        if (price < min_property_value) {
            return "";
        }
        
        std::string property_id = "PROP_" + std::to_string(next_property_id++);
        
        Property property;
        property.property_id = property_id;
        property.address = address;
        property.description = description;
        property.owner = caller;
        property.property_type = property_type;
        property.area = area;
        property.bedrooms = bedrooms;
        property.bathrooms = bathrooms;
        property.price = price;
        property.is_for_sale = true;
        property.is_for_rent = false;
        property.status = "available";
        property.created_at = getCurrentTimestamp();
        property.last_updated = property.created_at;
        
        properties[property_id] = property;
        
        emitEvent("PropertyCreated", {
            {"property_id", property_id},
            {"address", address},
            {"owner", caller},
            {"price", price},
            {"property_type", property_type}
        });
        
        return property_id;
    }

    bool updatePropertyPrice(const std::string& property_id, double new_price) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_agents.find(caller) == authorized_agents.end()) {
            return false;
        }
        
        auto it = properties.find(property_id);
        if (it == properties.end()) {
            return false;
        }
        
        Property& property = it->second;
        if (property.owner != caller) {
            return false;
        }
        
        double old_price = property.price;
        property.price = new_price;
        property.last_updated = getCurrentTimestamp();
        
        emitEvent("PropertyPriceUpdated", {
            {"property_id", property_id},
            {"old_price", old_price},
            {"new_price", new_price},
            {"updated_by", caller}
        });
        
        return true;
    }

    bool transferOwnership(const std::string& property_id, const std::string& new_owner) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        auto it = properties.find(property_id);
        if (it == properties.end()) {
            return false;
        }
        
        Property& property = it->second;
        if (property.owner != caller) {
            return false;
        }
        
        std::string old_owner = property.owner;
        property.owner = new_owner;
        property.last_updated = getCurrentTimestamp();
        
        emitEvent("OwnershipTransferred", {
            {"property_id", property_id},
            {"old_owner", old_owner},
            {"new_owner", new_owner},
            {"transferred_by", caller}
        });
        
        return true;
    }

    std::string createRentalAgreement(const std::string& property_id, 
                                     const std::string& tenant, double monthly_rent,
                                     long duration_months, double security_deposit) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_agents.find(caller) == authorized_agents.end()) {
            return "";
        }
        
        auto it = properties.find(property_id);
        if (it == properties.end()) {
            return "";
        }
        
        Property& property = it->second;
        if (property.owner != caller) {
            return "";
        }
        
        if (!property.is_for_rent) {
            return "";
        }
        
        std::string agreement_id = "RENT_" + std::to_string(next_agreement_id++);
        
        RentalAgreement agreement;
        agreement.agreement_id = agreement_id;
        agreement.property_id = property_id;
        agreement.landlord = caller;
        agreement.tenant = tenant;
        agreement.monthly_rent = monthly_rent;
        agreement.start_date = getCurrentTimestamp();
        agreement.end_date = agreement.start_date + (duration_months * 30 * 24 * 3600);
        agreement.security_deposit = security_deposit;
        agreement.is_active = true;
        agreement.created_at = getCurrentTimestamp();
        
        rental_agreements[agreement_id] = agreement;
        
        property.status = "rented";
        property.last_updated = getCurrentTimestamp();
        
        emitEvent("RentalAgreementCreated", {
            {"agreement_id", agreement_id},
            {"property_id", property_id},
            {"landlord", caller},
            {"tenant", tenant},
            {"monthly_rent", monthly_rent},
            {"duration_months", duration_months}
        });
        
        return agreement_id;
    }

    bool terminateRentalAgreement(const std::string& agreement_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        auto it = rental_agreements.find(agreement_id);
        if (it == rental_agreements.end()) {
            return false;
        }
        
        RentalAgreement& agreement = it->second;
        if (agreement.landlord != caller && agreement.tenant != caller) {
            return false;
        }
        
        agreement.is_active = false;
        
        // Update property status
        auto prop_it = properties.find(agreement.property_id);
        if (prop_it != properties.end()) {
            prop_it->second.status = "available";
            prop_it->second.last_updated = getCurrentTimestamp();
        }
        
        emitEvent("RentalAgreementTerminated", {
            {"agreement_id", agreement_id},
            {"property_id", agreement.property_id},
            {"terminated_by", caller}
        });
        
        return true;
    }

    std::string conductPropertyValuation(const std::string& property_id, 
                                       const std::string& appraiser, double estimated_value,
                                       const std::string& valuation_method, 
                                       const std::string& notes) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_agents.find(caller) == authorized_agents.end()) {
            return "";
        }
        
        auto it = properties.find(property_id);
        if (it == properties.end()) {
            return "";
        }
        
        std::string valuation_id = "VAL_" + std::to_string(next_valuation_id++);
        
        PropertyValuation valuation;
        valuation.valuation_id = valuation_id;
        valuation.property_id = property_id;
        valuation.appraiser = appraiser;
        valuation.estimated_value = estimated_value;
        valuation.valuation_method = valuation_method;
        valuation.notes = notes;
        valuation.valuation_date = getCurrentTimestamp();
        valuation.is_verified = true;
        
        valuations[valuation_id] = valuation;
        
        emitEvent("PropertyValuationConducted", {
            {"valuation_id", valuation_id},
            {"property_id", property_id},
            {"appraiser", appraiser},
            {"estimated_value", estimated_value},
            {"valuation_method", valuation_method}
        });
        
        return valuation_id;
    }

    std::string schedulePropertyInspection(const std::string& property_id, 
                                          const std::string& inspector,
                                          const std::string& inspection_type) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_agents.find(caller) == authorized_agents.end()) {
            return "";
        }
        
        auto it = properties.find(property_id);
        if (it == properties.end()) {
            return "";
        }
        
        std::string inspection_id = "INS_" + std::to_string(next_inspection_id++);
        
        PropertyInspection inspection;
        inspection.inspection_id = inspection_id;
        inspection.property_id = property_id;
        inspection.inspector = inspector;
        inspection.inspection_type = inspection_type;
        inspection.status = "scheduled";
        inspection.notes = "";
        inspection.inspection_date = getCurrentTimestamp();
        inspection.passed = false;
        
        inspections[inspection_id] = inspection;
        
        emitEvent("PropertyInspectionScheduled", {
            {"inspection_id", inspection_id},
            {"property_id", property_id},
            {"inspector", inspector},
            {"inspection_type", inspection_type}
        });
        
        return inspection_id;
    }

    bool completePropertyInspection(const std::string& inspection_id, bool passed,
                                   const std::string& notes) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        auto it = inspections.find(inspection_id);
        if (it == inspections.end()) {
            return false;
        }
        
        PropertyInspection& inspection = it->second;
        if (inspection.inspector != caller) {
            return false;
        }
        
        inspection.status = "completed";
        inspection.notes = notes;
        inspection.passed = passed;
        
        emitEvent("PropertyInspectionCompleted", {
            {"inspection_id", inspection_id},
            {"property_id", inspection.property_id},
            {"inspector", caller},
            {"passed", passed},
            {"notes", notes}
        });
        
        return true;
    }

    Property getProperty(const std::string& property_id) const {
        auto it = properties.find(property_id);
        if (it == properties.end()) {
            return Property();
        }
        return it->second;
    }

    RentalAgreement getRentalAgreement(const std::string& agreement_id) const {
        auto it = rental_agreements.find(agreement_id);
        if (it == rental_agreements.end()) {
            return RentalAgreement();
        }
        return it->second;
    }

    std::vector<Property> getPropertiesByOwner(const std::string& owner) const {
        std::vector<Property> result;
        for (const auto& pair : properties) {
            if (pair.second.owner == owner) {
                result.push_back(pair.second);
            }
        }
        return result;
    }

    std::vector<Property> getPropertiesForSale() const {
        std::vector<Property> result;
        for (const auto& pair : properties) {
            if (pair.second.is_for_sale && pair.second.status == "available") {
                result.push_back(pair.second);
            }
        }
        return result;
    }

    std::vector<Property> getPropertiesForRent() const {
        std::vector<Property> result;
        for (const auto& pair : properties) {
            if (pair.second.is_for_rent && pair.second.status == "available") {
                result.push_back(pair.second);
            }
        }
        return result;
    }

    double calculatePlatformFee(double transaction_amount) const {
        return transaction_amount * platform_fee_rate;
    }

    void setPlatformFeeRate(double new_rate) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return;
        }
        
        platform_fee_rate = new_rate;
        
        emitEvent("PlatformFeeRateChanged", {
            {"new_rate", new_rate},
            {"changed_by", caller}
        });
    }

    void setMinPropertyValue(double new_min_value) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return;
        }
        
        min_property_value = new_min_value;
        
        emitEvent("MinPropertyValueChanged", {
            {"new_min_value", new_min_value},
            {"changed_by", caller}
        });
    }

    std::map<std::string, double> getContractStats() const {
        int total_properties = properties.size();
        int properties_for_sale = 0;
        int properties_for_rent = 0;
        int active_rentals = 0;
        double total_property_value = 0.0;
        
        for (const auto& pair : properties) {
            if (pair.second.is_for_sale) properties_for_sale++;
            if (pair.second.is_for_rent) properties_for_rent++;
            total_property_value += pair.second.price;
        }
        
        for (const auto& pair : rental_agreements) {
            if (pair.second.is_active) active_rentals++;
        }
        
        return {
            {"total_properties", total_properties},
            {"properties_for_sale", properties_for_sale},
            {"properties_for_rent", properties_for_rent},
            {"active_rentals", active_rentals},
            {"total_property_value", total_property_value},
            {"platform_fee_rate", platform_fee_rate}
        };
    }

private:
    long getCurrentTimestamp() const {
        return std::chrono::duration_cast<std::chrono::seconds>(
            std::chrono::system_clock::now().time_since_epoch()
        ).count();
    }

    void emitEvent(const std::string& event_type, const std::map<std::string, std::string>& data) {
        std::cout << "Event: " << event_type << " - ";
        for (const auto& pair : data) {
            std::cout << pair.first << ": " << pair.second << ", ";
        }
        std::cout << std::endl;
    }
};

// Test functions
void testRealEstateCreation() {
    RealEstateContract contract;
    bool success = contract.initialize("0xowner");
    assert(success);
    std::cout << "Real estate contract created successfully" << std::endl;
}

void testPropertyCreation() {
    RealEstateContract contract;
    contract.initialize("0xowner");
    
    std::string property_id = contract.createProperty(
        "123 Main St, City, State",
        "Beautiful family home with garden",
        "house",
        2000.0,
        3,
        2,
        250000.0
    );
    
    assert(!property_id.empty());
    std::cout << "Property created with ID: " << property_id << std::endl;
}

void testRentalAgreement() {
    RealEstateContract contract;
    contract.initialize("0xowner");
    
    std::string property_id = contract.createProperty(
        "456 Oak Ave, City, State",
        "Modern apartment for rent",
        "apartment",
        1200.0,
        2,
        1,
        180000.0
    );
    
    // In a real implementation, we would set the property as available for rent
    // and then create the rental agreement
    
    std::cout << "Property created for rental testing" << std::endl;
}

int main() {
    testRealEstateCreation();
    testPropertyCreation();
    testRentalAgreement();
    return 0;
}
