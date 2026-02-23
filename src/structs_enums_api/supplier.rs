use std::fmt;
use std::cell::RefCell;
use std::sync::RwLock;



//#[derive(Debug, Clone)]
#[derive(Debug)]
pub struct Supplier {
    pub quantity_available: usize,
    pub status: SupplierStatus,
    pub affected: RwLock<bool>
}

#[derive(Debug, Clone, PartialEq)]
pub enum SupplierStatus{
    Free,
    OutOfStock(usize)
}



// Supplier CONSTS ------------------------------------------------------
pub const SUPPLIER_MAX_COMPONENT: usize = 10;



// API ------------------------------------------------------
impl Supplier{
    pub fn new() -> Supplier{
        Supplier{
            quantity_available: SUPPLIER_MAX_COMPONENT,
            status:SupplierStatus::Free,
            affected: RwLock::new(false)
        }
    }
    pub fn _update_quantity(&mut self, quantity: usize) {
        self.quantity_available += quantity;
    }
    pub fn _show(&self) {
        println!("{}", &self);
    }
}



// Display ------------------------------------------------------
impl fmt::Display for Supplier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "This supplier has {} component(s)", self.quantity_available)
    }
}