use std::fmt;
use crate::structs_enums_api::{
    service_director::*,
    team_manager::*,
    purchasing_manager::*,
    logistics_agent::*,
    production_agent::*,
    quality_manager::*,
    human_resources::*,
    office_manager::*,
    commercial::*,
    marketing_manager::*,

    customer::*,
};



#[derive(Debug, Clone)]
pub struct Worker{
    pub job: WorkerEnum,
    pub category: JobCategory,
    pub id: usize,
    pub salary: f32,
}

#[derive(Debug, Clone)]
pub enum WorkerEnum{
    ServiceDirector(ServiceDirector),
    TeamManager(TeamManager),
    PurchasingManager(PurchasingManager),
    LogisticsAgent(LogisticsAgent),
    ProductionAgent(ProductionAgent),
    QualityManager(QualityManager),
    HumanResources(HumanResources),
    OfficeManager(OfficeManager),
    Commercial(Commercial),
    MarketingManager(MarketingManager),
}

#[derive(Debug, Clone)]
pub enum JobService{
    Versatile,
    Operations,
    General,
    Commercial,
}

#[derive(Debug, Clone)]
pub enum JobCategory{
    Director,
    Executive,
    Technician,
}



// Worker CONSTS ------------------------------------------------------
// SALARY
pub const SERVICE_DIRECTOR_SALARY: f32 = 300.0;
pub const TEAM_MANAGER_SALARY: f32 = 200.0;
pub const PURCHASING_MANAGER_SALARY: f32 = 200.0;
pub const LOGISTICS_AGENT_SALARY: f32 = 100.0;
pub const PRODUCTION_AGENT_SALARY: f32 = 100.0;
pub const QUALITY_MANAGER_SALARY: f32 = 200.0;
pub const HUMAN_RESOURCES_SALARY: f32 = 200.0;
pub const OFFICE_MANAGER_SALARY: f32 = 200.0;
pub const COMMERCIAL_SALARY: f32 = 20.0;
pub const MARKETING_MANAGER_SALARY: f32 = 200.0;

// TIME ACTIONS
pub const COMMERCIAL_PROSPECT_TIME: usize = 1;
pub const COMMERCIAL_SELL_TIME: usize = 1;
pub const COMMERCIAL_DELIVER_TIME: usize = 1;
pub const MARKETING_MANAGER_PROSPECT_TIME: usize = 1;
pub const MARKETING_MANAGER_BUY_TIME: usize = 2;
pub const LOGISTICS_AGENT_STORE_TIME: usize = 0;
pub const PRODUCTION_AGENT_PRODUCE_TIME: usize = 3;
pub const OFFICE_MANAGER_RENT_TIME: usize = 6;
pub const OFFICE_MANAGER_FURNISH_TIME: usize = 1;
pub const HUMAN_RESOURCES_PROSPECT_TIME: usize = 1;
pub const HUMAN_RESOURCES_HIRE_TIME: usize = 3;



// API ------------------------------------------------------
impl Worker{
    pub fn new(id:usize, metier: WorkerEnum) -> Worker{
        /*
        Worker{
            id,
            salary,
            job: metier,
        }*/
        let salalary = match metier{
            WorkerEnum::ServiceDirector(_) => SERVICE_DIRECTOR_SALARY,
            WorkerEnum::TeamManager(_) => TEAM_MANAGER_SALARY,
            WorkerEnum::PurchasingManager(_) => PURCHASING_MANAGER_SALARY,
            WorkerEnum::LogisticsAgent(_) => LOGISTICS_AGENT_SALARY,
            WorkerEnum::ProductionAgent(_) => PRODUCTION_AGENT_SALARY,
            WorkerEnum::QualityManager(_) => QUALITY_MANAGER_SALARY,
            WorkerEnum::HumanResources(_) => HUMAN_RESOURCES_SALARY,
            WorkerEnum::OfficeManager(_) => OFFICE_MANAGER_SALARY,
            WorkerEnum::Commercial(_) => COMMERCIAL_SALARY,
            WorkerEnum::MarketingManager(_) => MARKETING_MANAGER_SALARY,
        };
        let categorry = match metier{
            WorkerEnum::ServiceDirector(_) => JobCategory::Director,
            WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_) | WorkerEnum::QualityManager(_)
            | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => JobCategory::Executive,
            WorkerEnum::LogisticsAgent(_) | WorkerEnum::ProductionAgent(_) => JobCategory::Technician,
        };
        Worker{
            job: metier,
            category: categorry,
            id,
            salary: salalary,         
        }
    }
    pub fn new_director(id:usize, services:Vec<JobService>) -> Worker{
        let tmp = ServiceDirector{services, is_busy: false, busy_for: 0};
        let tmp2 = WorkerEnum::ServiceDirector(tmp);
        Worker{
            job: tmp2,            
            category: JobCategory::Director,
            id,
            salary: SERVICE_DIRECTOR_SALARY,            
        }
    }
    pub fn new_manager(id:usize, services:Vec<JobService>, under_team:Vec<WorkerEnum>) -> Worker{
        let tmp = TeamManager{services, under_team, is_busy: false, busy_for: 0};
        let tmp2 = WorkerEnum::TeamManager(tmp);
        Worker{
            job: tmp2,            
            category: JobCategory::Executive,
            id,
            salary: TEAM_MANAGER_SALARY,            
        }
    }
    pub fn show(self){
        println!("{}", self);
    }
    pub fn prospecter(&self) -> Customer{ 
        //1
        self.job.prospecter().unwrap()
    }
}

impl WorkerEnum{
    pub fn prospecter(&self) -> Result<Customer,()>{
        // 2
        match self{
            WorkerEnum::Commercial(c) => Ok(c.prospecter()),
            _ => Err(())
        }
    }
}



// Display ------------------------------------------------------
impl fmt::Display for JobService{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            JobService::Versatile => write!(f, "Versatile"),
            JobService::Operations => write!(f, "Operations"),
            JobService::General => write!(f, "General"),
            JobService::Commercial => write!(f, "Commercial"),
        }
    }
}

impl fmt::Display for JobCategory{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            JobCategory::Director => write!(f, "Director"),
            JobCategory::Executive => write!(f, "Executive"),
            JobCategory::Technician => write!(f, "Technician"),            
        }
    }
}

impl fmt::Display for WorkerEnum{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            WorkerEnum::ServiceDirector(_) => write!(f, "ServiceDirector"),
            WorkerEnum::TeamManager(_) => write!(f, "TeamManager"),
            WorkerEnum::PurchasingManager(_) => write!(f, "PurchasingManager"),
            WorkerEnum::LogisticsAgent(_) => write!(f, "LogisticsAgent"),
            WorkerEnum::ProductionAgent(_) => write!(f, "ProductionAgent"),
            WorkerEnum::QualityManager(_) => write!(f, "QualityManager"),
            WorkerEnum::HumanResources(_) => write!(f, "HumanResources"),
            WorkerEnum::OfficeManager(_) => write!(f, "OfficeManager"),
            WorkerEnum::Commercial(_) => write!(f, "Commercial"),
            WorkerEnum::MarketingManager(_) => write!(f, "MarketingManager"),
        }
    }
}

impl fmt::Display for Worker{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (is_busy, busy_for) = match &self.job{
            WorkerEnum::ServiceDirector(data) => (data.is_busy, data.busy_for),
            WorkerEnum::TeamManager(data) => (data.is_busy, data.busy_for),
            WorkerEnum::PurchasingManager(data) => (data.is_busy, data.busy_for),
            WorkerEnum::LogisticsAgent(data) => (data.is_busy, data.busy_for),
            WorkerEnum::ProductionAgent(data) => (data.is_busy, data.busy_for),
            WorkerEnum::QualityManager(data) => (data.is_busy, data.busy_for),
            WorkerEnum::HumanResources(data) => (data.is_busy, data.busy_for),
            WorkerEnum::OfficeManager(data) => (data.is_busy, data.busy_for),
            WorkerEnum::Commercial(data) => (data.is_busy, data.busy_for),
            WorkerEnum::MarketingManager(data) => (data.is_busy, data.busy_for),
        };
        if is_busy {
            let _ = write!(f, "Occupé pour {} mois; ", busy_for);
        }
        else {
            let _ = write!(f, "Disponible; ");
        }
        match &self.job {
            WorkerEnum::ServiceDirector(sd) => {
                let _ = write!(f, "Cet employé {} est un {} n°{} et gagne {} euros\n", self.category, self.job, self.id, self.salary);
                let _ = write!(f, "Ce directeur dirige les services suivant : ");
                for element in &sd.services{
                    let _ = write!(f, "{}, ", element);
                }
                write!(f, "\nFin de la liste\n")
            }
            WorkerEnum::TeamManager(tm) => {
                let _ = write!(f, "Cet employé {} est un {} n°{} et gagne {} euros\n", self.category, self.job, self.id, self.salary);
                let _ = write!(f, "Ce manager dirige les services suivant : ");
                for element in &tm.services{
                    let _ = write!(f, "{}, ", element);
                }
                let _ = write!(f, "\nCe manager manage les métiers suivant : ");
                for element in &tm.under_team{
                    let _ = write!(f, "{}, ", element);
                }
                write!(f, "\nFin de la liste\n")                
            }
            _ => {
                write!(f, "Cet employé {} est un {} n°{} et gagne {} euros", self.category, self.job, self.id, self.salary)
            }
        }        
    }
}