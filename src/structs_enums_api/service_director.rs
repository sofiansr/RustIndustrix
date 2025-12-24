use crate::structs_enums_api::worker::*;



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ServiceDirector {
    pub status: ServiceDirectorStatus,
    pub busy_for: usize,
    pub services: Vec<JobService>,
}

#[derive(Debug, Clone)]
pub enum ServiceDirectorStatus{
    Free,
    // ...
}



// API ------------------------------------------------------
#[allow(dead_code)]
impl ServiceDirector {
    pub fn add_service(&mut self, service: JobService) {
        self.services.push(service);
    }
    pub fn show_services(&self) {
        for element in &self.services {
            println!("{}", element);
        }
    }
}