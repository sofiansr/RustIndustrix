use crate::*;

use colorize::*; // text colors
use colorize::Color::BrightRed;
use colorize::AnsiColor;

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

// ...existing code...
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

impl fmt::Display for Order{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cette commande contient {} produits, démarrée le {} mois, à rendre dans {} mois, et coûte {} euros", self.quantity, self.start_time, self.deadline, self.price)
    }
}

impl fmt::Display for Customer{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /*
        write!(f, "Client n°{}, liste de commandes :", self.id);
        for element in &self.orders{
            write!(f, "\n{}", element);
        }
        write!(f, "\nListe de commande terminée")
        */
        //write!(f, "test {}", self.id)
        let _ = write!(f, "Client n°{}, commande actuelle: \n", self.id);
        match &self.order{
            Some(a) => write!(f, "Quantité:{}, date de début:{}, deadline:{}, prix:{}", a.quantity, a.start_time, a.deadline, a.price),
            None => write!(f, "Pas de commande")
        }
        // write!(f, "Quantité:{}, date de début:{}, deadline:{}, prix:{}", self.order.as_ref().unwrap().quantity, self.order.as_ref().unwrap().start_time, self.order.as_ref().unwrap().deadline, self.order.as_ref().unwrap().price)
    }
}

impl fmt::Display for Building{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let type_office = match self.category{
            // OfficeType::OpenSpace => "OpenSpace",
            BuildingCategory::Office => "Office",
            BuildingCategory::Workshop => "Workshop",
            BuildingCategory::Storage(_) => "Storage",
        };
        let _ = write!(f, "Ce bâtiment est un {}, avec les employés suivant dedans :\n", type_office);
        for element in &self.workers{
            let _ = write!(f, "{}, ", element.borrow());
        }
        write!(f, "\nAménagé:{}, {} place par employé, {} matériaux par employé, coûte mensuellement {} espaces, coûte mensuellement {} euros, 
            et à couté {} euros lors de son aménagement",
            self.is_furnished, self.space_per_worker, self.material_per_worker, self.mensual_space_cost, self.mensual_cost, self.one_shot_cost)
    }
}

impl fmt::Display for Storage{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Place restantes : {},  nombre de composants : {}, nombre de produits : {}", self.storage_left, self.components, self.products)
    }
}

impl fmt::Display for Supplier{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ce fournisseur possède {} composant(s)", self.quantity_available)
    }
}

impl fmt::Display for Company{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        println!();
        println!();
        println!("========================= RustIndustrix =========================");
        println!("                         C Sofiane NISAR                      ");
        println!();
        // colorize::global_fg(BrightRed);
        println!("{}", format!("TIME = {}", self.months_passed).blue());
        println!("{}", format!("MONEY = {}", self.money).green());
        println!("{}", format!("MONTHLY COSTS = {}", self.monthly_costs).green());

        let mut total_office = 0;
        let mut total_workshop = 0;
        let mut total_storage = 0;
        for building in &self.buildings{
            match building.category{
                BuildingCategory::Office => total_office+=1,
                BuildingCategory::Workshop => total_workshop+=1,
                BuildingCategory::Storage(_) => total_storage+=1,
            };
        }
        
        println!("{} {}, {} {}, {} {}", total_office.to_string().red(), "OFFICES".red(), total_workshop.to_string().red(), "WORKSHOPS".red(), total_storage.to_string().red(), "STORAGES".red());

        let mut total_service_directors = 0;
        let mut total_free_service_directors = 0;
        let mut total_team_managers = 0;
        let mut total_free_team_managers = 0;
        let mut total_purchasing_managers = 0;
        let mut total_free_purchasing_managers = 0;
        let mut total_logistics_agents = 0;
        let mut total_free_logistics_agents = 0;
        let mut total_production_agents = 0;
        let mut total_free_production_agents = 0;
        let mut total_quality_managers = 0;
        let mut total_free_quality_managers = 0;
        let mut total_human_resources = 0;
        let mut total_free_human_resources = 0;
        let mut total_office_managers = 0;
        let mut total_free_office_managers = 0;
        let mut total_commercials = 0;
        let mut total_free_commercials = 0;
        let mut total_marketing_managers = 0;
        let mut total_free_marketing_managers = 0;
        for worker in &self.workers{
            match &worker.borrow().job{
                WorkerEnum::ServiceDirector(sd) => {
                    total_service_directors +=1;
                    if !sd.is_busy{
                        total_free_service_directors +=1;
                    }                    
                }
                WorkerEnum::TeamManager(tm) => {
                    total_team_managers +=1;
                    if !tm.is_busy{
                        total_free_team_managers +=1;
                    }  
                }
                WorkerEnum::PurchasingManager(pm) => {
                    total_purchasing_managers +=1;
                    if !pm.is_busy{
                        total_free_purchasing_managers +=1;
                    }      
                }
                WorkerEnum::LogisticsAgent(la) => {
                    total_logistics_agents +=1;
                    if !la.is_busy{
                        total_free_logistics_agents +=1;
                    }      
                }
                WorkerEnum::ProductionAgent(pa) => {
                    total_production_agents +=1;
                    if !pa.is_busy{
                        total_free_production_agents +=1;
                    }      
                }
                WorkerEnum::QualityManager(qm) => {
                    total_quality_managers +=1;
                    if !qm.is_busy{
                        total_free_quality_managers +=1;
                    }      
                }
                WorkerEnum::HumanResources(hr) => {
                    total_human_resources +=1;
                    if !hr.is_busy{
                        total_free_human_resources +=1;
                    }      
                }
                WorkerEnum::OfficeManager(om) => {
                    total_office_managers +=1;
                    if !om.is_busy{
                        total_free_office_managers +=1;
                    }      
                }
                WorkerEnum::Commercial(c) => {
                    total_commercials +=1;
                    if !c.is_busy{
                        total_free_commercials +=1;
                    }      
                }
                WorkerEnum::MarketingManager(mm) => {
                    total_marketing_managers +=1;
                    if !mm.is_busy{
                        total_free_marketing_managers +=1;
                    }      
                }
            };
        }
        println!("{}", format!("{} * ServiceDirector     {} free", total_service_directors, total_free_service_directors).magenta());
        println!("{}", format!("{} * TeamManager         {} free", total_team_managers, total_free_team_managers).magenta());
        println!("{}", format!("{} * PurchasingManager   {} free", total_purchasing_managers, total_free_purchasing_managers).magenta());
        println!("{}", format!("{} * LogisticsAgent      {} free", total_logistics_agents, total_free_logistics_agents).magenta());
        println!("{}", format!("{} * ProductionAgent     {} free", total_production_agents, total_free_production_agents).magenta());
        println!("{}", format!("{} * QualityManager      {} free", total_quality_managers, total_free_quality_managers).magenta());
        println!("{}", format!("{} * HumanResources      {} free", total_human_resources, total_free_human_resources).magenta());
        println!("{}", format!("{} * OfficeManager       {} free", total_office_managers, total_free_office_managers).magenta());
        println!("{}", format!("{} * Commercial          {} free", total_commercials, total_free_commercials).magenta());
        println!("{}", format!("{} * MarketingManager    {} free", total_marketing_managers, total_free_marketing_managers).magenta());

        println!("{}", format!("{} suppliers", self.suppliers.len()).cyan());

        // components & products
        let mut total_components = 0;
        let mut total_products = 0;
        let mut total_storage_left = 0;
        for storage in &self.storages{
            total_components += storage.borrow().components;
            total_products += storage.borrow().products;
            total_storage_left += storage.borrow().storage_left;
        }
        println!("{}", format!("{} storage left :", total_storage_left.to_string()).cyan());
        println!("{}", format!("    {} components", total_components.to_string()).cyan());
        println!("{}", format!("    {} products", total_products.to_string()).cyan());
        

        println!("{}", format!("{} customers", self.customers.len()).cyan());

        print!("{}", format!("{} profiles : ", self.profiles.len()).yellow());
        for profile in &self.profiles{
            print!("{}", format!("{}, ", profile.potential_job).yellow());
        }
        


        println!();
        write!(f, "")
    }
}