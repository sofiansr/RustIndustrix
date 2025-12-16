use crate::structs_enums_api::building::*;
use std::{rc::Rc, cell::RefCell};



#[derive(Debug, Clone)]
pub struct LogisticsAgent {
    pub status: LogisticsAgentStatus,
    pub busy_for: usize,
    pub storage: Option<Rc<RefCell<Storage>>>,
}

#[derive(Debug, Clone)]
pub enum LogisticsAgentStatus{
    Free,
    Store // ? (0 months) 
}



// ProductionAgent CONSTS ------------------------------------------------------
pub const COMPONENT_SIZE: usize = 1;
pub const PRODUCT_SIZE: usize = 2;



// API ------------------------------------------------------
impl LogisticsAgent {
    pub fn store(&self, components: usize, products: usize) -> Result<(), String> {
        let total = components + PRODUCT_SIZE*products;
        //println!("total={}", total);
        match &self.storage {
            Some(storage) => {
                //println!("storage_left={}", storage.borrow_mut().storage_left);
                if storage.borrow().storage_left<total 
                    || storage.borrow().components + components > STORAGE_MAXIMUM_SPACE
                 || storage.borrow().products + products > STORAGE_MAXIMUM_SPACE{
                    return Err("Not enough space".to_string());
                }
                storage.borrow_mut().components += components;
                storage.borrow_mut().products += products;
                storage.borrow_mut().storage_left -= total;
                return Ok(());
            }
            None => {
                return Err("No storage".to_string());
            }
        }
    }
    pub fn get_components(&self, quantity: usize) -> Result<usize, String> {
        match &self.storage {
            Some(storage) => {
                let mut st_borrow = storage.borrow_mut();
                if quantity > st_borrow.components {
                    Err("Not enough components in storage".to_string())
                }
                else{
                    st_borrow.components -= quantity;
                    st_borrow.storage_left += quantity;
                    Ok(quantity)
                }
            }
            None => {
                Err("No storage".to_string())
            }
        }
    }
    pub fn get_products(&self, quantity: usize) -> Result<usize, String> {
        match &self.storage {
            Some(storage) => {
                let mut st_borrow = storage.borrow_mut();
                if quantity > st_borrow.products {
                    Err("Not enough products in storage".to_string())
                }
                else{
                    st_borrow.products -= quantity;
                    st_borrow.storage_left += 2 * quantity;
                    Ok(quantity)
                }
            }
            None => {
                Err("No storage".to_string())
            }
        }
    }
}