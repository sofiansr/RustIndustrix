use crate::*;

impl fmt::Display for JobService{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            JobService::Versatile => write!(f, "Versatile"),
            JobService::Operations => write!(f, "Operations"),
            JobService::General => write!(f, "General"),
            JobService::Commercial => write!(f, "Commercial"),
            _ => write!(f, "error")
        }
    }
}

impl fmt::Display for JobCategory{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            JobCategory::Director => write!(f, "Director"),
            JobCategory::Executive => write!(f, "Executive"),
            JobCategory::Technician => write!(f, "Technician"),            
            _ => write!(f, "error")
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
            _ => write!(f, "error")
        }
    }
}

impl fmt::Display for Worker{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.job {
            WorkerEnum::ServiceDirector(sd) => {
                write!(f, "Cet employé {} est un {} n°{} et gagne {} euros\n", self.category, self.job, self.id, self.salary);
                write!(f, "Ce directeur dirige les services suivant : ");
                for element in &sd.services{
                    write!(f, "{}, ", element);
                }
                write!(f, "\nFin de la liste\n");
            }
            WorkerEnum::TeamManager(tm) => {
                write!(f, "Cet employé {} est un {} n°{} et gagne {} euros\n", self.category, self.job, self.id, self.salary);
                write!(f, "Ce manager dirige les services suivant : ");
                for element in &tm.services{
                    write!(f, "{}, ", element);
                }
                write!(f, "\nCe manager manage les métiers suivant : ");
                for element in &tm.under_team{
                    write!(f, "{}, ", element);
                }
                write!(f, "\nFin de la liste\n");                
            }
            _ => {}
        }
        // -
        write!(f, "Cet employé {} est un {} n°{} et gagne {} euros", self.category, self.job, self.id, self.salary)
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
        write!(f, "Client n°{}, commande actuelle: \n", self.id);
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
        write!(f, "Ce bâtiment est un {}, avec les employés suivant dedans :\n", type_office);
        for element in &self.workers{
            write!(f, "{}, ", element);
        }
        write!(f, "\nAménagé:{}, {} place par employé, {} matériaux par employé, coûte mensuellement {} espaces, coûte mensuellement {} euros, 
            et à couté {} euros lors de son aménagement",
            self.is_furnished, self.space_per_worker, self.material_per_worker, self.mensual_space_cost, self.mensual_cost, self.one_shot_cost)
    }
}

impl fmt::Display for Storage{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Place restantes : {},  nombre de composants : {}, nombre de produits : {}", self.storage_left, self.products.len(), self.components.len())
    }
}

impl fmt::Display for Supplier{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ce fournisseur possède {} composant(s)", self.quantity_available)
    }
}