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
    SellToCustomer(usize),
    DeliverToCustomer(usize)    // Customer ID
}



// Commercial CONSTS ------------------------------------------------------
// COMPONENT/PRODUCT PRICES
pub const PRODUCT_PRICE: isize = 4000;
pub const FIRST_ORDER_MINIMUM_PRODUCTS: usize = 1; 
pub const FIRST_ORDER_MAXIMUM_PRODUCTS: usize = 3; 
pub const FIRST_ORDER_MINIMUM_DEADLINE: usize = 6; 
pub const FIRST_ORDER_MAXIMUM_DEADLINE: usize = 12; 
pub const MINIMUM_PRODUCTS_PER_ORDER: usize = 1;
pub const MAXIMUM_PRODUCTS_PER_ORDER: usize = 10;
pub const MINIMUM_DEADLINE_PER_ORDER: usize = 6;
pub const MAXIMUM_DEADLINE_PER_ORDER: usize = 24;



// API ------------------------------------------------------
impl Commercial {
    pub fn prospect(&self, id: usize) -> Customer {
        Customer::new(id)
    }

    pub fn sell(&self, customer: &Customer, start_time: usize) {
        let mut quantity = 0;
        let mut deadline = 0;
        if *customer.is_first_order.borrow(){
            quantity = rand::thread_rng().gen_range(FIRST_ORDER_MINIMUM_PRODUCTS..FIRST_ORDER_MAXIMUM_PRODUCTS);
            deadline = rand::thread_rng().gen_range(FIRST_ORDER_MINIMUM_DEADLINE..FIRST_ORDER_MAXIMUM_DEADLINE);
        }
        else{
            quantity = rand::thread_rng().gen_range(MINIMUM_PRODUCTS_PER_ORDER..MAXIMUM_PRODUCTS_PER_ORDER+1);
            deadline = rand::thread_rng().gen_range(MINIMUM_DEADLINE_PER_ORDER..MAXIMUM_DEADLINE_PER_ORDER+1);
        }
        let commande = Order {
            quantity: quantity,
            start_time: start_time,
            deadline: deadline,
            price: PRODUCT_PRICE as usize * quantity,
        };
        *customer.no_order_since.borrow_mut() = 0;
        customer.set_order(commande);
    }

    pub fn deliver(&self, customer: &Customer, products: usize, time:usize) -> Result<isize,String>{
        if let Some(order) = customer.get_order_copy() {
            if time > order.start_time + order.deadline {
                // return Err("Deadline exceeded".to_string());
                *customer.deadline_exceeded_counter.borrow_mut() += 1;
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