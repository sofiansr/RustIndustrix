use rand::Rng;
use crate::structs_enums_api::customer::*;
use std::sync::Arc;
use std::sync::RwLock;



#[derive(Debug, Clone)]
pub struct Commercial {
    pub status: CommercialStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone, PartialEq)]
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

    pub fn sell(&self, customer: Arc<RwLock<Customer>>, start_time: usize) -> usize {
        let (quantity, deadline) = if customer.read().unwrap().is_first_order {
            (
                rand::thread_rng().gen_range(
                    FIRST_ORDER_MINIMUM_PRODUCTS..FIRST_ORDER_MAXIMUM_PRODUCTS
                ),
                rand::thread_rng().gen_range(
                    FIRST_ORDER_MINIMUM_DEADLINE..FIRST_ORDER_MAXIMUM_DEADLINE
                ),
            )
        } else {
            (
                rand::thread_rng().gen_range(
                    MINIMUM_PRODUCTS_PER_ORDER..MAXIMUM_PRODUCTS_PER_ORDER + 1
                ),
                rand::thread_rng().gen_range(
                    MINIMUM_DEADLINE_PER_ORDER..MAXIMUM_DEADLINE_PER_ORDER + 1
                ),
            )
        };
        customer.read().unwrap().new_order(quantity, start_time, deadline, PRODUCT_PRICE as usize * quantity);
        customer.write().unwrap().no_order_since = 0;
        quantity
    }

    pub fn deliver(&self, customer: Arc<RwLock<Customer>>, products: usize, time:usize) -> Result<isize,String>{
        if let Some(order) = customer.read().unwrap().get_order_copy() {
            if time > order.start_time + order.deadline {
                // return Err("Deadline exceeded".to_string());
                customer.write().unwrap().deadline_exceeded_counter += 1;
            }
            if products < order.quantity{
                log::warn!("{}", &format!("Not enough products (expected {}, found {})", order.quantity, products).to_string());
                return Err(format!("Not enough products (expected {}, found {})", order.quantity, products).to_string());
            }
            let money = order.price;
            customer.read().unwrap().clear_order();
            Ok(money as isize)
        }
        else{
            Err("No order".to_string())
        }
    }
}