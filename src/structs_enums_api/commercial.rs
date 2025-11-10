use rand::Rng;
use crate::structs_enums_api::customer::*;



#[derive(Debug, Clone)]
pub struct Commercial{
    pub is_busy: bool,
    pub busy_for: usize,
}



// Commercial CONSTS ------------------------------------------------------
// COMPONENT/PRODUCT PRICES
pub const PRODUCT_PRICE: isize = 4000;



// API ------------------------------------------------------
impl Commercial{
    pub fn prospecter(&self)->Customer{
        Customer::new(1)
    }
    pub fn vendre(&self, customer: &mut Customer, start_time: usize){
        let quantity= rand::thread_rng().gen_range(1..11);
        let deadline = rand::thread_rng().gen_range(6..25);
        let commande = Order{
            quantity: quantity,
            start_time: start_time,
            deadline: deadline,
            price: PRODUCT_PRICE as usize*quantity,
        };
        customer.order = Some(commande);
    }
    pub fn livrer(&self, customer: &mut Customer, products: usize, time:usize) -> Result<isize,String>{
        // todo!()
        /*
        let order = customer.order;
        let money = order.price // already calculated
        */
        // mem::drop(customer.order)
        // ou mem::drop(customer)
        if let Some(order) = &customer.order{
            if time>time+order.deadline{
                return Err("Deadline exceeded".to_string());
            }
            if products < order.quantity{
                return Err("Not enough products".to_string());
            }
            let money = order.price;
            customer.order = None;  // fix the line under
            //mem::drop(customer);    // useless : "calls to `std::mem::drop` with a reference instead of an owned value does nothing"
            Ok(money as isize)
        }
        else{
            return Err("No order".to_string());
        }
        /*
        if time> time+customer.order.deadline{
            return Err("Deadline exceeded".to_string());
        }
        let money = customer.order.price;
        mem::drop(customer);
        Ok(money)
        */
    }
}