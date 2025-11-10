use crate::structs_enums_api::supplier::*;



#[derive(Debug, Clone)]
pub struct PurchasingManager{
    pub is_busy: bool,
    pub busy_for: usize,
}



// PurchasingManager CONSTS ------------------------------------------------------
// COMPONENT/PRODUCT PRICES
pub const COMPONENT_PRICE: isize = 70;



// API ------------------------------------------------------
impl PurchasingManager{
    pub fn prospect(&self) -> Supplier{
        // 10 components per call, but you can call infinitely
        // for eg, you can call 5 and get 5
        // assuming that a supplier spawns with components already at maximum capacity (10):
        Supplier{
            quantity_available: SUPPLIER_MAX_COMPONENT,
        }
    }
    pub fn buy(&self, quantity_wanted : usize, supplier: &mut Supplier, money: &mut isize) -> usize{ //Component
        // buy ONLY what we need (max 10)
        let mut quantity = quantity_wanted;
        if quantity_wanted >SUPPLIER_MAX_COMPONENT{
            quantity = SUPPLIER_MAX_COMPONENT;
        }
        supplier.quantity_available = quantity;
        *money -= COMPONENT_PRICE;
        quantity
    }
}