use crate::structs_enums_api::building::*;
use std::{cell::RefCell, rc::Rc, sync::{Arc, RwLock}};



#[derive(Debug, Clone)]
pub struct LogisticsAgent {
    pub status: LogisticsAgentStatus,
    pub busy_for: usize,
    pub storage: Option<Arc<RwLock<Storage>>>,
}

#[allow(dead_code)]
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
    pub fn _store(&self, components: usize, products: usize) -> Result<(), String> {
        let total = components + PRODUCT_SIZE*products;
        match &self.storage {
            Some(storage) => {
                if storage.read().unwrap().storage_left<total 
                    || storage.read().unwrap().components + components > STORAGE_MAXIMUM_SPACE
                 || storage.read().unwrap().products + products > STORAGE_MAXIMUM_SPACE{
                    return Err("Not enough space".to_string());
                }
                storage.write().unwrap().components += components;
                storage.write().unwrap().products += products;
                storage.write().unwrap().storage_left -= total;
                Ok(())
            }
            None => {
                Err("No storage".to_string())
            }
        }
    }
    pub fn _get_components(&self, quantity: usize) -> Result<usize, String> {
        match &self.storage {
            Some(storage) => {
                let mut st_borrow = storage.write().unwrap();
                if quantity > st_borrow.components {
                    Err("Not enough components in storage".to_string())
                }
                else{
                    st_borrow.components -= quantity;
                    st_borrow.storage_left += COMPONENT_SIZE*quantity;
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
                let mut st_borrow = storage.write().unwrap();
                if quantity > st_borrow.products {
                    log::warn!("{}", "Not enough products in storage");
                    Err("Not enough products in storage".to_string())
                }
                else{
                    st_borrow.products -= quantity;
                    st_borrow.storage_left += PRODUCT_SIZE * quantity;
                    Ok(quantity)
                }
            }
            None => {
                log::warn!("{}", "No storage");
                Err("No storage".to_string())
            }
        }
    }
}