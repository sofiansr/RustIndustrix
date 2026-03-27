use std::sync::RwLock;
use std::vec;
use crate::structs_enums_api::*;
use std::sync::Arc;



pub fn manual_gamemode_game_start() -> Company {
    let exail = Company {
        money: Arc::new(RwLock::new(MANUAL_GAMEMODE_INITIAL_MONEY as isize)),
        monthly_costs: Arc::new(RwLock::new(OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST
                        + PURCHASING_MANAGER_SALARY+LOGISTICS_AGENT_SALARY+PRODUCTION_AGENT_SALARY+HUMAN_RESOURCES_SALARY+COMMERCIAL_SALARY)),
        buildings: {
            Arc::new(RwLock::new(vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Arc::new(RwLock::new(Building::new(BuildingCategory::Office, true, Vec::new(), OFFICE_SPACE_PER_WORKER+OPENSPACE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER+OPENSPACE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST))),
                Arc::new(RwLock::new(Building::new(BuildingCategory::Workshop, true, Vec::new(), WORKSHOP_SPACE_PER_WORKER, WORKSHOP_MATERIAL_PER_WORKER, 1, WORKSHOP_MENSUAL_COST, WORKSHOP_ONESHOT_COST))),
                Arc::new(RwLock::new(Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, STORAGE_MENSUAL_COST, STORAGE_ONESHOT_COST)))
            ]))
        },
        profiles: Arc::new(RwLock::new(Vec::new())),
        workers: {
            Arc::new(RwLock::new(vec![
                Arc::new(RwLock::new(Worker::new_new(1, Job::PurchasingManager).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(2, Job::LogisticsAgent).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(3, Job::ProductionAgent).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(4, Job::HumanResources).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(5, Job::Commercial).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(6, Job::OfficeManager).unwrap()))
            ]))},
        storages: Arc::new(RwLock::new(Vec::new())),
        customers: Arc::new(RwLock::new(Vec::new())),
        suppliers: RwLock::new(Vec::new()),
        months_passed: Arc::new(RwLock::new(0)),
        last_sold_quantities: Arc::new(RwLock::new(0)),
        old_money: Arc::new(RwLock::new(MANUAL_GAMEMODE_INITIAL_MONEY as isize)),
        no_profit_months_counter: Arc::new(RwLock::new(0))
    };
    // --
    exail.buildings.write().unwrap()[0].write().unwrap().workers.push(exail.workers.write().unwrap()[0].clone());
    exail.buildings.write().unwrap()[2].write().unwrap().workers.push(exail.workers.write().unwrap()[1].clone());
    exail.buildings.write().unwrap()[1].write().unwrap().workers.push(exail.workers.write().unwrap()[2].clone());
    exail.buildings.write().unwrap()[0].write().unwrap().workers.push(exail.workers.write().unwrap()[3].clone());
    exail.buildings.write().unwrap()[0].write().unwrap().workers.push(exail.workers.write().unwrap()[4].clone());
    exail.buildings.write().unwrap()[0].write().unwrap().workers.push(exail.workers.write().unwrap()[5].clone());
    //--
    // we connect the same storage to the Company's Building list, then to the Company's Storage list, then to the LogisticsAgent
    let storage = Arc::new(RwLock::new(Storage{storage_left: STORAGE_MAXIMUM_SPACE, products: 0, components: 0, is_assigned: false}));
    let bc = BuildingCategory::Storage(Some(storage.clone()));
    let al = LogisticsAgent{status: LogisticsAgentStatus::Free, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Arc::new(RwLock::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings.write().unwrap()[2].write().unwrap().workers.push(worker_al.clone());
    exail.buildings.write().unwrap()[2].write().unwrap().category = bc;
    exail.storages.write().unwrap().push(storage.clone());
    exail.workers.write().unwrap()[1] = worker_al;
    storage.write().unwrap().is_assigned = true;
    exail
}
pub fn automatic_gamemode_game_start() -> Company {
    let exail = Company {
        money: Arc::new(RwLock::new(AUTOMATIC_GAMEMODE_INITIAL_MONEY as isize *2)),
        monthly_costs: Arc::new(RwLock::new(OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST
                        + PURCHASING_MANAGER_SALARY+LOGISTICS_AGENT_SALARY+PRODUCTION_AGENT_SALARY+HUMAN_RESOURCES_SALARY+COMMERCIAL_SALARY
                        + 5*TEAM_MANAGER_SALARY + 3*SERVICE_DIRECTOR_SALARY)),
        buildings: {
            Arc::new(RwLock::new(vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Arc::new(RwLock::new(Building::new(BuildingCategory::Office, true, Vec::new(), OFFICE_SPACE_PER_WORKER+OPENSPACE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER+OPENSPACE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST))),
                Arc::new(RwLock::new(Building::new(BuildingCategory::Workshop, true, Vec::new(), WORKSHOP_SPACE_PER_WORKER, WORKSHOP_MATERIAL_PER_WORKER, 1, WORKSHOP_MENSUAL_COST, WORKSHOP_ONESHOT_COST))),
                Arc::new(RwLock::new(Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, STORAGE_MENSUAL_COST, STORAGE_ONESHOT_COST)))
            ]))
        },
        profiles: Arc::new(RwLock::new(Vec::new())),
        workers: {
            Arc::new(RwLock::new(vec![
                Arc::new(RwLock::new(Worker::new_new(1, Job::PurchasingManager).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(2, Job::LogisticsAgent).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(3, Job::ProductionAgent).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(4, Job::HumanResources).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(5, Job::Commercial).unwrap())),
                Arc::new(RwLock::new(Worker::new_new(6, Job::OfficeManager).unwrap())),
                // --
                Arc::new(RwLock::new(Worker::new_manager(7, Job::PurchasingManager))),
                Arc::new(RwLock::new(Worker::new_manager(8, Job::LogisticsAgent))),
                Arc::new(RwLock::new(Worker::new_manager(9, Job::ProductionAgent))),
                Arc::new(RwLock::new(Worker::new_manager(10, Job::HumanResources))),
                Arc::new(RwLock::new(Worker::new_manager(11, Job::Commercial))),
                Arc::new(RwLock::new(Worker::new_manager(12, Job::OfficeManager))),
                // --
                Arc::new(RwLock::new(Worker::new_director(13, JobService::Operations))),
                Arc::new(RwLock::new(Worker::new_director(14, JobService::Commercial))),
                Arc::new(RwLock::new(Worker::new_director(15, JobService::General))),
                
            ]))},
        storages:Arc::new(RwLock::new(Vec::new())),
        customers: Arc::new(RwLock::new(Vec::new())),
        suppliers: RwLock::new(Vec::new()),
        months_passed: Arc::new(RwLock::new(0)),
        last_sold_quantities: Arc::new(RwLock::new(0)),
        old_money: Arc::new(RwLock::new(AUTOMATIC_GAMEMODE_INITIAL_MONEY as isize)),
        no_profit_months_counter: Arc::new(RwLock::new(0))
    };
    // --
    exail.buildings.write().unwrap()[0].write().unwrap().workers.push(exail.workers.write().unwrap()[0].clone());
    exail.buildings.write().unwrap()[2].write().unwrap().workers.push(exail.workers.write().unwrap()[1].clone());
    exail.buildings.write().unwrap()[1].write().unwrap().workers.push(exail.workers.write().unwrap()[2].clone());
    for i in 3..15 {
        exail.buildings.write().unwrap()[0].write().unwrap().workers.push(exail.workers.write().unwrap()[i].clone());
    }
    //--
    // we connect the same storage to the Company's Building list, then to the Company's Storage list, then to the LogisticsAgent
    let storage = Arc::new(RwLock::new(Storage{storage_left: STORAGE_MAXIMUM_SPACE, products: 0, components: 0, is_assigned: false}));
    let bc = BuildingCategory::Storage(Some(storage.clone()));
    let al = LogisticsAgent{status: LogisticsAgentStatus::Free, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Arc::new(RwLock::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings.write().unwrap()[2].write().unwrap().workers.push(worker_al.clone());
    exail.buildings.write().unwrap()[2].write().unwrap().category = bc;
    exail.storages.write().unwrap().push(storage.clone());
    exail.workers.write().unwrap()[1] = worker_al;
    storage.write().unwrap().is_assigned = true;
    // --
    // we connect all workers to their managers
    {
        let workers_guard = exail.workers.read().unwrap();
        if let WorkerEnum::TeamManager(ref mut tm) = workers_guard[6].write().unwrap().job {
            tm.add_in_subteam(exail.workers.read().unwrap()[0].clone());
        }
        if let WorkerEnum::TeamManager(ref mut tm) = workers_guard[7].write().unwrap().job {
            tm.add_in_subteam(exail.workers.read().unwrap()[1].clone());
        }
        if let WorkerEnum::TeamManager(ref mut tm) = workers_guard[8].write().unwrap().job {
            tm.add_in_subteam(exail.workers.read().unwrap()[2].clone());
        }
        if let WorkerEnum::TeamManager(ref mut tm) = workers_guard[9].write().unwrap().job {
            tm.add_in_subteam(exail.workers.read().unwrap()[3].clone());
        }
        if let WorkerEnum::TeamManager(ref mut tm) = workers_guard[10].write().unwrap().job {
            tm.add_in_subteam(exail.workers.read().unwrap()[4].clone());
        }
        if let WorkerEnum::TeamManager(ref mut tm) = workers_guard[11].write().unwrap().job {
            tm.add_in_subteam(exail.workers.read().unwrap()[5].clone());
        }
        // --
        // and all managers to their service director
        if let WorkerEnum::ServiceDirector(ref mut sd) = workers_guard[12].write().unwrap().job {
            sd.add_in_subteam(exail.workers.read().unwrap()[7].clone());
            sd.add_in_subteam(exail.workers.read().unwrap()[8].clone());
            sd.add_in_subteam(exail.workers.read().unwrap()[9].clone());
        }
        if let WorkerEnum::ServiceDirector(ref mut sd) = workers_guard[13].write().unwrap().job {
            sd.add_in_subteam(exail.workers.read().unwrap()[11].clone());
        }
        if let WorkerEnum::ServiceDirector(ref mut sd) = workers_guard[14].write().unwrap().job {
            sd.add_in_subteam(exail.workers.read().unwrap()[10].clone());
        }
    }

    exail
}