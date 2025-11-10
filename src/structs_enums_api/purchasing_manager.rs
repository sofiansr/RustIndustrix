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
    pub fn prospecter(&self) -> Supplier{
        // Supplier::new(????? quantity_available)
        // max 10 par shot mais infini shots
        // peut donc recevoir 5 composants
        // todo!()
        // en partant du fait qu'un fournisseur spawn avec déja des composants au max :
        Supplier{
            quantity_available: SUPPLIER_MAX_COMPONENT,
        }
    }
    pub fn buy(&self, quantity_wanted : usize, supplier: &mut Supplier, money: &mut isize) -> usize{ //Component
        //supplier.quantity_available -= 10;
        // buy QUE ce qu'on a besoin (limité a 10)
        // vec![Component{};10]
        let mut quantity = quantity_wanted;
        if quantity_wanted >SUPPLIER_MAX_COMPONENT{
            quantity = SUPPLIER_MAX_COMPONENT;
        }
        supplier.quantity_available = quantity;
        *money -= COMPONENT_PRICE;
        quantity
    }
}