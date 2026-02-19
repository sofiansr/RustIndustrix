use crate::structs_enums_api::worker::*;
use std::cell::RefCell;
use std::rc::Rc;



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ServiceDirector {
    pub status: ServiceDirectorStatus,      // useless
    pub busy_for: usize,                    // useless
    pub service: JobService,
    pub decisions: Vec<ServiceDirectorDecision>,
    pub managers: Vec<Rc<RefCell<Worker>>>
}

#[derive(Debug, Clone)]
pub enum ServiceDirectorStatus{
    Free,
    // ... useless
}

#[derive(Debug, Clone)]
pub struct ServiceDirectorDecision {
    pub decision: ServiceDirectorDecisionType,
    pub priority: usize,
    pub time: usize,
}

#[derive(Debug, Clone)]
pub enum ServiceDirectorDecisionType {
    None,
    ProductionIncreaseComponents(usize),
    ProductionIncreaseProducts(usize),
    CommercialIncreaseOrders(usize),
    CommercialFocusOrders,
    IncreaseStorageRessources,
    IncreaseProductionRessources,
    IncreaseJobRessources(Job)
}



// API ------------------------------------------------------
#[allow(dead_code)]
impl ServiceDirector {
    pub fn add_in_subteam(&mut self, worker: Rc<RefCell<Worker>>) {
        self.managers.push(worker);
    }    
}