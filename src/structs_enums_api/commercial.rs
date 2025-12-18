use rand::Rng;
use crate::structs_enums_api::customer::*;



#[derive(Debug, Clone)]
pub struct Commercial {
    pub status: CommercialStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub enum CommercialStatus{
    Free,
    ProspectCustomer,
    SellToCustomer,
    DeliverToCustomer
}



// Commercial CONSTS ------------------------------------------------------
// COMPONENT/PRODUCT PRICES
pub const PRODUCT_PRICE: isize = 4000;
pub const MINIMUM_PRODUCT_ORDER: usize = 1;
pub const MAXIMUM_PRODUCT_ORDER: usize = 10+1;
pub const MINIMUM_DEADLINE_ORDER: usize = 6;
pub const MAXIMUM_DEALINE_ORDER: usize = 24+1;



// API ------------------------------------------------------
impl Commercial {
    pub fn prospect(&self) -> Customer {
        Customer::new(1)
    }

    pub fn sell(&self, customer: &Customer, start_time: usize) {
        let quantity = rand::thread_rng().gen_range(MINIMUM_PRODUCT_ORDER..MAXIMUM_PRODUCT_ORDER);
        let deadline = rand::thread_rng().gen_range(MINIMUM_DEADLINE_ORDER..MAXIMUM_DEALINE_ORDER);
        let commande = Order {
            quantity: quantity,
            start_time: start_time,
            deadline: deadline,
            price: PRODUCT_PRICE as usize * quantity,
        };

        customer.set_order(commande);
    }

    pub fn deliver(&self, customer: &Customer, products: usize, time:usize) -> Result<isize,String>{
        if let Some(order) = customer.get_order_copy() {
            if time > time + order.deadline {
                return Err("Deadline exceeded".to_string());
            }
            if products < order.quantity{
                return Err(format!("Not enough products (expected {}, found {})", order.quantity, products).to_string());
            }
            let money = order.price;
            customer.clear_order();
            Ok(money as isize)
        }
        else{
            return Err("No order".to_string());
        }
    }
}