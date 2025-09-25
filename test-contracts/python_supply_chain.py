# Python Supply Chain Tracking Contract - A comprehensive supply chain system
# This contract demonstrates:
# - Product tracking
# - Quality control
# - Certification management
# - Event emission
# - Access control

import time
import json
import hashlib
from typing import Dict, List, Optional, Set
from enum import Enum

class ProductStatus(Enum):
    CREATED = "created"
    IN_TRANSIT = "in_transit"
    AT_WAREHOUSE = "at_warehouse"
    DELIVERED = "delivered"
    RECALLED = "recalled"
    DESTROYED = "destroyed"

class QualityGrade(Enum):
    EXCELLENT = "excellent"
    GOOD = "good"
    FAIR = "fair"
    POOR = "poor"
    REJECTED = "rejected"

class CertificationType(Enum):
    ORGANIC = "organic"
    FAIR_TRADE = "fair_trade"
    SUSTAINABLE = "sustainable"
    QUALITY_ASSURED = "quality_assured"
    SAFETY_CERTIFIED = "safety_certified"

class Product:
    def __init__(self, product_id: str, name: str, description: str, 
                 manufacturer: str, batch_number: str, created_at: int):
        self.product_id = product_id
        self.name = name
        self.description = description
        self.manufacturer = manufacturer
        self.batch_number = batch_number
        self.status = ProductStatus.CREATED
        self.created_at = created_at
        self.current_location = ""
        self.quality_grade = None
        self.certifications = set()
        self.tracking_history = []
        self.recall_reason = ""
        self.destroyed_at = None

class TrackingEvent:
    def __init__(self, event_id: str, product_id: str, event_type: str, 
                 location: str, timestamp: int, actor: str, details: str):
        self.event_id = event_id
        self.product_id = product_id
        self.event_type = event_type
        self.location = location
        self.timestamp = timestamp
        self.actor = actor
        self.details = details

class QualityInspection:
    def __init__(self, inspection_id: str, product_id: str, inspector: str, 
                 grade: QualityGrade, notes: str, timestamp: int):
        self.inspection_id = inspection_id
        self.product_id = product_id
        self.inspector = inspector
        self.grade = grade
        self.notes = notes
        self.timestamp = timestamp

class Certification:
    def __init__(self, cert_id: str, product_id: str, cert_type: CertificationType, 
                 issuer: str, issued_at: int, expires_at: int, verified: bool):
        self.cert_id = cert_id
        self.product_id = product_id
        self.cert_type = cert_type
        self.issuer = issuer
        self.issued_at = issued_at
        self.expires_at = expires_at
        self.verified = verified

class SupplyChainContract:
    def __init__(self):
        self.owner = ""
        self.products = {}
        self.tracking_events = {}
        self.quality_inspections = {}
        self.certifications = {}
        self.authorized_actors = set()
        self.next_product_id = 1
        self.next_event_id = 1
        self.next_inspection_id = 1
        self.next_cert_id = 1
        
    def initialize(self, owner: str) -> bool:
        """Initialize the supply chain contract"""
        if self.owner != "":
            return False
            
        self.owner = owner
        self.authorized_actors.add(owner)
        
        self.emit_event("SupplyChainInitialized", {
            "owner": owner,
            "timestamp": int(time.time())
        })
        
        return True
    
    def add_authorized_actor(self, actor: str) -> bool:
        """Add an authorized actor (owner only)"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller != self.owner:
            return False
            
        self.authorized_actors.add(actor)
        
        self.emit_event("ActorAuthorized", {
            "actor": actor,
            "authorized_by": caller
        })
        
        return True
    
    def remove_authorized_actor(self, actor: str) -> bool:
        """Remove an authorized actor (owner only)"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller != self.owner:
            return False
            
        if actor == self.owner:
            return False  # Cannot remove owner
            
        self.authorized_actors.discard(actor)
        
        self.emit_event("ActorDeauthorized", {
            "actor": actor,
            "deauthorized_by": caller
        })
        
        return True
    
    def create_product(self, name: str, description: str, manufacturer: str, 
                      batch_number: str) -> Optional[str]:
        """Create a new product"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller not in self.authorized_actors:
            return None
            
        product_id = f"PRD_{self.next_product_id:06d}"
        self.next_product_id += 1
        
        product = Product(
            product_id=product_id,
            name=name,
            description=description,
            manufacturer=manufacturer,
            batch_number=batch_number,
            created_at=int(time.time())
        )
        
        self.products[product_id] = product
        
        # Create initial tracking event
        self._add_tracking_event(
            product_id, "created", manufacturer, caller, 
            f"Product {name} created in batch {batch_number}"
        )
        
        self.emit_event("ProductCreated", {
            "product_id": product_id,
            "name": name,
            "manufacturer": manufacturer,
            "batch_number": batch_number,
            "created_by": caller
        })
        
        return product_id
    
    def update_product_location(self, product_id: str, new_location: str, 
                              details: str) -> bool:
        """Update product location"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller not in self.authorized_actors:
            return False
            
        if product_id not in self.products:
            return False
            
        product = self.products[product_id]
        old_location = product.current_location
        product.current_location = new_location
        
        # Determine status based on location
        if "warehouse" in new_location.lower():
            product.status = ProductStatus.AT_WAREHOUSE
        elif "transit" in new_location.lower() or "shipping" in new_location.lower():
            product.status = ProductStatus.IN_TRANSIT
        elif "delivered" in new_location.lower():
            product.status = ProductStatus.DELIVERED
        
        self._add_tracking_event(
            product_id, "location_updated", new_location, caller,
            f"Location changed from {old_location} to {new_location}. {details}"
        )
        
        self.emit_event("LocationUpdated", {
            "product_id": product_id,
            "old_location": old_location,
            "new_location": new_location,
            "updated_by": caller,
            "details": details
        })
        
        return True
    
    def conduct_quality_inspection(self, product_id: str, grade: QualityGrade, 
                                 notes: str) -> Optional[str]:
        """Conduct quality inspection"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller not in self.authorized_actors:
            return None
            
        if product_id not in self.products:
            return None
            
        inspection_id = f"INS_{self.next_inspection_id:06d}"
        self.next_inspection_id += 1
        
        inspection = QualityInspection(
            inspection_id=inspection_id,
            product_id=product_id,
            inspector=caller,
            grade=grade,
            notes=notes,
            timestamp=int(time.time())
        )
        
        self.quality_inspections[inspection_id] = inspection
        
        # Update product quality grade
        product = self.products[product_id]
        product.quality_grade = grade
        
        # If quality is poor or rejected, mark for recall
        if grade in [QualityGrade.POOR, QualityGrade.REJECTED]:
            product.status = ProductStatus.RECALLED
            product.recall_reason = f"Quality inspection failed: {grade.value}"
        
        self._add_tracking_event(
            product_id, "quality_inspection", product.current_location, caller,
            f"Quality inspection completed. Grade: {grade.value}. Notes: {notes}"
        )
        
        self.emit_event("QualityInspectionCompleted", {
            "inspection_id": inspection_id,
            "product_id": product_id,
            "inspector": caller,
            "grade": grade.value,
            "notes": notes
        })
        
        return inspection_id
    
    def issue_certification(self, product_id: str, cert_type: CertificationType, 
                           issuer: str, expires_days: int) -> Optional[str]:
        """Issue a certification for a product"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller not in self.authorized_actors:
            return None
            
        if product_id not in self.products:
            return None
            
        cert_id = f"CERT_{self.next_cert_id:06d}"
        self.next_cert_id += 1
        
        issued_at = int(time.time())
        expires_at = issued_at + (expires_days * 24 * 3600)
        
        certification = Certification(
            cert_id=cert_id,
            product_id=product_id,
            cert_type=cert_type,
            issuer=issuer,
            issued_at=issued_at,
            expires_at=expires_at,
            verified=True
        )
        
        self.certifications[cert_id] = certification
        
        # Add certification to product
        product = self.products[product_id]
        product.certifications.add(cert_type)
        
        self._add_tracking_event(
            product_id, "certification_issued", product.current_location, caller,
            f"Certification {cert_type.value} issued by {issuer}"
        )
        
        self.emit_event("CertificationIssued", {
            "cert_id": cert_id,
            "product_id": product_id,
            "cert_type": cert_type.value,
            "issuer": issuer,
            "issued_by": caller,
            "expires_at": expires_at
        })
        
        return cert_id
    
    def recall_product(self, product_id: str, reason: str) -> bool:
        """Recall a product"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller not in self.authorized_actors:
            return False
            
        if product_id not in self.products:
            return False
            
        product = self.products[product_id]
        product.status = ProductStatus.RECALLED
        product.recall_reason = reason
        
        self._add_tracking_event(
            product_id, "recalled", product.current_location, caller,
            f"Product recalled. Reason: {reason}"
        )
        
        self.emit_event("ProductRecalled", {
            "product_id": product_id,
            "reason": reason,
            "recalled_by": caller,
            "current_location": product.current_location
        })
        
        return True
    
    def destroy_product(self, product_id: str, reason: str) -> bool:
        """Destroy a product"""
        caller = "msg.sender"  # In real implementation, get from context
        
        if caller not in self.authorized_actors:
            return False
            
        if product_id not in self.products:
            return False
            
        product = self.products[product_id]
        product.status = ProductStatus.DESTROYED
        product.destroyed_at = int(time.time())
        
        self._add_tracking_event(
            product_id, "destroyed", product.current_location, caller,
            f"Product destroyed. Reason: {reason}"
        )
        
        self.emit_event("ProductDestroyed", {
            "product_id": product_id,
            "reason": reason,
            "destroyed_by": caller,
            "destroyed_at": product.destroyed_at
        })
        
        return True
    
    def get_product_history(self, product_id: str) -> List[TrackingEvent]:
        """Get tracking history for a product"""
        return [event for event in self.tracking_events.values() 
                if event.product_id == product_id]
    
    def get_product_certifications(self, product_id: str) -> List[Certification]:
        """Get certifications for a product"""
        return [cert for cert in self.certifications.values() 
                if cert.product_id == product_id]
    
    def verify_certification(self, cert_id: str) -> bool:
        """Verify if a certification is valid"""
        if cert_id not in self.certifications:
            return False
            
        cert = self.certifications[cert_id]
        current_time = int(time.time())
        
        return cert.verified and cert.expires_at > current_time
    
    def get_products_by_manufacturer(self, manufacturer: str) -> List[Product]:
        """Get products by manufacturer"""
        return [product for product in self.products.values() 
                if product.manufacturer == manufacturer]
    
    def get_products_by_status(self, status: ProductStatus) -> List[Product]:
        """Get products by status"""
        return [product for product in self.products.values() 
                if product.status == status]
    
    def get_contract_stats(self) -> Dict:
        """Get contract statistics"""
        total_products = len(self.products)
        active_products = sum(1 for p in self.products.values() 
                            if p.status not in [ProductStatus.DESTROYED, ProductStatus.RECALLED])
        recalled_products = sum(1 for p in self.products.values() 
                              if p.status == ProductStatus.RECALLED)
        
        return {
            "total_products": total_products,
            "active_products": active_products,
            "recalled_products": recalled_products,
            "total_tracking_events": len(self.tracking_events),
            "total_inspections": len(self.quality_inspections),
            "total_certifications": len(self.certifications),
            "authorized_actors": len(self.authorized_actors)
        }
    
    def _add_tracking_event(self, product_id: str, event_type: str, 
                          location: str, actor: str, details: str):
        """Add a tracking event"""
        event_id = f"EVT_{self.next_event_id:06d}"
        self.next_event_id += 1
        
        event = TrackingEvent(
            event_id=event_id,
            product_id=product_id,
            event_type=event_type,
            location=location,
            timestamp=int(time.time()),
            actor=actor,
            details=details
        )
        
        self.tracking_events[event_id] = event
        
        # Add to product tracking history
        product = self.products[product_id]
        product.tracking_history.append(event_id)
    
    def emit_event(self, event_type: str, data: Dict):
        """Emit an event"""
        print(f"Event: {event_type} - {json.dumps(data)}")

# Test functions
def test_supply_chain_creation():
    """Test supply chain contract creation"""
    supply_chain = SupplyChainContract()
    success = supply_chain.initialize("0xowner")
    assert success, "Failed to initialize supply chain contract"
    print("Supply chain contract created successfully")

def test_product_creation():
    """Test product creation"""
    supply_chain = SupplyChainContract()
    supply_chain.initialize("0xowner")
    
    product_id = supply_chain.create_product(
        "Organic Coffee Beans", 
        "Premium organic coffee beans from Colombia",
        "Colombia Coffee Co.",
        "BATCH_001"
    )
    assert product_id is not None, "Failed to create product"
    print(f"Product created with ID: {product_id}")

def test_quality_inspection():
    """Test quality inspection"""
    supply_chain = SupplyChainContract()
    supply_chain.initialize("0xowner")
    product_id = supply_chain.create_product("Test Product", "Description", "Manufacturer", "BATCH_001")
    
    inspection_id = supply_chain.conduct_quality_inspection(
        product_id, QualityGrade.EXCELLENT, "High quality product"
    )
    assert inspection_id is not None, "Failed to conduct quality inspection"
    print(f"Quality inspection completed with ID: {inspection_id}")

if __name__ == "__main__":
    test_supply_chain_creation()
    test_product_creation()
    test_quality_inspection()
