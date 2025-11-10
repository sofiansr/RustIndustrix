use std::fmt;



#[derive(Debug, Clone)]
pub struct Supplier{
    pub quantity_available: usize,
    // is_busy: bool
    // or state: state
    // busy_months_left: u32,
    // ça mais pour tous les métiers en fait
    // peut etre mettre aussi l'action en cours en attribut de chaque structure
    // donc bientot plus de structure unitaire
}



// Supplier CONSTS ------------------------------------------------------
pub const SUPPLIER_MAX_COMPONENT: usize = 10;



// API ------------------------------------------------------
impl Supplier{
    pub fn new(quantity_available: usize) -> Supplier{
        Supplier{
            quantity_available
        }
    }
    pub fn update_quantity(&mut self, quantity: usize){
        self.quantity_available += quantity;
    }
    pub fn show(&self){
        println!("{}", &self);
    }
}



// Display ------------------------------------------------------
impl fmt::Display for Supplier{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ce fournisseur possède {} composant(s)", self.quantity_available)
    }
}