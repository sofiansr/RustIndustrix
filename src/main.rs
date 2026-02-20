use std::vec;
use std::{cell::RefCell, rc::Rc}; // smartPointers

// Files import (src/structs_enum_api) :
mod structs_enums_api;
use structs_enums_api::*;
mod help;
use crate::help::*;
use crate::structs_enums_api::customer::Customer;
// Rustyline (CLI) :
use colorize::AnsiColor;
use rustyline::error::ReadlineError;
use rustyline::{DefaultEditor, Result};
mod parser;
use crate::parser::*;
// Logger :
mod logger;
use crate::logger::*;



fn red_error(message: &str){
    println!("{}", message.to_string().red());
}
fn green_message(message: &str){
    println!("{}", message.to_string().green());
}
fn red_error_log(message: &str){
    println!("{}", message.to_string().red());
    log::warn!("{}", message);
}
fn green_message_log(message: &str){
    println!("{}", message.to_string().green());
    log::info!("{}", message);
}

fn manual_gamemode_game_start() -> Company {
    let mut exail = Company {
        money: MANUAL_GAMEMODE_INITIAL_MONEY as isize,
        monthly_costs: (OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST
                        + PURCHASING_MANAGER_SALARY+LOGISTICS_AGENT_SALARY+PRODUCTION_AGENT_SALARY+HUMAN_RESOURCES_SALARY+COMMERCIAL_SALARY),
        buildings: {
            vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Building::new(BuildingCategory::Office, true, Vec::new(), OFFICE_SPACE_PER_WORKER+OPENSPACE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER+OPENSPACE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST),
                Building::new(BuildingCategory::Workshop, true, Vec::new(), WORKSHOP_SPACE_PER_WORKER, WORKSHOP_MATERIAL_PER_WORKER, 1, WORKSHOP_MENSUAL_COST, WORKSHOP_ONESHOT_COST),
                Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, STORAGE_MENSUAL_COST, STORAGE_ONESHOT_COST)
            ]
        },
        profiles: <Vec<Profile>>::new(),
        workers: {
            vec![
                Rc::new(RefCell::new(Worker::new_new(1, Job::PurchasingManager).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(2, Job::LogisticsAgent).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(3, Job::ProductionAgent).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(4, Job::HumanResources).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(5, Job::Commercial).unwrap())),
            ]},
        storages:Vec::new(),
        customers: <Vec<Customer>>::new(),
        suppliers: RefCell::new(Vec::new()),
        months_passed: 0,
    };
    // --
    exail.buildings[0].workers.push(exail.workers[0].clone());
    exail.buildings[2].workers.push(exail.workers[1].clone());
    exail.buildings[1].workers.push(exail.workers[2].clone());
    exail.buildings[0].workers.push(exail.workers[3].clone());
    exail.buildings[0].workers.push(exail.workers[4].clone());
    //--
    // we connect the same storage to the Company's Building list, then to the Company's Storage list, then to the LogisticsAgent
    let storage = Rc::new(RefCell::new(Storage{storage_left: STORAGE_MAXIMUM_SPACE, products: 0, components: 0, is_assigned: false}));
    let bc = BuildingCategory::Storage(Some(storage.clone()));
    let al = LogisticsAgent{status: LogisticsAgentStatus::Free, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Rc::new(RefCell::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings[2].workers.push(worker_al.clone());
    exail.buildings[2].category = bc;
    exail.storages.push(storage.clone());
    exail.workers[1] = worker_al;
    storage.borrow_mut().is_assigned = true;
    exail
}
fn automatic_gamemode_game_start() -> Company {
    let mut exail = Company {
        money: AUTOMATIC_GAMEMODE_INITIAL_MONEY as isize,
        monthly_costs: (OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST
                        + PURCHASING_MANAGER_SALARY+LOGISTICS_AGENT_SALARY+PRODUCTION_AGENT_SALARY+HUMAN_RESOURCES_SALARY+COMMERCIAL_SALARY
                        + 5*TEAM_MANAGER_SALARY + 3*SERVICE_DIRECTOR_SALARY),
        buildings: {
            vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Building::new(BuildingCategory::Office, true, Vec::new(), OFFICE_SPACE_PER_WORKER+OPENSPACE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER+OPENSPACE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST),
                Building::new(BuildingCategory::Workshop, true, Vec::new(), WORKSHOP_SPACE_PER_WORKER, WORKSHOP_MATERIAL_PER_WORKER, 1, WORKSHOP_MENSUAL_COST, WORKSHOP_ONESHOT_COST),
                Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, STORAGE_MENSUAL_COST, STORAGE_ONESHOT_COST)
            ]
        },
        profiles: <Vec<Profile>>::new(),
        workers: {
            vec![
                Rc::new(RefCell::new(Worker::new_new(1, Job::PurchasingManager).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(2, Job::LogisticsAgent).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(3, Job::ProductionAgent).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(4, Job::HumanResources).unwrap())),
                Rc::new(RefCell::new(Worker::new_new(5, Job::Commercial).unwrap())),
                // --
                Rc::new(RefCell::new(Worker::new_manager(6, Job::PurchasingManager))),
                Rc::new(RefCell::new(Worker::new_manager(7, Job::LogisticsAgent))),
                Rc::new(RefCell::new(Worker::new_manager(8, Job::ProductionAgent))),
                Rc::new(RefCell::new(Worker::new_manager(9, Job::HumanResources))),
                Rc::new(RefCell::new(Worker::new_manager(10, Job::Commercial))),
                // --
                Rc::new(RefCell::new(Worker::new_director(11, JobService::Operations))),
                Rc::new(RefCell::new(Worker::new_director(12, JobService::Commercial))),
                Rc::new(RefCell::new(Worker::new_director(13, JobService::General))),
                
            ]},
        storages:Vec::new(),
        customers: <Vec<Customer>>::new(),
        suppliers: RefCell::new(Vec::new()),
        months_passed: 0,
    };
    // --
    exail.buildings[0].workers.push(exail.workers[0].clone());
    exail.buildings[2].workers.push(exail.workers[1].clone());
    exail.buildings[1].workers.push(exail.workers[2].clone());
    for i in 3..13 {
        exail.buildings[0].workers.push(exail.workers[i].clone());
    }
    //--
    // we connect the same storage to the Company's Building list, then to the Company's Storage list, then to the LogisticsAgent
    let storage = Rc::new(RefCell::new(Storage{storage_left: STORAGE_MAXIMUM_SPACE, products: 0, components: 0, is_assigned: false}));
    let bc = BuildingCategory::Storage(Some(storage.clone()));
    let al = LogisticsAgent{status: LogisticsAgentStatus::Free, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Rc::new(RefCell::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings[2].workers.push(worker_al.clone());
    exail.buildings[2].category = bc;
    exail.storages.push(storage.clone());
    exail.workers[1] = worker_al;
    storage.borrow_mut().is_assigned = true;
    exail
}



fn main() -> Result<()> {
    init_logger("game.log");
    log::info!("RustIndustrix started");
    // RUSTYLINE & GAME LOOP ---------------------------------------------------------------------------------------
    let mut rl = DefaultEditor::new()?;
    if rl.load_history("history.txt").is_err() {
        println!("No previous history.");
        log::warn!("No previous history");
    }
    log::info!("Rustyline initialized");

    let mut no_profit_months_counter = 0; // gamerule : game lost if no profit since 36 months
    let mut old_money = MANUAL_GAMEMODE_INITIAL_MONEY as isize;  // var needed for that gamerule
    let mut automatic_gamemode = false;

    let mut comp: Option<Company> = None;
    loop {
        println!("Enter 1 for the manual mode");
        println!("Enter 2 for the automatic mode");
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let x: usize = line.parse().unwrap_or(0);
                if x==2 {
                    automatic_gamemode = true;
                    old_money = AUTOMATIC_GAMEMODE_INITIAL_MONEY as isize;
                    comp = Some(automatic_gamemode_game_start());
                    log::info!("User choose the automatic gamemode");
                    log::info!("Game initialized");
                    break;
                }
                else if x == 1 {
                    comp = Some(manual_gamemode_game_start());
                    log::info!("User choose the manual gamemode");
                    log::info!("Game initialized");
                    break;
                }                
            }
            Err(err) => {
                red_error(&("ReadlineError: ".to_owned() + &err.to_string())); // reached in case of ReadlineError
                if let ReadlineError::Interrupted = err {
                    // CTRL + C
                    log::error!("ReadlineError: User used CTRL+C keyboard command");
                    log::warn!("Force aborting RustIndustrix");
                    break;
                }
            }
        }
    }
    
    let mut exail = comp.unwrap();
    print!("\x1B[2J\x1B[1;1H"); // "clear" screen
    println!("{}", exail);
    loop {
        if old_money > exail.money {
            no_profit_months_counter+=1;
        }
        else{
            no_profit_months_counter = 0;
        }
        old_money = exail.money;
        
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let tokens_lst = tokenize_input(&line); // [ Token{Command("Help")} ]
                let result = validate(tokens_lst);
                if let Ok(command) = result {
                    if !automatic_gamemode {
                        match command {
                            MyCommand::Help => {
                                log::info!("User ran Help Command");
                                println!("{}", help());
                                let _ = rl.add_history_entry(line.as_str());
                            }
                            MyCommand::Display => {
                                log::info!("User ran Display Command");
                                println!("{}", exail);
                                let _ = rl.add_history_entry(line.as_str());
                            }
                            MyCommand::ProspectCustomer => {
                                log::info!("User ran ProspectCustomer Command");
                                let worker = exail.get_commercial();
                                match worker {
                                    Some(worker) => {
                                        let mut w = worker.borrow_mut();
                                        if let WorkerEnum::Commercial(commercial) = &mut w.job {
                                            commercial.status = CommercialStatus::ProspectCustomer;
                                            commercial.busy_for = COMMERCIAL_PROSPECT_TIME;
                                            green_message_log(&format!("A Commercial is now prospecting Customers for {} month", COMMERCIAL_PROSPECT_TIME));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                    None => {
                                        red_error("No commercial available");
                                        log::warn!("No commercial found for ProspectCustomer Command");
                                    }
                                }
                            }
                            MyCommand::SellToCustomer(string) => {
                                if let Some(string) = string {
                                    log::info!("User ran SellToCustomer {} Command", string);
                                    let client_id = string.parse().unwrap_or_default(); // 0
                                    let worker = exail.get_commercial();
                                    match worker {
                                        Some(worker) => {
                                            let mut w = worker.borrow_mut();
                                            if let WorkerEnum::Commercial(c) = &mut w.job{
                                                // now checking if the Customer specified doesn't have an Order :
                                                match exail.get_unaffected_customer_no_order_by_id(client_id){
                                                    Ok(customer) =>{
                                                        c.status = CommercialStatus::SellToCustomer(client_id);
                                                        c.busy_for = COMMERCIAL_SELL_TIME;
                                                        *customer.affected.borrow_mut() = true;
                                                        green_message_log(&format!("A Commercial is now selling an Order to Customer n°{} for {} month", client_id, COMMERCIAL_SELL_TIME));
                                                        let _ = rl.add_history_entry(line.as_str());
                                                    }
                                                    Err(_) =>{
                                                        red_error("No Customer with that ID");
                                                        log::warn!("User tried to SellToCustomer to Customer n°{} but this Customer doesn't exists or already have an order", client_id);
                                                    }
                                                }
                                            }
                                        }
                                        None => {
                                            red_error("No commercial available");
                                            log::warn!("No commercial found for ProspectCustomer Command");
                                        }
                                    }
                                }
                            }
                            MyCommand::DeliverToCustomer(string) => {
                                if let Some(string) = string {
                                    let client_id = string.parse().unwrap_or_default(); // 0
                                    log::info!("User ran DeliverToCustomer {} Command", string);
                                    let worker = exail.get_commercial();
                                    match worker {
                                        Some(worker) => {
                                            let mut w = worker.borrow_mut();
                                            if let WorkerEnum::Commercial(commercial) = &mut w.job {
                                                if let Ok(customer) = exail.get_unaffected_customer_with_order_by_id(client_id) {
                                                    if let Some(order) = customer.order.borrow().clone(){
                                                        if exail.can_get_products(order.quantity){
                                                            // checked that we have the products for exail.customers[client_id-1].order
                                                            *customer.affected.borrow_mut() = true;
                                                            commercial.status = CommercialStatus::DeliverToCustomer(client_id);
                                                            commercial.busy_for = COMMERCIAL_DELIVER_TIME;
                                                            green_message_log(&format!("A Commercial is now delivering a Customer for {} month", COMMERCIAL_DELIVER_TIME));
                                                            let _ = rl.add_history_entry(line.as_str());
                                                        }
                                                        else{
                                                            red_error(&format!("You'll need {} Products for that Order", order.quantity));
                                                            log::warn!("User needs {} Products for the Customer n°{}'s order, but doesn't have enough Products", order.quantity, client_id);
                                                        }
                                                    }
                                                }                                            
                                                else {
                                                    red_error("No Customer with that ID");
                                                    log::warn!("User tried to DeliverToCustomer to Customer n°{} but this Customer doesn't exists or is already being delivered", client_id);
                                                }
                                            }
                                        }
                                        None => {
                                            log::warn!("No commercial found for DeliverToCustomer Command");
                                            red_error("No commercial available");
                                        }
                                    }
                                }
                            }
                            MyCommand::ProspectSupplier => {
                                log::info!("User ran ProspectSupplier Command");
                                let worker = exail.get_purchasing_manager();
                                match worker {
                                    Some(worker) => {
                                        let mut w = worker.borrow_mut();
                                        if let WorkerEnum::PurchasingManager(pm) = &mut w.job {
                                            pm.status = PurchasingManagerStatus::ProspectSupplier;
                                            pm.busy_for = PURCHASING_MANAGER_PROSPECT_TIME;
                                            green_message_log(&format!("A Purchasing Manager is now prospecting a Supplier for {} month", PURCHASING_MANAGER_PROSPECT_TIME));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                    None => {
                                        red_error("No PurchasingManager available");
                                        log::warn!("No PurchasingManager found for ProspectSupplier Command");
                                    }
                                }
                            }
                            MyCommand::BuyComponents(string) => {
                                let mut quantity_wanted = 0;
                                if let Some(string) = string {
                                    quantity_wanted = string.parse().unwrap_or(11);
                                    log::info!("User ran BuyComponents {} Command", string);
                                }
                                let worker = exail.get_purchasing_manager();
                                match worker {
                                    Some(worker) => {
                                        let mut w = worker.borrow_mut();
                                        if let WorkerEnum::PurchasingManager(pm) = &mut w.job {
                                            let eligible_supplier = exail.get_unaffected_supplier(quantity_wanted);
                                            match eligible_supplier {
                                                Some(supplier) => {
                                                    if (quantity_wanted*COMPONENT_PRICE) as isize > exail.money {
                                                        red_error("Not enough money to buy the amount of Components you specified");
                                                        log::warn!("Not enough money to buy the amount of Components user specified for BuyComponents {} Command", quantity_wanted);
                                                    }
                                                    else if exail.can_store_components(quantity_wanted) && exail.reserve_storage_slots(quantity_wanted).is_ok() {
                                                        supplier.borrow_mut().quantity_available = 0;
                                                        *supplier.borrow_mut().affected.borrow_mut() = true;
                                                        pm.status = PurchasingManagerStatus::BuyComponents(quantity_wanted);
                                                        pm.busy_for = PURCHASING_MANAGER_BUY_TIME;
                                                        exail.money -= (COMPONENT_PRICE*quantity_wanted) as isize;
                                                        green_message_log(&format!("A Purchasing Manager is now buying {} Components for {} euros, for {} months", quantity_wanted, COMPONENT_PRICE*quantity_wanted, PURCHASING_MANAGER_BUY_TIME));
                                                        let _ = rl.add_history_entry(line.as_str());
                                                    } else {
                                                        red_error("Not enough Storage to store the amount of components you specified");
                                                        log::warn!("Not enough Storage to store the amount of components user specified for BuyComponents {} Command", quantity_wanted);
                                                    }
                                                }
                                                None => {
                                                    red_error("No Suppliers available for the quantity you specified");
                                                    log::warn!("No Suppliers available for the quantity user specified for BuyComponents {} Command", quantity_wanted);
                                                }
                                            }
                                        }
                                    }
                                    None => {
                                        red_error("No PurchasingManager available");
                                        log::warn!("No PurchasingManager available for BuyComponents Command");
                                    }
                                }
                            }
                            MyCommand::ProduceProduct =>{
                                log::info!("User ran ProduceProduct Command");
                                let worker = exail.get_production_agent();
                                match worker {
                                    Some(worker) => {
                                        let mut w = worker.borrow_mut();
                                        if let WorkerEnum::ProductionAgent(pa) = &mut w.job {
                                            if exail.can_store_products(PRODUCT_SIZE) && exail.reserve_storage_slots(PRODUCT_SIZE).is_ok() {
                                                match exail.get_components(PRODUCTION_AGENT_COMPONENTS_NEEDED){ // little sneaky fix here
                                                    // removed the Components needed from Storages
                                                    Ok(_) => {
                                                        pa.status = ProductionAgentStatus::ProduceProduct;
                                                        pa.busy_for = PRODUCTION_AGENT_PRODUCE_TIME;
                                                        green_message_log(&format!("A Production Agent is now producing a Product for {} months", PRODUCTION_AGENT_PRODUCE_TIME));
                                                        let _ = rl.add_history_entry(line.as_str());
                                                    }
                                                    Err(_err) => {
                                                        log::warn!("User doesn't have enough Components for ProduceProduct Command");
                                                        red_error("Not enough Components to produce a Product");
                                                    }
                                                }
                                            }
                                            else{
                                                log::warn!("User doesn't have enough Storage for ProduceProduct Command");
                                                red_error("Not enough storage to store a Product");
                                            }
                                        }
                                    }
                                    None => {
                                        log::warn!("No ProductionAgent available for ProduceProduct Command");
                                        red_error("No ProductionAgent available");
                                    }
                                }
                            }
                            MyCommand::RentOffice(string) =>{
                                match string{
                                    Some(string) =>{
                                        log::info!("User ran RentOffice {} Command", string);
                                        let mut money = 0;
                                        let building_category_wanted = match string.to_lowercase().as_str(){
                                            "office" | "o" =>{
                                                money = OFFICE_MENSUAL_COST;
                                                Ok(BuildingCategory::Office)
                                            }
                                            "workshop" | "w"  =>{
                                                money = WORKSHOP_MENSUAL_COST;
                                                Ok(BuildingCategory::Workshop)
                                            }
                                            "storage" | "s" =>{
                                                money = STORAGE_MENSUAL_COST;
                                                Ok(BuildingCategory::Storage(None))
                                            }
                                            _ =>{
                                                Err("Invalid building".to_string())
                                            }
                                        };
                                        if let Ok(build) = building_category_wanted{
                                            if money as isize > exail.money {
                                                red_error("You don't have enough money to rent this building");
                                                log::warn!("Not enough money to rent an {} for RentOffice Command", build);
                                            }
                                            else{
                                                let worker = exail.get_office_manager();
                                                match worker {
                                                    Some(worker) => {
                                                        let mut w = worker.borrow_mut();
                                                        if let WorkerEnum::OfficeManager(om) = &mut w.job {
                                                            green_message_log(&format!("An Office Manager is now renting a {} for {} months", build, OFFICE_MANAGER_RENT_TIME));
                                                            om.status = OfficeManagerStatus::RentOffice(build);
                                                            om.busy_for = OFFICE_MANAGER_RENT_TIME;
                                                            let _ = rl.add_history_entry(line.as_str());
                                                        }
                                                    }
                                                    None => {
                                                        red_error("No OfficeManager available");
                                                        log::warn!("No OfficeManager available for RentOffice Command");
                                                    }
                                                }
                                            }
                                        }
                                        else if let Err(err) = building_category_wanted{
                                            red_error( &err);
                                            log::warn!("Invalid Building provided by user Command");
                                        }
                                    }
                                    None =>{
                                        red_error("Please give the building you want (Office/Workshop/Storage)")     // never reached 
                                    }
                                }    
                            }
                            MyCommand::FurnishOffice(string) =>{
                                match string{
                                    Some(string) =>{
                                        log::info!("User ran FurnishOffice {} Command", string);
                                        let mut money = 0;
                                        let building_category_wanted = match string.to_lowercase().as_str(){
                                            "office" | "o" =>{
                                                money = OFFICE_ONESHOT_COST;
                                                Ok(BuildingCategory::Office)
                                            }
                                            "workshop" | "w" =>{
                                                money = WORKSHOP_ONESHOT_COST;
                                                Ok(BuildingCategory::Workshop)
                                            }
                                            "storage" | "s" =>{
                                                money = STORAGE_ONESHOT_COST;
                                                Ok(BuildingCategory::Storage(None))
                                            }
                                            _ =>{
                                                Err("Invalid building".to_string())
                                            }
                                        };
                                        // #[cfg(feature = "rework")]
                                        if let Ok(build_cate) = building_category_wanted{
                                            if money as isize > exail.money{
                                                red_error("You don't have enough money to furnish this building");
                                                log::warn!("Not enough money to furnish a {} for FurnishOffice Command", build_cate);
                                            }
                                            else{
                                                match exail.check_if_office_unfurnished(&build_cate){
                                                    Ok(build) =>{
                                                        green_message_log(&format!("A Office Manager is now furnishing a {} for {} month", build.category, OFFICE_MANAGER_FURNISH_TIME));
                                                        *build.affected.borrow_mut() = true;
                                                        match &build.category{
                                                            BuildingCategory::Office =>{
                                                                exail.money -= OFFICE_ONESHOT_COST as isize;
                                                            }
                                                            BuildingCategory::Workshop => {
                                                                exail.money -= WORKSHOP_ONESHOT_COST as isize;
                                                            }
                                                            BuildingCategory::Storage(_) => {
                                                                exail.money -= STORAGE_ONESHOT_COST as isize;
                                                            }
                                                        }
                                                        let worker = exail.get_office_manager();
                                                        match worker {
                                                            Some(worker) => {
                                                                let mut w = worker.borrow_mut();
                                                                if let WorkerEnum::OfficeManager(om) = &mut w.job {
                                                                    om.status = OfficeManagerStatus::FurnishOffice(build_cate);
                                                                    om.busy_for = OFFICE_MANAGER_FURNISH_TIME;
                                                                    let _ = rl.add_history_entry(line.as_str());
                                                                }
                                                            }
                                                            None => {
                                                                red_error("No OfficeManager available");
                                                                log::warn!("No OfficeManager available for FurnishOffice Command")
                                                            }
                                                        }
                                                    }
                                                    Err(err) => {
                                                        red_error( &err);
                                                        log::warn!("User tried to furnish a {} but all {} are already furnished", build_cate, build_cate);
                                                    }
                                                }
                                            }
                                            
                                        }
                                        else if let Err(err) = building_category_wanted{
                                            red_error(&err);
                                            log::warn!("Invalid Building provided by user Command");
                                        }
                                    }
                                    None =>{
                                        red_error("Please give the building you want (Office/Workshop/Storage)")     // never reached 
                                    }
                                }
                            }
                            MyCommand::ProspectProfiles(string) =>{
                                match string{
                                    Some(string) =>{
                                        log::info!("User ran ProspectProfiles {} Command", string);
                                        let mut workers_wanted: Vec<Job> = Vec::new();
                                        let str_lst:Vec<_> = string.split_whitespace().map(|s| s.to_string()).collect(); // ["Commercial", "Commercial", "Commercial"]
                                        let mut error = false;
                                        for str in str_lst{
                                            match str.to_lowercase().as_str(){
                                                "teammanager" | "tm" =>{
                                                    workers_wanted.push(Job::TeamManager);
                                                }
                                                "servicedirector" | "sd" =>{
                                                    workers_wanted.push(Job::ServiceDirector);
                                                }
                                                "purchasingmanager" | "pm" =>{
                                                    workers_wanted.push(Job::PurchasingManager);
                                                }
                                                "logisticsagent" | "la" =>{
                                                    workers_wanted.push(Job::LogisticsAgent);
                                                }
                                                "productionagent" | "pa" =>{
                                                    workers_wanted.push(Job::ProductionAgent);
                                                }
                                                "qualitymanager" | "qm" =>{
                                                    workers_wanted.push(Job::QualityManager);
                                                }
                                                "humanresources" | "hr" =>{
                                                    workers_wanted.push(Job::HumanResources);
                                                }
                                                "officemanager" | "om" =>{
                                                    workers_wanted.push(Job::OfficeManager);
                                                }
                                                "commercial" | "c" =>{
                                                    workers_wanted.push(Job::Commercial);
                                                }
                                                "marketingmanager" | "mm" =>{
                                                    workers_wanted.push(Job::MarketingManager);
                                                }
                                                _ => {
                                                    red_error("One of the job provided is invalid");
                                                    log::warn!("Invalid Job provided by user for ProspectProfiles Command");
                                                    error = true;
                                                    break
                                                }
                                            }
                                        }
                                        if workers_wanted.len() > HUMAN_RESOURCES_MAX_PROFILES || workers_wanted.is_empty() {
                                            red_error("Too much or not enough profiles");
                                            log::warn!("User provided too much or not enough profiles for ProspectProfiles Command");
                                            error = true;
                                        }
                                        if !error{
                                            let worker = exail.get_human_resources();
                                            match worker {
                                                Some(worker) => {
                                                    let mut w = worker.borrow_mut();
                                                    if let WorkerEnum::HumanResources(hr) = &mut w.job {
                                                        print!("{}", "A Human Resources is now prospecting the following Profile(s) : ".to_string().green()); // todo
                                                        for worker in &workers_wanted{
                                                            print!("{}", format!("{}, ", worker).green());
                                                        }
                                                        hr.status = HumanResourcesStatus::ProspectProfiles(workers_wanted);
                                                        hr.busy_for = HUMAN_RESOURCES_PROSPECT_TIME;
                                                        green_message(&format!("for {} month", HUMAN_RESOURCES_PROSPECT_TIME));
                                                        let _ = rl.add_history_entry(line.as_str());
                                                    }
                                                }
                                                None => {
                                                    red_error("No HumanResources available");
                                                    log::warn!("No HumanResources available for ProspectProfiles Command");
                                                }
                                            }
                                        }
                                    }
                                    None =>{
                                        red_error("Please provide between 1 and 3 jobs to hire") // never reached
                                    }
                                }
                            }
                            MyCommand::HireProfile(string_command) =>{
                                let mut is_tm = false;
                                let mut is_sd = false;
                                let mut failed = false;
                                let mut job_managed: Option<Job> = None;
                                let mut service_managed: Option<JobService> = None;
                                let mut service_of_manager: Option<JobService> = None;
                                if let Some(string) = string_command {
                                    log::info!("User ran HireProfile {} Command", string);
                                    let str_lst:Vec<_> = string.split_whitespace().map(|s| s.to_string()).collect();
                                    let job: Option<Job> = match str_lst[0].to_lowercase().as_str() {
                                        "teammanager" | "tm" => {
                                            is_tm = true;
                                            Some(Job::TeamManager)
                                        },
                                        "servicedirector" | "sd" => {
                                            is_sd = true;
                                            Some(Job::ServiceDirector)
                                        },
                                        "purchasingmanager"| "pm"  => Some(Job::PurchasingManager),
                                        "logisticsagent" | "la" => Some(Job::LogisticsAgent),
                                        "productionagent" | "pa" => Some(Job::ProductionAgent),
                                        "qualitymanager" | "qm" => Some(Job::QualityManager),
                                        "humanresources" | "hr" => Some(Job::HumanResources),
                                        "officemanager" | "om" => Some(Job::OfficeManager),
                                        "commercial" | "c" => Some(Job::Commercial),
                                        "marketingmanager" | "mm" => Some(Job::MarketingManager),
                                        _ => {
                                            red_error("One of the job provided is invalid");
                                            log::warn!("User provided an invalid Job for HireProfile Command");
                                            failed = true;
                                            None
                                        }
                                    };
                                    if is_tm{
                                        job_managed = match str_lst.get(1) {
                                            Some(s) => match s.to_lowercase().as_str() {
                                                "purchasingmanager"| "pm"  => Some(Job::PurchasingManager),
                                                "logisticsagent" | "la" => Some(Job::LogisticsAgent),
                                                "productionagent" | "pa" => Some(Job::ProductionAgent),
                                                "qualitymanager" | "qm" => Some(Job::QualityManager),
                                                "humanresources" | "hr" => Some(Job::HumanResources),
                                                "officemanager" | "om" => Some(Job::OfficeManager),
                                                "commercial" | "c" => Some(Job::Commercial),
                                                "marketingmanager" | "mm" => Some(Job::MarketingManager),
                                                "teammanager" | "tm" => {
                                                    red_error("You can't hire a manager who manages managers");     // ¯\_(ツ)_/¯
                                                    log::warn!("User tried to hire a manager that manages a manager: invalid Job for HireProfile Command");
                                                    failed = true;
                                                    None
                                                }
                                                _ => {
                                                    red_error("One of the job provided is invalid");
                                                    log::warn!("User provided an invalid Job for HireProfile Command");
                                                    failed = true;
                                                    None
                                                }
                                            },
                                            None => {
                                                red_error("Please provide a Job for the TeamManager to manage");
                                                log::warn!("User didn't provided a Job while hiring a TeamManager for HireProfile Command");
                                                failed = true;
                                                None
                                            }
                                        };
                                        service_of_manager = match job_managed {
                                            Some(Job::ServiceDirector) | Some(Job::TeamManager) => unreachable!(),
                                            Some(Job::PurchasingManager) | Some(Job::LogisticsAgent) | Some(Job::ProductionAgent) | Some(Job::QualityManager) => Some(JobService::Operations),
                                            Some(Job::HumanResources) | Some(Job::OfficeManager) => Some(JobService::General),
                                            Some(Job::Commercial)  | Some(Job::MarketingManager) => Some(JobService::Commercial),
                                            None => None,
                                        };
                                    }
                                    else if is_sd {
                                        service_managed = match str_lst.get(1){
                                            Some(s) => match s.to_lowercase().as_str() {
                                                "versatile" | "v" => Some(JobService::Versatile),
                                                "operations" | "o" => Some(JobService::Operations),
                                                "general" | "g" => Some(JobService::General),
                                                "commercial" | "c" => Some(JobService::Commercial),
                                                _ => {
                                                    red_error("One of the JobService provided is invalid");
                                                    log::warn!("User provided an invalid JobService for HireProfile Command");
                                                    failed = true;
                                                    None
                                                }
                                            }
                                            None => {
                                                red_error("Please provide a JobService for the ServiceDirector to manage");
                                                log::warn!("User didn't provided a JobService while hiring a ServiceDirector for HireProfile Command");
                                                failed = true;
                                                None
                                            }
                                        };
                                    }
                                    if let Some(job) = job{
                                        if !is_tm && !is_sd && !exail.can_attribute_profile_to_manager(&job) {
                                            red_error("Can't hire this Profile as there is no manager available");
                                            log::warn!("Can't hire the Profile as there is no manager available");
                                            failed = true;
                                        }
                                        if is_tm && service_of_manager.is_some() && !exail.can_attribute_manager_to_service_director(&service_of_manager.unwrap()) {
                                            // sneaky fix here : the unwrap will panic if user only asks "hp tm".
                                            // however as Rust stops evaluating expressions in a "if" statement full of "&&", if one of the statement
                                            // is false, the panic is avoided
                                            red_error("Can't hire this Profile as there is no ServiceDirector available for this manager");
                                            log::warn!("Can't hire the Profile as there is no ServiceDirector available");
                                        }
                                        else if !failed {
                                            let check = exail.get_profile(&job);
                                            if exail.can_attribute_profile_to_office(&job) {
                                                let worker = exail.get_human_resources();
                                                match worker {
                                                    Some(worker) => {
                                                        let mut w = worker.borrow_mut();
                                                        if let WorkerEnum::HumanResources(hr) = &mut w.job {
                                                            match check{
                                                                Some(profile_tuple) =>{
                                                                    *profile_tuple.0.hired_in_progress.borrow_mut() = true;
                                                                    hr.status = HumanResourcesStatus::HireProfile(profile_tuple.0.potential_job.clone(), job_managed, service_managed);
                                                                    hr.busy_for = HUMAN_RESOURCES_HIRE_TIME;
                                                                    green_message_log(&format!("A Human Resources is now hiring a {} for {} months", profile_tuple.0.potential_job, HUMAN_RESOURCES_HIRE_TIME));
                                                                    let _ = rl.add_history_entry(line.as_str());   
                                                                }
                                                                None => {
                                                                    red_error("This profile's Job is not in the Company's Profile list");
                                                                    log::warn!("User provided a Job that is not in the Company's Profile list for HireProfile Command");
                                                                }
                                                            }
                                                        }
                                                    }
                                                    None => {
                                                        red_error("No HumanResources available");
                                                        log::warn!("No HumanResources available for HireProfile Command");
                                                    }
                                                }
                                            }
                                            else{
                                                red_error("Can't hire this Profile as there is no adequate Office available");
                                                log::warn!("Can't hire the Profile as there is no adequate Office available");
                                            }
                                        }
                                    }
                                }
                            }
                            MyCommand::NextMonth =>{
                                log::info!("User ran NextMonth Command");
                                print!("\x1B[2J\x1B[1;1H"); // "clear" screen
                                exail.next_month();
                                let mut lose_text_bankrupt = "";
                                if exail.money < 0 {
                                    log::info!("Monthly expenses higher than balance = bankrupt = lose");
                                    lose_text_bankrupt = "Your monthly expenses were higher than your balance, so you are now bankrupt\n";
                                }
                                let mut lose_text_no_profit = "";
                                if no_profit_months_counter == 36{
                                    log::info!("Monthly expenses higher than balance = lose");
                                    lose_text_no_profit = "You made no profit since 36 months\n";
                                }
                                if exail.money < 0 || no_profit_months_counter == 36{
                                    log::info!("User lose the game");
                                    println!();
                                    println!("{}","You lost !".to_string().red());
                                    print!("{}", lose_text_bankrupt.to_string().red());
                                    print!("{}", lose_text_no_profit.to_string().red());
                                    println!("{}", "Here is a recap of the progress made so far by your business :".to_string().red());
                                    println!("{}", exail);
                                    println!();
                                    println!("{}", "Thanks for playing !".to_string().green());
                                    println!();
                                    println!();
                                    println!("=================================================================");
                                    println!();
                                    break
                                }
                                if exail.months_passed == 30*12{
                                    // gamerule : win if the business alive since 30 years
                                    log::info!("User won the game");
                                    println!();
                                    println!("{}", "You win !".to_string().green());
                                    println!("{}", "Here is a recap of the progress made so far by your business :".to_string().red());
                                    println!("{}", exail);
                                    println!();
                                    println!("{}", "Thanks for playing !".to_string().cyan());
                                    println!();
                                    println!();
                                    println!("=================================================================");
                                    println!();
                                    break
                                }
                                println!("{}", exail);
                                let _ = rl.add_history_entry(line.as_str());
                                log::info!("Month {} started", exail.months_passed);
                            }
                            MyCommand::Exit =>{
                                log::info!("User ran Exit Command");
                                break
                            }
                            _ => {}
                        }
                    }
                    else {
                        match command {
                            MyCommand::Help => {
                                log::info!("User ran Help Command");
                                println!("{}", help());
                                let _ = rl.add_history_entry(line.as_str());
                            }
                            MyCommand::Display => {
                                log::info!("User ran Display Command");
                                println!("{}", exail);
                                let _ = rl.add_history_entry(line.as_str());
                            }
                            MyCommand::ProductionIncreaseComponents(string_command) => {

                            }
                            MyCommand::ProductionIncreaseProducts(string_command) => {
                                
                            }
                            MyCommand::CommercialIncreaseOrders(string_command) => {
                                
                            }
                            MyCommand::CommercialFocusOrders => {
                                
                            }
                            MyCommand::IncreaseStorageRessources => {
                                
                            }
                            MyCommand::IncreaseProductionRessources => {
                                
                            }
                            MyCommand::IncreaseJobRessources(string_command) => {
                                
                            }
                            MyCommand::Exit =>{
                                log::info!("User ran Exit Command");
                                break
                            }
                            _ => {

                            }
                        }
                    }
                }
                else if let Err(err) = result {
                    red_error(&err) // "Not a command"
                }
            }
            Err(err) => {
                red_error(&("ReadlineError: ".to_owned() + &err.to_string())); // reached in case of ReadlineError
                if let ReadlineError::Interrupted = err {
                    // CTRL + C
                    log::error!("ReadlineError: User used CTRL+C keyboard command");
                    log::warn!("Force aborting RustIndustrix");
                    break;
                }
            }
        }
    }
    if rl.save_history("history.txt").is_err(){
        log::error!("Failed to save Commands history");
    }
    else {
        log::info!("Command history saved");
    }
    log::info!("Closing RustIndustrix\n");
    Ok(())
}
