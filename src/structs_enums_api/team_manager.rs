use crate::structs_enums_api::worker::*;
use std::cell::RefCell;
use std::rc::Rc;



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TeamManager {
    pub status: TeamManagerStatus,
    pub busy_for: usize,
    pub job_managed: Job,
    pub subteam: Vec<Rc<RefCell<Worker>>>,
}

#[derive(Debug, Clone)]
pub enum TeamManagerStatus{
    Free,
    // ...
}



// API ------------------------------------------------------
impl TeamManager {
    pub fn add_in_subteam(&mut self, worker: Rc<RefCell<Worker>>) {
        self.subteam.push(worker);
    }
    pub fn _show_subteam(&self) {
        for element in &self.subteam {
            println!("{}, ", element.borrow());
        }
    }
}