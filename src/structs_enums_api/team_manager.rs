use crate::structs_enums_api::worker::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::RwLock;
use std::sync::Arc;



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TeamManager {
    pub status: TeamManagerStatus,
    pub busy_for: usize,
    pub job_managed: Job,
    pub subteam: Vec<Arc<RwLock<Worker>>>,
}

#[derive(Debug, Clone)]
pub enum TeamManagerStatus{
    Free,
    // ...
}



// API ------------------------------------------------------
impl TeamManager {
    pub fn add_in_subteam(&mut self, worker: Arc<RwLock<Worker>>) {
        self.subteam.push(worker);
    }
    pub fn _show_subteam(&self) {
        for element in &self.subteam {
            println!("{}, ", element.read().unwrap());
        }
    }
    pub fn get_pm_to_prospect_supplier(&self) {

    }
    pub fn get_pm_to_purchase_components(&self) {
        
    }
}