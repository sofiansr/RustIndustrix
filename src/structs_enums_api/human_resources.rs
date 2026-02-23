use core::fmt;
use std::{cell::RefCell, sync::RwLock};
use crate::structs_enums_api::worker::*;




#[derive(Debug, Clone)]
pub struct HumanResources {
    pub status: HumanResourcesStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub enum HumanResourcesStatus{
    Free,
    ProspectProfiles(Vec<Job>),
    HireProfile(Job, Option<Job>, Option<JobService>)
    // Second arg is used if a TeamManager is hired, to store the Job that they'll manage
    // Third arg is used if a ServiceDirector is hired, to store the JobService that they'll manage
}

// #[derive(Debug, Clone)]
#[derive(Debug)]
pub struct Profile {
    pub potential_job: Job,
    pub not_hired_since_months: usize,
    pub hired_in_progress: RwLock<bool>,
}



// HumanResources CONSTS ------------------------------------------------------
pub const HUMAN_RESOURCES_MAX_PROFILES: usize = 3;



// API ------------------------------------------------------
impl HumanResources {
    /// fn prospect(job)
    /// not none but a jobtype (commercial, etc...)
    /// not necessarily the same jobtypes (3 different jobtype for example)
    pub fn prospect_new(&self, profiles: Vec<Job>) -> Result<Vec<Profile>, String> {
        if profiles.len() > HUMAN_RESOURCES_MAX_PROFILES || profiles.is_empty() {
            return Err("too much or not enough profiles".to_string());
        }
        let mut lst: Vec<Profile> = Vec::new();
        for element in profiles {
            lst.push(Profile{potential_job: element, not_hired_since_months:0, hired_in_progress:RwLock::new(false)});        
        }
        Ok(lst)
    }

    #[cfg(false)]
    pub fn hire(&self, profile: &Profile, buildings: &Vec<Building>) -> Result<Worker, String> {
        for building in buildings {
            match profile.potential_job {
                WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_)
                | WorkerEnum::QualityManager(_) | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) 
                | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => {
                    // Directors and Executives
                    match building.category {
                        BuildingCategory::Office => {
                            // Ok
                            if !building.is_furnished {
                                continue;
                            }
                            let mut total_directors_space = 0;
                            let mut total_executive_space = 0;
                            for worker in &building.workers{
                                match worker.borrow().category{
                                    JobCategory::Director => total_directors_space += OFFICE_SPACE_PER_WORKER,
                                    JobCategory::Executive => total_executive_space +=OPENSPACE_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            match profile.potential_job{
                                WorkerEnum::ServiceDirector(_) => {
                                    if total_directors_space+OFFICE_SPACE_PER_WORKER > 120{
                                        continue;
                                    }
                                }
                                _ => {
                                    if total_executive_space + OPENSPACE_SPACE_PER_WORKER > 200 {
                                        continue;
                                    }
                                }
                            }
                            // if still no errors once arrived here, it's a adeaquate office
                            // element.workers.push(Worker::new(456, profile.potential_job));
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ => {
                            // not ok (no adequate office available)
                            continue;
                        }
                    }
                }
                WorkerEnum::ProductionAgent(_) => {
                    match &building.category {
                        BuildingCategory::Workshop => {
                            // Ok for ProductionAgent
                            if !building.is_furnished {
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building.workers {
                                match worker.borrow().category {
                                    JobCategory::Technician => total += WORKSHOP_SPACE_PER_WORKER,
                                    _ => {}
                                }
                            }
                            if total + WORKSHOP_SPACE_PER_WORKER > 200 {
                                // no space
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ => {
                            // not ok (no adequate workshop available)
                            continue;
                        }
                    }
                }
                WorkerEnum::LogisticsAgent(_) => {
                    match &building.category {
                        BuildingCategory::Storage(_) => {
                            if !building.is_furnished {
                                // err
                                continue;
                            }
                            if building.workers.len() >= 1 {
                                // 1 LogisticsAgent per Storage
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ => {
                            // not ok (no adequate Storage available)
                            continue;
                        }
                    }
                }
            }
        }
        return Err("No suitable building available".to_string());
    }



    pub fn hire_new(&self, profile: &Job, job_managed: &Option<Job>, service_managed: &Option<JobService>) -> Result<Worker, String> {
        if job_managed.is_some() {
            return Ok(Worker::new_manager(213, job_managed.clone().unwrap()));
        }
        else if service_managed.is_some() {
            return Ok(Worker::new_director(213, service_managed.clone().unwrap()));
        }
        let result = Worker::new_new(999, profile.clone());
        match result{
            Ok(worker) => Ok(worker),
            Err(err) => Err(err)
        }
    }
}

impl fmt::Display for Job{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self{
            Job::ServiceDirector => write!(f, "ServiceDirector"),
            Job::TeamManager => write!(f, "TeamManager"),
            Job::PurchasingManager => write!(f, "PurchasingManager"),
            Job::LogisticsAgent => write!(f, "LogisticsAgent"),
            Job::ProductionAgent => write!(f, "ProductionAgent"),
            Job::QualityManager => write!(f, "QualityManager"),
            Job::HumanResources => write!(f, "HumanResources"),
            Job::OfficeManager => write!(f, "OfficeManager"),
            Job::Commercial => write!(f, "Commercial"),
            Job::MarketingManager => write!(f, "MarketingManager"),
        }
    }
}

impl PartialEq<WorkerEnum> for Job {
    fn eq(&self, other: &WorkerEnum) -> bool {
        match (self, other) {
            (Job::ServiceDirector, WorkerEnum::ServiceDirector(_)) => true,
            (Job::TeamManager, WorkerEnum::TeamManager(_)) => true,
            (Job::PurchasingManager, WorkerEnum::PurchasingManager(_)) => true,
            (Job::LogisticsAgent, WorkerEnum::LogisticsAgent(_)) => true,
            (Job::ProductionAgent, WorkerEnum::ProductionAgent(_)) => true,
            (Job::QualityManager, WorkerEnum::QualityManager(_)) => true,
            (Job::HumanResources, WorkerEnum::HumanResources(_)) => true,
            (Job::OfficeManager, WorkerEnum::OfficeManager(_)) => true,
            (Job::Commercial, WorkerEnum::Commercial(_)) => true,
            (Job::MarketingManager, WorkerEnum::MarketingManager(_)) => true,
            _ => false,
        }
    }
}

impl PartialEq<Job> for Job {
    fn eq(&self, other: &Job) -> bool {
        match (self, other) {
            (Job::ServiceDirector, Job::ServiceDirector) => true,
            (Job::TeamManager, Job::TeamManager) => true,
            (Job::PurchasingManager, Job::PurchasingManager) => true,
            (Job::LogisticsAgent, Job::LogisticsAgent) => true,
            (Job::ProductionAgent, Job::ProductionAgent) => true,
            (Job::QualityManager, Job::QualityManager) => true,
            (Job::HumanResources, Job::HumanResources) => true,
            (Job::OfficeManager, Job::OfficeManager) => true,
            (Job::Commercial, Job::Commercial) => true,
            (Job::MarketingManager, Job::MarketingManager) => true,
            _ => false,
        }
    }
}