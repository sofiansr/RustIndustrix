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
    marketing_manager::*
};



#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Worker {
    pub job: WorkerEnum,
    pub category: JobCategory,
    pub id: usize,
    pub salary: usize,
    pub service: JobService
    // pub affected: bool, // ?
}

#[derive(Debug, Clone)]
pub enum WorkerEnum {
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

#[derive(Debug, Clone, PartialEq)]
pub enum JobService {
    Versatile,      // SD/TM
    Operations,     // PM/LA/PA
    General,        // HR/OM
    Commercial,     // Commercial
}

#[derive(Debug, Clone)]
pub enum JobCategory {
    Director,
    Executive,
    Technician,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Job{
    ServiceDirector,
    TeamManager,
    PurchasingManager,
    LogisticsAgent,
    ProductionAgent,
    QualityManager,
    HumanResources,
    OfficeManager,
    Commercial,
    MarketingManager,
}



// Worker CONSTS ------------------------------------------------------
// SALARY
pub const SERVICE_DIRECTOR_SALARY: usize = 300;
pub const TEAM_MANAGER_SALARY: usize = 200;
pub const PURCHASING_MANAGER_SALARY: usize = 200;
pub const LOGISTICS_AGENT_SALARY: usize = 100;
pub const PRODUCTION_AGENT_SALARY: usize = 100;
pub const QUALITY_MANAGER_SALARY: usize = 200;
pub const HUMAN_RESOURCES_SALARY: usize = 200;
pub const OFFICE_MANAGER_SALARY: usize = 200;
pub const COMMERCIAL_SALARY: usize = 200;
pub const MARKETING_MANAGER_SALARY: usize = 200;

// TIME ACTIONS
pub const COMMERCIAL_PROSPECT_TIME: usize = 1;
pub const COMMERCIAL_SELL_TIME: usize = 1;
pub const COMMERCIAL_DELIVER_TIME: usize = 1;
pub const PURCHASING_MANAGER_PROSPECT_TIME: usize = 1;
pub const PURCHASING_MANAGER_BUY_TIME: usize = 2;
pub const _LOGISTICS_AGENT_STORE_TIME: usize = 0;
pub const PRODUCTION_AGENT_PRODUCE_TIME: usize = 3;
pub const OFFICE_MANAGER_RENT_TIME: usize = 6;
pub const OFFICE_MANAGER_FURNISH_TIME: usize = 1;
pub const HUMAN_RESOURCES_PROSPECT_TIME: usize = 1;
pub const HUMAN_RESOURCES_HIRE_TIME: usize = 3;



// API ------------------------------------------------------
impl Worker {
    pub fn new(id: usize, metier: WorkerEnum) -> Worker {
        let salalary = match metier {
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
        let categorry = match metier {
            WorkerEnum::ServiceDirector(_) => JobCategory::Director,
            WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_) | WorkerEnum::QualityManager(_)
            | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => JobCategory::Executive,
            WorkerEnum::LogisticsAgent(_) | WorkerEnum::ProductionAgent(_) => JobCategory::Technician,
        };
        let service = match metier {
            WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) => JobService::Versatile, // not accurate for SD/TM but this function is deprecated anyway
            WorkerEnum::PurchasingManager(_) | WorkerEnum::LogisticsAgent(_) | WorkerEnum::ProductionAgent(_) | WorkerEnum::QualityManager(_) => JobService::Operations,
            WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) => JobService::General,
            WorkerEnum::Commercial(_)  | WorkerEnum::MarketingManager(_) => JobService::Commercial,
        };
        Worker {
            job: metier,
            category: categorry,
            id,
            salary: salalary,
            service
            //affected: false,
        }
    }
    pub fn new_new(id: usize, metier: Job) -> Result<Worker, String> {
        let salalary = match metier {
            Job::ServiceDirector => SERVICE_DIRECTOR_SALARY,
            Job::TeamManager => TEAM_MANAGER_SALARY,
            Job::PurchasingManager => PURCHASING_MANAGER_SALARY,
            Job::LogisticsAgent => LOGISTICS_AGENT_SALARY,
            Job::ProductionAgent => PRODUCTION_AGENT_SALARY,
            Job::QualityManager => QUALITY_MANAGER_SALARY,
            Job::HumanResources => HUMAN_RESOURCES_SALARY,
            Job::OfficeManager => OFFICE_MANAGER_SALARY,
            Job::Commercial => COMMERCIAL_SALARY,
            Job::MarketingManager => MARKETING_MANAGER_SALARY,
        };
        let categorry = match metier {
            Job::ServiceDirector => JobCategory::Director,
            Job::TeamManager | Job::PurchasingManager | Job::QualityManager
            | Job::HumanResources | Job::OfficeManager | Job::Commercial | Job::MarketingManager => JobCategory::Executive,
            Job::LogisticsAgent | Job::ProductionAgent => JobCategory::Technician,
        };
        let service = match metier {
            Job::ServiceDirector | Job::TeamManager => return Err("This function can't be used to create a ServiceDirector/TeamManager".to_string()),
            Job::PurchasingManager | Job::LogisticsAgent | Job::ProductionAgent | Job::QualityManager => JobService::Operations,
            Job::HumanResources | Job::OfficeManager => JobService::General,
            Job::Commercial  | Job::MarketingManager => JobService::Commercial,
        };
        let new = match metier{
            Job::ServiceDirector => return Err("This function can't be used to create a ServiceDirector".to_string()),
            Job::TeamManager => return Err("This function can't be used to create a TeamManager".to_string()),
            Job::PurchasingManager => WorkerEnum::PurchasingManager(PurchasingManager { status: PurchasingManagerStatus::Free, busy_for: 0}),
            Job::LogisticsAgent => WorkerEnum::LogisticsAgent(LogisticsAgent { status: LogisticsAgentStatus::Free, busy_for: 0, storage:None}),
            Job::ProductionAgent => WorkerEnum::ProductionAgent(ProductionAgent { status: ProductionAgentStatus::Free, busy_for: 0}),
            Job::QualityManager => WorkerEnum::QualityManager(QualityManager { status: QualityManagerStatus::Free, busy_for: 0}),
            Job::HumanResources => WorkerEnum::HumanResources(HumanResources { status: HumanResourcesStatus::Free, busy_for: 0}),
            Job::OfficeManager => WorkerEnum::OfficeManager(OfficeManager { status: OfficeManagerStatus::Free, busy_for: 0}),
            Job::Commercial => WorkerEnum::Commercial(Commercial { status: CommercialStatus::Free, busy_for: 0}),
            Job::MarketingManager => WorkerEnum::MarketingManager(MarketingManager { status: MarketingManagerStatus::Free, busy_for: 0}),
        };
        Ok(Worker {
            job: new,
            category: categorry,
            id,
            salary: salalary,
            service
            //affected: false,
        })
    }
    pub fn new_director(id: usize, service: JobService) -> Worker {
        let tmp = ServiceDirector {
            service: service.clone(),
            status: ServiceDirectorStatus::Free,
            busy_for: 0,
            decisions: vec![ServiceDirectorDecision{decision: ServiceDirectorDecisionType::None, priority: 0, time: 0}],
            managers: Vec::new()
        };
        let tmp2 = WorkerEnum::ServiceDirector(tmp);
        Worker {
            job: tmp2,
            category: JobCategory::Director,
            id,
            salary: SERVICE_DIRECTOR_SALARY,
            service
        }
    }
    pub fn new_manager(id:usize, job_managed: Job) -> Worker{
        let service = match job_managed {
            Job::ServiceDirector | Job::TeamManager => unreachable!(),
            Job::PurchasingManager | Job::LogisticsAgent | Job::ProductionAgent | Job::QualityManager => JobService::Operations,
            Job::HumanResources | Job::OfficeManager => JobService::General,
            Job::Commercial  | Job::MarketingManager => JobService::Commercial,
        };
        let tmp = TeamManager{job_managed, subteam: Vec::new(), status: TeamManagerStatus::Free, busy_for: 0};
        let tmp2 = WorkerEnum::TeamManager(tmp);
        Worker {
            job: tmp2,
            category: JobCategory::Executive,
            id,
            salary: TEAM_MANAGER_SALARY,
            service
            //affected: false,
        }
    }
    pub fn _show(self) {
        println!("{}", self);
    }
    #[cfg(false)]
    pub fn prospect(&self) -> Customer {
        //1
        self.job.prospect().unwrap()
    }
}

impl WorkerEnum {
    #[cfg(false)]
    pub fn prospect(&self) -> Result<Customer, ()> {
        // 2
        match self {
            WorkerEnum::Commercial(c) => Ok(c.prospect()),
            _ => Err(()),
        }
    }
}



// Display ------------------------------------------------------
impl fmt::Display for JobService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JobService::Versatile => write!(f, "Versatile"),
            JobService::Operations => write!(f, "Operations"),
            JobService::General => write!(f, "General"),
            JobService::Commercial => write!(f, "Commercial"),
        }
    }
}

impl fmt::Display for JobCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JobCategory::Director => write!(f, "Director"),
            JobCategory::Executive => write!(f, "Executive"),
            JobCategory::Technician => write!(f, "Technician"),
        }
    }
}

impl fmt::Display for WorkerEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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

impl fmt::Display for Worker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.job{
            WorkerEnum::ServiceDirector(sd) => {
                let _ = write!(f, "ServiceDirector of {} : Free", sd.service);
            },
            WorkerEnum::TeamManager(tm) =>  {
                let _ = write!(f, "TeamManager of {} : Free", tm.job_managed);
            },
            WorkerEnum::PurchasingManager(pm) =>  {
                if let PurchasingManagerStatus::ProspectSupplier = pm.status{
                    let _ = write!(f, "PurchasingManager : Prospecting Supplier, {} months left", pm.busy_for);
                }
                else if let PurchasingManagerStatus::BuyComponents(quantity) = pm.status{
                    let _ = write!(f, "PurchasingManager : Buying {} Components, {} months left", quantity, pm.busy_for);
                }
                else{
                    let _ = write!(f, "PurchasingManager : Free");
                }
            },
            WorkerEnum::LogisticsAgent(_) => {
                let _ = write!(f, "LogisticsAgent : Free");
            },
            WorkerEnum::ProductionAgent(pa) =>  {
                if let ProductionAgentStatus::ProduceProduct = pa.status{
                    let _ = write!(f, "ProductionAgent : Producing Product, {} months left", pa.busy_for);
                }
                else{
                    let _ = write!(f, "ProductionAgent : Free");
                }
            },
            WorkerEnum::QualityManager(_) =>  {
                let _ = write!(f, "QualityManager : Free");
            },
            WorkerEnum::HumanResources(hm) =>  {
                if let HumanResourcesStatus::ProspectProfiles(profiles) = &hm.status{
                    let _ = write!(f, "HumanResources : Prospecting Profiles : ");
                    for profile in profiles{
                        let _ = write!(f, "{}, ", profile);
                    }
                    let _ = write!(f, "{} months left", hm.busy_for);
                }
                else if let HumanResourcesStatus::HireProfile(profiles, job_managed, service_managed) = &hm.status{
                    if let Some(job_managed) = job_managed {
                        let _ = write!(f, "HumanResources : Hiring a {} that will manage {}, {} months left", profiles, job_managed, hm.busy_for);
                    }
                    else if let Some(service_managed) = service_managed {
                        let _ = write!(f, "HumanResources : Hiring a {} that will manage {}, {} months left", profiles, service_managed, hm.busy_for);
                    }
                    else{
                        let _ = write!(f, "HumanResources : Hiring {} Profile, {} months left", profiles, hm.busy_for);
                    }
                }
                else{
                    let _ = write!(f, "HumanResources : Free");
                }
            },
            WorkerEnum::OfficeManager(om) =>  {
                if let OfficeManagerStatus::RentOffice(office) = &om.status{
                    let _ = write!(f, "OfficeManager : Renting a {}, {} months left", office, om.busy_for);
                }
                else if let OfficeManagerStatus::FurnishOffice(office) = &om.status{
                    let _ = write!(f, "OfficeManager : Furnishing a {}, {} months left", office, om.busy_for);
                }
                else{
                    let _ = write!(f, "OfficeManager : Free");
                }
            },
            WorkerEnum::Commercial(c) =>  {
                if let CommercialStatus::ProspectCustomer = &c.status{
                    let _ = write!(f, "Commercial : Prospecting a Customer, {} months left", c.busy_for);
                }
                else if let CommercialStatus::SellToCustomer(id) = &c.status{
                    let _ = write!(f, "Commercial : Selling to Customer n°{}, {} months left", id, c.busy_for);
                }
                else if let CommercialStatus::DeliverToCustomer(id) = &c.status{
                    let _ = write!(f, "Commercial : Delivering to Customer n°{}, {} months left", id, c.busy_for);
                }
                else{
                    let _ = write!(f, "Commercial : Free");
                }
            },
            WorkerEnum::MarketingManager(_) =>  {
                let _ = write!(f, "MarketingManager : Free");
            }
        }
        write!(f, "")
    }
}

impl PartialEq<WorkerEnum> for WorkerEnum {
    fn eq(&self, other: &WorkerEnum) -> bool {
        match (self, other) {
            (WorkerEnum::ServiceDirector(_), WorkerEnum::ServiceDirector(_)) => true,
            (WorkerEnum::TeamManager(_), WorkerEnum::TeamManager(_)) => true,
            (WorkerEnum::PurchasingManager(_), WorkerEnum::PurchasingManager(_)) => true,
            (WorkerEnum::LogisticsAgent(_), WorkerEnum::LogisticsAgent(_)) => true,
            (WorkerEnum::ProductionAgent(_), WorkerEnum::ProductionAgent(_)) => true,
            (WorkerEnum::QualityManager(_), WorkerEnum::QualityManager(_)) => true,
            (WorkerEnum::HumanResources(_), WorkerEnum::HumanResources(_)) => true,
            (WorkerEnum::OfficeManager(_), WorkerEnum::OfficeManager(_)) => true,
            (WorkerEnum::Commercial(_), WorkerEnum::Commercial(_)) => true,
            (WorkerEnum::MarketingManager(_), WorkerEnum::MarketingManager(_)) => true,
            _ => false,
        }
    }
}