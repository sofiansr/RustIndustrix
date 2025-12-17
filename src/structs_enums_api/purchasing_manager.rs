use crate::structs_enums_api::supplier::*;



#[derive(Debug, Clone)]
pub struct PurchasingManager {
    pub status: PurchasingManagerStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub enum PurchasingManagerStatus{
    Free,
    ProspectSupplier,
    BuyComponents(usize),
}



// PurchasingManager CONSTS ------------------------------------------------------
// COMPONENT/PRODUCT PRICES
pub const COMPONENT_PRICE: isize = 70;



// API ------------------------------------------------------
impl PurchasingManager {
    pub fn prospect(&self) -> Supplier {
        // 10 components per call, but you can call infinitely
        // for eg, you can call 5 and get 5
        // assuming that a supplier spawns with components already at maximum capacity (10):
        Supplier {
            quantity_available: SUPPLIER_MAX_COMPONENT,
            status:SupplierStatus::Free
        }
    }
    pub fn buy(&self, quantity_wanted : usize, supplier: &mut Supplier) -> Result<usize, String>{ //Component
        // buy ONLY what we need (max 10)
        let mut quantity = quantity_wanted;
        if quantity_wanted > SUPPLIER_MAX_COMPONENT {
            quantity = SUPPLIER_MAX_COMPONENT;
        }
        if supplier.quantity_available < quantity {
            return Err("No enough components for this supplier".to_string());
        }
        if std::mem::discriminant(&supplier.status) != std::mem::discriminant(&SupplierStatus::OutOfStock(0)){
            supplier.quantity_available = 0;
            supplier.status = SupplierStatus::OutOfStock(2);
            return Ok(quantity);
        }
        Err("Supplier is out of stock".to_string())
    }
}