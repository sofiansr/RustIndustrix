use crate::structs_enums_api::worker::*;



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TeamManager {
    pub status: TeamManagerStatus,
    pub busy_for: usize,
    pub services: Vec<JobService>,
    pub under_team: Vec<WorkerEnum>,
}

#[derive(Debug, Clone)]
pub enum TeamManagerStatus{
    Free,
    // ...
}



// API ------------------------------------------------------
#[allow(dead_code)]
impl TeamManager {
    pub fn add_service(&mut self, service: JobService) {
        self.services.push(service);
    }
    pub fn add_subteam(&mut self, under_team: WorkerEnum) {
        self.under_team.push(under_team);
    }
    pub fn show_services(&self) {
        for element in &self.services {
            println!("{}", element);
        }
    }
    pub fn show_subteam(&self) {
        for element in &self.under_team {
            println!("{}", element);
        }
    }
    pub fn show(&self) {
        self.show_services();
        self.show_subteam();
    }
}