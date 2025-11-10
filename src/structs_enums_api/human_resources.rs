use crate::structs_enums_api::{worker::*,building::*};



#[derive(Debug, Clone)]
pub struct HumanResources{
    pub is_busy: bool,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct Profile{
    pub potential_job: WorkerEnum,
}



// HumanResources CONSTS ------------------------------------------------------
pub const HUMAN_RESOURCES_MAX_PROFILES: usize = 3;



// API ------------------------------------------------------
impl HumanResources{
    // fn prospecter(poste)
    // donc pas néant mais un métier
    // pas forcément les même metiers (3 métiers diff)
    pub fn prospecter(&self, profiles: Vec<WorkerEnum>) -> Result<Vec<Profile>, String>{
        // vec![Profile{}, Profile{}, Profile{}]
        // todo!()
        if profiles.len() > HUMAN_RESOURCES_MAX_PROFILES || profiles.len() == 0{
            return Err("too much or not enough profiles".to_string())
        }
        let mut lst: Vec<Profile> = Vec::new();
        for element in profiles{
              lst.push(Profile{potential_job: element});        
        }
        Ok(lst)
    }
    pub fn hire(&self, profile: &Profile, buildings: &Vec<Building>) -> Result<Worker, String>{
        for building in buildings{
            match profile.potential_job{
                WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_)
                | WorkerEnum::QualityManager(_) | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) 
                | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => {
                    // directeurs et cadres
                    match building.category{
                        BuildingCategory::Office =>{
                            // Ok
                            if !building.is_furnished{
                                // return Err("Not furnished".to_string());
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
                                WorkerEnum::ServiceDirector(_) =>{
                                    if total_directors_space+OFFICE_SPACE_PER_WORKER > 120{
                                        continue;
                                    }
                                }
                                _ =>{
                                    if total_executive_space+OPENSPACE_SPACE_PER_WORKER >200{
                                        continue;
                                    }
                                }
                            }
                            /*
                            if total >= 320{
                                // pas de place
                                // return Err("Not enough space".to_string());
                                continue;
                            }*/
                            // si tjr pas d'erreur arrivée ici, c'est un bureau adéquat
                            // element.workers.push(Worker::new(456, profile.potential_job));
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ =>{
                            // pas ok (pas de bureau adéquat dispo)
                            // return Err("No adequate Office".to_string());
                            continue;
                        }
                    }
                }
                WorkerEnum::ProductionAgent(_) => {
                    match &building.category{
                        BuildingCategory::Workshop => {
                            // Ok
                            if !building.is_furnished{
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building.workers{
                                match worker.borrow().category{
                                    JobCategory::Technician => total += WORKSHOP_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            if total+WORKSHOP_SPACE_PER_WORKER > 200 {
                                // pas de place
                                // err
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ =>{
                            // pas ok (pas d'ateliers adéquat dispo)
                            // return Err("No adequate worksop".to_string());
                            continue;
                        }
                    }
                }
                WorkerEnum::LogisticsAgent(_) =>{
                    match &building.category{
                        BuildingCategory::Storage(_) => {
                            if !building.is_furnished{
                                // err
                                continue;
                            }
                            if building.workers.len() >=1{
                                // 1 agent logistique max par entrepot
                                // return Err("Already a LogisticAgent there".to_string());
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ => {
                            // pas ok (pas de Storage adéquat dispo)
                            // return Err("Pas de storage adéquat dispo".to_string());
                            continue;
                        }
                    }
                }
            }
        }
        return Err("Pas de bâiment adéquat dispo".to_string());
    }
}