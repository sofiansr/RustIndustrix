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



// API ------------------------------------------------------
impl Commercial {
    pub fn prospect(&self) -> Customer {
        Customer::new(1)
    }

    pub fn sell(&self, customer: &Customer, start_time: usize) {
        let quantity = rand::thread_rng().gen_range(1..11);
        let deadline = rand::thread_rng().gen_range(6..25);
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