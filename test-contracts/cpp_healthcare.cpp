// C++ Healthcare Records Contract - A comprehensive healthcare management system
// This contract demonstrates:
// - Patient record management
// - Medical history tracking
// - Access control and privacy
// - Prescription management
// - Event emission

#include <string>
#include <vector>
#include <map>
#include <set>
#include <chrono>
#include <random>

struct Patient {
    std::string patient_id;
    std::string name;
    std::string date_of_birth;
    std::string gender;
    std::string blood_type;
    std::string emergency_contact;
    std::string primary_physician;
    long created_at;
    long last_updated;
    bool is_active;
};

struct MedicalRecord {
    std::string record_id;
    std::string patient_id;
    std::string physician_id;
    std::string diagnosis;
    std::string treatment;
    std::string notes;
    std::string symptoms;
    std::string vital_signs;
    long record_date;
    std::string record_type;
    bool is_confidential;
};

struct Prescription {
    std::string prescription_id;
    std::string patient_id;
    std::string physician_id;
    std::string medication_name;
    std::string dosage;
    std::string frequency;
    int quantity;
    long start_date;
    long end_date;
    bool is_active;
    std::string pharmacy_notes;
};

struct Appointment {
    std::string appointment_id;
    std::string patient_id;
    std::string physician_id;
    std::string appointment_type;
    long scheduled_date;
    long duration_minutes;
    std::string status;
    std::string notes;
    bool is_urgent;
};

struct AccessLog {
    std::string log_id;
    std::string patient_id;
    std::string accessed_by;
    std::string access_type;
    long access_time;
    std::string purpose;
    bool is_authorized;
};

class HealthcareContract {
private:
    std::string owner;
    std::map<std::string, Patient> patients;
    std::map<std::string, MedicalRecord> medical_records;
    std::map<std::string, Prescription> prescriptions;
    std::map<std::string, Appointment> appointments;
    std::map<std::string, AccessLog> access_logs;
    std::set<std::string> authorized_physicians;
    std::set<std::string> authorized_pharmacists;
    std::set<std::string> authorized_nurses;
    std::map<std::string, std::set<std::string>> patient_access_permissions;
    int next_patient_id;
    int next_record_id;
    int next_prescription_id;
    int next_appointment_id;
    int next_log_id;
    bool emergency_mode;
    long data_retention_period;

public:
    HealthcareContract() : next_patient_id(1), next_record_id(1), 
                          next_prescription_id(1), next_appointment_id(1),
                          next_log_id(1), emergency_mode(false),
                          data_retention_period(7 * 365 * 24 * 3600) {} // 7 years

    bool initialize(const std::string& contract_owner) {
        if (!owner.empty()) {
            return false;
        }
        
        owner = contract_owner;
        authorized_physicians.insert(contract_owner);
        
        emitEvent("HealthcareContractInitialized", {
            {"owner", owner},
            {"data_retention_period", data_retention_period}
        });
        
        return true;
    }

    bool addAuthorizedPhysician(const std::string& physician_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return false;
        }
        
        authorized_physicians.insert(physician_id);
        
        emitEvent("PhysicianAuthorized", {
            {"physician_id", physician_id},
            {"authorized_by", caller}
        });
        
        return true;
    }

    bool addAuthorizedPharmacist(const std::string& pharmacist_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return false;
        }
        
        authorized_pharmacists.insert(pharmacist_id);
        
        emitEvent("PharmacistAuthorized", {
            {"pharmacist_id", pharmacist_id},
            {"authorized_by", caller}
        });
        
        return true;
    }

    bool addAuthorizedNurse(const std::string& nurse_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return false;
        }
        
        authorized_nurses.insert(nurse_id);
        
        emitEvent("NurseAuthorized", {
            {"nurse_id", nurse_id},
            {"authorized_by", caller}
        });
        
        return true;
    }

    std::string registerPatient(const std::string& name, const std::string& date_of_birth,
                              const std::string& gender, const std::string& blood_type,
                              const std::string& emergency_contact) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_physicians.find(caller) == authorized_physicians.end() &&
            authorized_nurses.find(caller) == authorized_nurses.end()) {
            return "";
        }
        
        std::string patient_id = "PAT_" + std::to_string(next_patient_id++);
        
        Patient patient;
        patient.patient_id = patient_id;
        patient.name = name;
        patient.date_of_birth = date_of_birth;
        patient.gender = gender;
        patient.blood_type = blood_type;
        patient.emergency_contact = emergency_contact;
        patient.primary_physician = caller;
        patient.created_at = getCurrentTimestamp();
        patient.last_updated = patient.created_at;
        patient.is_active = true;
        
        patients[patient_id] = patient;
        
        // Grant access to the registering physician/nurse
        patient_access_permissions[patient_id].insert(caller);
        
        emitEvent("PatientRegistered", {
            {"patient_id", patient_id},
            {"name", name},
            {"registered_by", caller}
        });
        
        return patient_id;
    }

    bool grantAccessToPatient(const std::string& patient_id, const std::string& healthcare_provider) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_physicians.find(caller) == authorized_physicians.end()) {
            return false;
        }
        
        if (patients.find(patient_id) == patients.end()) {
            return false;
        }
        
        patient_access_permissions[patient_id].insert(healthcare_provider);
        
        emitEvent("PatientAccessGranted", {
            {"patient_id", patient_id},
            {"healthcare_provider", healthcare_provider},
            {"granted_by", caller}
        });
        
        return true;
    }

    std::string createMedicalRecord(const std::string& patient_id, const std::string& diagnosis,
                                   const std::string& treatment, const std::string& notes,
                                   const std::string& symptoms, const std::string& vital_signs,
                                   const std::string& record_type, bool is_confidential) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_physicians.find(caller) == authorized_physicians.end()) {
            return "";
        }
        
        if (patients.find(patient_id) == patients.end()) {
            return "";
        }
        
        if (patient_access_permissions[patient_id].find(caller) == 
            patient_access_permissions[patient_id].end()) {
            return "";
        }
        
        std::string record_id = "REC_" + std::to_string(next_record_id++);
        
        MedicalRecord record;
        record.record_id = record_id;
        record.patient_id = patient_id;
        record.physician_id = caller;
        record.diagnosis = diagnosis;
        record.treatment = treatment;
        record.notes = notes;
        record.symptoms = symptoms;
        record.vital_signs = vital_signs;
        record.record_date = getCurrentTimestamp();
        record.record_type = record_type;
        record.is_confidential = is_confidential;
        
        medical_records[record_id] = record;
        
        // Log access
        logAccess(patient_id, caller, "create_record", "Medical record creation");
        
        emitEvent("MedicalRecordCreated", {
            {"record_id", record_id},
            {"patient_id", patient_id},
            {"physician_id", caller},
            {"diagnosis", diagnosis},
            {"record_type", record_type}
        });
        
        return record_id;
    }

    std::string createPrescription(const std::string& patient_id, const std::string& medication_name,
                                 const std::string& dosage, const std::string& frequency,
                                 int quantity, long duration_days) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_physicians.find(caller) == authorized_physicians.end()) {
            return "";
        }
        
        if (patients.find(patient_id) == patients.end()) {
            return "";
        }
        
        if (patient_access_permissions[patient_id].find(caller) == 
            patient_access_permissions[patient_id].end()) {
            return "";
        }
        
        std::string prescription_id = "PRES_" + std::to_string(next_prescription_id++);
        
        Prescription prescription;
        prescription.prescription_id = prescription_id;
        prescription.patient_id = patient_id;
        prescription.physician_id = caller;
        prescription.medication_name = medication_name;
        prescription.dosage = dosage;
        prescription.frequency = frequency;
        prescription.quantity = quantity;
        prescription.start_date = getCurrentTimestamp();
        prescription.end_date = prescription.start_date + (duration_days * 24 * 3600);
        prescription.is_active = true;
        prescription.pharmacy_notes = "";
        
        prescriptions[prescription_id] = prescription;
        
        // Log access
        logAccess(patient_id, caller, "create_prescription", "Prescription creation");
        
        emitEvent("PrescriptionCreated", {
            {"prescription_id", prescription_id},
            {"patient_id", patient_id},
            {"physician_id", caller},
            {"medication_name", medication_name},
            {"quantity", quantity}
        });
        
        return prescription_id;
    }

    bool fillPrescription(const std::string& prescription_id, const std::string& pharmacy_notes) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_pharmacists.find(caller) == authorized_pharmacists.end()) {
            return false;
        }
        
        auto it = prescriptions.find(prescription_id);
        if (it == prescriptions.end()) {
            return false;
        }
        
        Prescription& prescription = it->second;
        if (!prescription.is_active) {
            return false;
        }
        
        prescription.pharmacy_notes = pharmacy_notes;
        
        // Log access
        logAccess(prescription.patient_id, caller, "fill_prescription", "Prescription filled");
        
        emitEvent("PrescriptionFilled", {
            {"prescription_id", prescription_id},
            {"patient_id", prescription.patient_id},
            {"pharmacist_id", caller},
            {"pharmacy_notes", pharmacy_notes}
        });
        
        return true;
    }

    std::string scheduleAppointment(const std::string& patient_id, const std::string& appointment_type,
                                   long scheduled_date, long duration_minutes, bool is_urgent) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_physicians.find(caller) == authorized_physicians.end() &&
            authorized_nurses.find(caller) == authorized_nurses.end()) {
            return "";
        }
        
        if (patients.find(patient_id) == patients.end()) {
            return "";
        }
        
        std::string appointment_id = "APT_" + std::to_string(next_appointment_id++);
        
        Appointment appointment;
        appointment.appointment_id = appointment_id;
        appointment.patient_id = patient_id;
        appointment.physician_id = caller;
        appointment.appointment_type = appointment_type;
        appointment.scheduled_date = scheduled_date;
        appointment.duration_minutes = duration_minutes;
        appointment.status = "scheduled";
        appointment.notes = "";
        appointment.is_urgent = is_urgent;
        
        appointments[appointment_id] = appointment;
        
        // Log access
        logAccess(patient_id, caller, "schedule_appointment", "Appointment scheduled");
        
        emitEvent("AppointmentScheduled", {
            {"appointment_id", appointment_id},
            {"patient_id", patient_id},
            {"physician_id", caller},
            {"appointment_type", appointment_type},
            {"scheduled_date", scheduled_date}
        });
        
        return appointment_id;
    }

    bool completeAppointment(const std::string& appointment_id, const std::string& notes) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        auto it = appointments.find(appointment_id);
        if (it == appointments.end()) {
            return false;
        }
        
        Appointment& appointment = it->second;
        if (appointment.physician_id != caller) {
            return false;
        }
        
        appointment.status = "completed";
        appointment.notes = notes;
        
        // Log access
        logAccess(appointment.patient_id, caller, "complete_appointment", "Appointment completed");
        
        emitEvent("AppointmentCompleted", {
            {"appointment_id", appointment_id},
            {"patient_id", appointment.patient_id},
            {"physician_id", caller},
            {"notes", notes}
        });
        
        return true;
    }

    std::vector<MedicalRecord> getPatientRecords(const std::string& patient_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (patient_access_permissions[patient_id].find(caller) == 
            patient_access_permissions[patient_id].end()) {
            return std::vector<MedicalRecord>();
        }
        
        // Log access
        logAccess(patient_id, caller, "view_records", "Medical records accessed");
        
        std::vector<MedicalRecord> result;
        for (const auto& pair : medical_records) {
            if (pair.second.patient_id == patient_id) {
                result.push_back(pair.second);
            }
        }
        
        return result;
    }

    std::vector<Prescription> getPatientPrescriptions(const std::string& patient_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (patient_access_permissions[patient_id].find(caller) == 
            patient_access_permissions[patient_id].end()) {
            return std::vector<Prescription>();
        }
        
        // Log access
        logAccess(patient_id, caller, "view_prescriptions", "Prescriptions accessed");
        
        std::vector<Prescription> result;
        for (const auto& pair : prescriptions) {
            if (pair.second.patient_id == patient_id) {
                result.push_back(pair.second);
            }
        }
        
        return result;
    }

    bool revokePatientAccess(const std::string& patient_id, const std::string& healthcare_provider) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (authorized_physicians.find(caller) == authorized_physicians.end()) {
            return false;
        }
        
        patient_access_permissions[patient_id].erase(healthcare_provider);
        
        emitEvent("PatientAccessRevoked", {
            {"patient_id", patient_id},
            {"healthcare_provider", healthcare_provider},
            {"revoked_by", caller}
        });
        
        return true;
    }

    void enableEmergencyMode() {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return;
        }
        
        emergency_mode = true;
        
        emitEvent("EmergencyModeEnabled", {
            {"enabled_by", caller}
        });
    }

    void disableEmergencyMode() {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return;
        }
        
        emergency_mode = false;
        
        emitEvent("EmergencyModeDisabled", {
            {"disabled_by", caller}
        });
    }

    std::vector<AccessLog> getAccessLogs(const std::string& patient_id) {
        std::string caller = "msg.sender"; // In real implementation, get from context
        
        if (caller != owner) {
            return std::vector<AccessLog>();
        }
        
        std::vector<AccessLog> result;
        for (const auto& pair : access_logs) {
            if (pair.second.patient_id == patient_id) {
                result.push_back(pair.second);
            }
        }
        
        return result;
    }

    std::map<std::string, int> getContractStats() const {
        int total_patients = patients.size();
        int total_records = medical_records.size();
        int active_prescriptions = 0;
        int scheduled_appointments = 0;
        
        for (const auto& pair : prescriptions) {
            if (pair.second.is_active) active_prescriptions++;
        }
        
        for (const auto& pair : appointments) {
            if (pair.second.status == "scheduled") scheduled_appointments++;
        }
        
        return {
            {"total_patients", total_patients},
            {"total_records", total_records},
            {"active_prescriptions", active_prescriptions},
            {"scheduled_appointments", scheduled_appointments},
            {"authorized_physicians", authorized_physicians.size()},
            {"authorized_pharmacists", authorized_pharmacists.size()},
            {"authorized_nurses", authorized_nurses.size()}
        };
    }

private:
    long getCurrentTimestamp() const {
        return std::chrono::duration_cast<std::chrono::seconds>(
            std::chrono::system_clock::now().time_since_epoch()
        ).count();
    }

    void logAccess(const std::string& patient_id, const std::string& accessed_by,
                  const std::string& access_type, const std::string& purpose) {
        std::string log_id = "LOG_" + std::to_string(next_log_id++);
        
        AccessLog log;
        log.log_id = log_id;
        log.patient_id = patient_id;
        log.accessed_by = accessed_by;
        log.access_type = access_type;
        log.access_time = getCurrentTimestamp();
        log.purpose = purpose;
        log.is_authorized = true;
        
        access_logs[log_id] = log;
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
void testHealthcareCreation() {
    HealthcareContract contract;
    bool success = contract.initialize("0xowner");
    assert(success);
    std::cout << "Healthcare contract created successfully" << std::endl;
}

void testPatientRegistration() {
    HealthcareContract contract;
    contract.initialize("0xowner");
    
    std::string patient_id = contract.registerPatient(
        "John Doe",
        "1990-01-01",
        "male",
        "O+",
        "Jane Doe - 555-1234"
    );
    
    assert(!patient_id.empty());
    std::cout << "Patient registered with ID: " << patient_id << std::endl;
}

void testMedicalRecord() {
    HealthcareContract contract;
    contract.initialize("0xowner");
    
    std::string patient_id = contract.registerPatient(
        "Jane Smith",
        "1985-05-15",
        "female",
        "A+",
        "Bob Smith - 555-5678"
    );
    
    std::string record_id = contract.createMedicalRecord(
        patient_id,
        "Common cold",
        "Rest and fluids",
        "Patient reports mild symptoms",
        "Cough, runny nose",
        "Temp: 98.6F, BP: 120/80",
        "routine",
        false
    );
    
    assert(!record_id.empty());
    std::cout << "Medical record created with ID: " << record_id << std::endl;
}

int main() {
    testHealthcareCreation();
    testPatientRegistration();
    testMedicalRecord();
    return 0;
}
