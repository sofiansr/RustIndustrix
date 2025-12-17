use std::fmt;



#[derive(Debug, Clone)]
pub struct Supplier {
    pub quantity_available: usize,
    pub status: SupplierStatus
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
    pub fn new(quantity_available: usize) -> Supplier{
        Supplier{
            quantity_available,
            status:SupplierStatus::Free
        }
    }
    pub fn update_quantity(&mut self, quantity: usize) {
        self.quantity_available += quantity;
    }
    pub fn show(&self) {
        println!("{}", &self);
    }
}



// Display ------------------------------------------------------
impl fmt::Display for Supplier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "This supplier has {} component(s)", self.quantity_available)
    }
}