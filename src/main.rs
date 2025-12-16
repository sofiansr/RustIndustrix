use std::vec;
use std::{cell::RefCell, rc::Rc}; // smartPointers

// Rustyline (CLI)
use colorize::AnsiColor;
use rustyline::error::ReadlineError;
use rustyline::{DefaultEditor, Result};

enum MyCommand {
    // command(Option<T>) ?
    Help,
    Display,
    ProspectClients,
    SellToCustomer(Option<String>),
    DeliverToCustomer(Option<String>),
    ProspectSupplier,
    BuyComponents(Option<String>),
    ProduceProduct,
    RentOffice(Option<String>),
    FurnishOffice(Option<String>),
    ProspectProfiles(Option<String>),
    HireProfile(Option<String>),
    NextMonth,
    Exit,
}

enum Token {
    Command(String),
    Value(String),
}

fn tokenize_input(input: &str) -> Vec<Token> {
    // command value(s)
    // for eg:
    // ProspectClients
    // ProspectProfiles Commercial,OfficeManager
    let str_tokens: Vec<_> = input.split(' ').collect();
    let mut tokens = Vec::new();
    for (index, token) in str_tokens.iter().enumerate() {
        if index == 0 {
            // First token must be the command
            tokens.push(Token::Command(token.to_string()));
        }
        else if token.len() > 0{
            tokens.push(Token::Value(token.to_string()));
        }
    }
    tokens
}

fn validate(tokens: Vec<Token>) -> std::result::Result<MyCommand, String> {
    if tokens.len() == 0 {
        return Err("write something".to_string()); // never reached (????)
    }
    let option = &tokens.get(1); // try to get option (tokens[1])
    let command = if let Token::Command(cmd) = &tokens[0] {
        //let options = if let Token::Value(val) = &tokens[1]{
        //println!("{}", cmd);
        match cmd.as_str() {
            "Help" => {
                //println!("checkpoint 1");
                Ok(MyCommand::Help)
            }
            "Display" => Ok(MyCommand::Display),
            "ProspectClients" => Ok(MyCommand::ProspectClients),
            "SellToCustomer" => Ok(MyCommand::SellToCustomer(None)),
            "DeliverToCustomer" => Ok(MyCommand::DeliverToCustomer(None)),
            "ProspectSupplier" => Ok(MyCommand::ProspectSupplier),
            "BuyComponents" => {
                match option {
                    Some(opt) => Ok(MyCommand::BuyComponents(Some({
                        let options = if let Token::Value(val) = &tokens[1] {
                            val
                            }
                            else{
                            ""
                        };
                        options.to_string()
                    }))),
                    None => {
                        //println!("wooooooooo");
                        Err("Please enter a number between 0 and 10".to_string())
                    }
                }
                //Ok(MyCommand::BuyComponents(Some(val.to_string())))
            }
            "ProduceProduct" => Ok(MyCommand::ProduceProduct),
            "RentOffice" => {
                match option {
                    Some(opt) => Ok(MyCommand::RentOffice(Some({
                        let options = if let Token::Value(val) = &tokens[1] {
                            val
                            }
                            else{
                            ""
                        };
                        options.to_string()
                    }))),
                    None => {
                        Err("Please give the building you want (Office/Workshop/Storage)".to_string())
                    }
                }
            },
            "FurnishOffice" => {
                match option {
                    Some(opt) => Ok(MyCommand::FurnishOffice(Some({
                        let options = if let Token::Value(val) = &tokens[1] {
                            val
                        }
                        else{
                            ""
                        };
                        options.to_string()
                    }))),
                    None => {
                        Err("Please give the building you want to furnish (Office/Workshop/Storage)".to_string())
                    }
                }
            },
            "ProspectProfiles" => {
                match option{
                    Some(opt) => Ok(MyCommand::ProspectProfiles(Some({
                        let get = |i| match tokens.get(i) {
                            Some(Token::Value(val)) => val,
                            _ => "",
                        };
                        let option_one   = get(1);      // at least one job provided
                        let option_two   = get(2);      // 2 jobs, if not then ""
                        let option_three = get(3);      // 3, if not then ""
                        let option_four = get(4);       // quick check to see if user provided more than 3
                        if option_four != ""{
                            return Err("Please give 3 profiles".to_string());
                        }
                        let full_str = format!("{} {} {}", option_one, option_two, option_three); // "Commercial Commercial Commercial"
                        full_str
                    }))),
                    None =>{
                        Err("Please give 3 profiles".to_string())
                    }
                }
            },
            "HireProfile" => {
                match option{
                    Some(opt) => Ok(MyCommand::HireProfile(Some({
                        let options = if let Token::Value(val) = &tokens[1] {
                            val
                        }
                        else{
                            ""
                        };
                        options.to_string()
                    }))),
                    None =>{
                        Err("Please give a profile to hire".to_string())
                    }
                }
            },
            "NextMonth" =>{
                Ok(MyCommand::NextMonth)
            }
            "Exit" => Ok(MyCommand::Exit),
            _ => {
                Err("Not a command".to_string()) // reached
            }
        }
        /*}
        else{
            Err("jsp".to_string())
        };
        options
        */
    }
    else{
        Err("Error".to_string()) // never reached
    };
    command
    //Err("error".to_string())
}

fn red_error(message: &str){
    println!("{}", format!("{}", message).red());
}

// files import (src/structs_enum_api)
mod structs_enums_api;
use structs_enums_api::building::*;
use structs_enums_api::commercial::*;
use structs_enums_api::company::*;
use structs_enums_api::customer::*;
use structs_enums_api::human_resources::*;
use structs_enums_api::logistics_agent::*;
use structs_enums_api::marketing_manager::*;
use structs_enums_api::office_manager::*;
use structs_enums_api::production_agent::*;
use structs_enums_api::purchasing_manager::*;
use structs_enums_api::quality_manager::*;
use structs_enums_api::service_director::*;
use structs_enums_api::supplier::*;
use structs_enums_api::team_manager::*;
use structs_enums_api::worker::*;
mod help;
use crate::help::*;
use crate::structs_enums_api::building;




fn main() -> Result<()> {

    // ---------------------------------------------------------------------------------------
    // GAME START CONDITIONS
    let mut exail = Company {
        money: INITIAL_MONEY,
        monthly_costs: (OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST
                        + PURCHASING_MANAGER_SALARY+LOGISTICS_AGENT_SALARY+PRODUCTION_AGENT_SALARY+HUMAN_RESOURCES_SALARY+COMMERCIAL_SALARY) as usize,
        buildings: {
            vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Building::new(BuildingCategory::Office, true, Vec::new(), 10+30, 50+30, 1, 320, 800),
                Building::new(BuildingCategory::Workshop, true, Vec::new(), 50, 200, 1, 200, 800),
                Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, 200, 800)                
            ]},
        profiles: Vec::new(),
        workers: {
            vec![
                Rc::new(RefCell::new(Worker::new(1, WorkerEnum::PurchasingManager(PurchasingManager{status: PurchasingManagerStatus::Free, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(2, WorkerEnum::LogisticsAgent(LogisticsAgent{status: LogisticsAgentStatus::Free, busy_for:0, storage: None})))),
                Rc::new(RefCell::new(Worker::new(3, WorkerEnum::ProductionAgent(ProductionAgent{status: ProductionAgentStatus::Free, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(4, WorkerEnum::HumanResources(HumanResources{status: HumanResourcesStatus::Free, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(5, WorkerEnum::Commercial(Commercial{status: CommercialStatus::Free, busy_for: 0}))))
            ]},
        storages:Vec::new(),
        customers: Vec::new(),
        suppliers: RefCell::new(Vec::new()),
        months_passed: 0,
    };
    exail.buildings[0].workers.push(exail.workers[0].clone());
    exail.buildings[2].workers.push(exail.workers[1].clone());
    exail.buildings[1].workers.push(exail.workers[2].clone());
    exail.buildings[0].workers.push(exail.workers[3].clone());
    exail.buildings[0].workers.push(exail.workers[4].clone());
    //--
    // on relie le (meme) storage a la liste des batiments, a la liste des storage, et a l'agent logistique :
    let storage = Rc::new(RefCell::new(Storage{storage_left: STORAGE_MAXIMUM_SPACE, products: 0, components: 0, is_assigned: false}));
    let bc = BuildingCategory::Storage(Some(storage.clone()));
    let al = LogisticsAgent{status: LogisticsAgentStatus::Free, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Rc::new(RefCell::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings[2].workers.push(worker_al.clone());
    exail.buildings[2].category = bc;
    exail.storages.push(storage.clone());
    //println!("{}", exail.buildings[2]);
    exail.workers[1] = worker_al;
    storage.borrow_mut().is_assigned = true;



    let commercial = exail.search_worker(WorkerEnum::Commercial(Commercial{status: CommercialStatus::Free, busy_for: 0}));
    //println!("{:?}", commercial);
    match &commercial {
        Some(aaa) => {},//println!("commercial found"),
        None => {},//println!("commercial not found"),
    }
    if let WorkerEnum::Commercial(c) = &commercial.unwrap().borrow().job {
        // you are a Commercial in this scope
        let mut client = c.prospect();
        //println!("oiu");
        //println!("{:?}", client);
        // println!("{}", exail.customers[0]);
        c.sell(&mut client, exail.months_passed);
        exail.customers.push(client); // obligé de sell puis push parce que push prend la pleine pro de client
        //println!("{:?}", exail.customers[0]);
    }

    // new way
    if let Some(hr) = exail.get_human_resources() {
        let lst_profiles_wanted = vec![
            WorkerEnum::OfficeManager(OfficeManager {
                status: OfficeManagerStatus::Free,
                busy_for: 0,
            }),
            WorkerEnum::MarketingManager(MarketingManager {
                status: MarketingManagerStatus::Free,
                busy_for: 0,
            }),
        ];
        #[cfg(FALSE)]
        if let WorkerEnum::HumanResources(hr) = &hr.borrow().job{
            let profiles_wanted = hr.prospect(lst_profiles_wanted);
            let mut lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
            let mut lst2: Vec<Profile> = Vec::new();
            for profile in profiles_wanted.unwrap() {
                let tmp = hr.hire(&profile, &exail.buildings).unwrap();
                lst2.push(profile);
                lst.push(Rc::new(RefCell::new(tmp)));
                exail.workers.extend(lst.clone()); // or append(&mut lst)
                exail.profiles.extend(lst2.clone());
                // crash if try to use hr after this line
                // i'm cloning because it's debug and all of this will be deleted (21/11/2025)
            }
        }   
    }

    if let Some(om) = exail.get_office_manager() {
        if let WorkerEnum::OfficeManager(om) = &om.borrow().job{
            let new_build = om.rent(BuildingCategory::Office, &mut exail.money);
            let test = new_build.unwrap();
            //println!("{}", test);
            exail.buildings.push(test);
        }
        
    }
    if let Some(om) = exail.get_office_manager() {
        if let WorkerEnum::OfficeManager(om) = &om.borrow().job{
            for office in &mut exail.buildings {
                if office.is_furnished == false {
                    om.furnish(office, &mut exail.money);
                }
            }
        }
    }

    println!();
    println!();
    println!();
    // to be deleted
    /* STORAGE DEBUG
    for storage in &exail.storages {
        println!("@@@@@@@ {}", storage.borrow());
    }

    if let Some(la) = exail.get_logistics_agent() {
        println!("546{:?}", la.borrow());
        la.borrow().store(0, 6);
        println!("--- {:?}", la.borrow().storage.clone().unwrap());
    }
    if let BuildingCategory::Storage(storage) = &exail.buildings[2].category {
        println!("---/ {}", storage.as_ref().unwrap().borrow());
    }
    for storage in &exail.storages {
        println!("@@@@@@@ {}", storage.borrow());
    }
    println!("---- {}", exail.get_free_storage().unwrap().borrow());
    let quantity = {
        let client = exail.get_customer().unwrap();
        client.order.as_ref().unwrap().quantity
    };
    println!("client asking for {} but we have 6", quantity);
    let products = exail.get_products(quantity).unwrap();       // random (deliberate) panic
    if let Some(c) = exail.get_commercial(){
        let money = c.borrow().deliver(exail.get_customer().unwrap(), products, 546).unwrap();
        exail.money += money as isize;
    }
    */
    println!();
    println!();
    for storage in &exail.storages {
        println!("@@@@@@@ {}", storage.borrow());
    }
    println!();
    exail.store_components(4);
    println!();
    exail.store_products(15);
    println!();
    for storage in &exail.storages {
        println!("@@@@@@@ {}", storage.borrow());
    }


    print!("\x1B[2J\x1B[1;1H"); // "clear" screen
    println!("{}", exail);
    //println!("{:?}", exail.profiles);
    

    // RUSTYLINE ---------------------------------------------------------------------------------------
    let mut rl = DefaultEditor::new()?;
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let tokens_lst = tokenize_input(&line); // [ Token{Command("Help")} ]
                let result = validate(tokens_lst);
                if let Ok(command) = result {
                    match command {
                        MyCommand::Help => {
                            println!("{}", help());
                        }
                        MyCommand::Display => {
                            println!("{}", exail);
                        }
                        MyCommand::ProspectClients => {
                            let worker = exail.get_commercial();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::Commercial(commercial) = &mut w.job {
                                        commercial.status = CommercialStatus::ProspectClients;
                                        commercial.busy_for = COMMERCIAL_PROSPECT_TIME;
                                    }
                                }
                                None => red_error("No commercial available"),
                            }
                        }
                        MyCommand::SellToCustomer(string) => {
                            let worker = exail.get_commercial();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::Commercial(c) = &mut w.job{
                                        /*
                                        let mut customer = exail.get_free_customer();
                                        match customer {
                                            Some(customer) => {
                                                c.sell(customer, 0);
                                            }
                                            None => {
                                                println!("No customer without order")
                                            }
                                        }
                                        */
                                        // now checking if there is at least one customer without Order :
                                        let check = exail.get_free_customer();
                                        if let Some(_) = check{
                                            c.status = CommercialStatus::SellToCustomer;
                                            c.busy_for = COMMERCIAL_SELL_TIME;
                                        }
                                        else{
                                            red_error("No customers without order")
                                        }
                                    }
                                }
                                None => red_error("No commercial available"),
                            }
                        }
                        MyCommand::DeliverToCustomer(string) => {
                            let worker = exail.get_commercial();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::Commercial(commercial) = &mut w.job {
                                        if let Some(_) = exail.get_customer() {
                                            // now checking if there is at least one customer with an Order
                                            commercial.status = CommercialStatus::DeliverToCustomer;
                                            commercial.busy_for = COMMERCIAL_DELIVER_TIME;
                                        } else {
                                            red_error("No Customer with an Order");
                                        }
                                    }
                                }
                                None => red_error("No commercial available"),
                            }
                        }
                        MyCommand::ProspectSupplier => {
                            let worker = exail.get_purchasing_manager();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::PurchasingManager(pm) = &mut w.job {
                                        pm.status = PurchasingManagerStatus::ProspectSupplier;
                                        pm.busy_for = PURCHASING_MANAGER_PROSPECT_TIME;
                                    }
                                }
                                None => red_error("No PurchasingManager available")
                            }
                        }
                        MyCommand::BuyComponents(string) => {
                            let mut quantity_wanted = 0;
                            match string {
                                Some(string) => {
                                    quantity_wanted = match string.parse() {
                                        Ok(quantity) => quantity,
                                        Err(_) => 11    // will trigger an err after
                                    };
                                }
                                None => {}
                            }
                            let worker = exail.get_purchasing_manager();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::PurchasingManager(pm) = &mut w.job {
                                        let eligible_supplier = exail.get_supplier(quantity_wanted);
                                        match eligible_supplier{
                                            Some(_)=>{
                                                if quantity_wanted as isize *COMPONENT_PRICE > exail.money{
                                                    red_error("Not enough money to buy the amount of Components you specified");
                                                }
                                                else{
                                                    pm.status = PurchasingManagerStatus::BuyComponents(quantity_wanted);
                                                    pm.busy_for = PURCHASING_MANAGER_BUY_TIME;
                                                }
                                            }
                                            None => red_error("No suppliers available for the quantity you specified")
                                        }                                        
                                    }
                                }
                                None => red_error("No PurchasingManager available")
                            }
                        }
                        MyCommand::ProduceProduct =>{
                            let worker = exail.get_production_agent();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::ProductionAgent(pa) = &mut w.job {
                                        if exail.can_store_products(PRODUCT_SIZE) {
                                            if exail.can_get_components(PRODUCTION_AGENT_COMPONENTS_NEEDED){
                                                pa.status = ProductionAgentStatus::ProduceProduct;
                                                pa.busy_for = PRODUCTION_AGENT_PRODUCE_TIME;
                                            }
                                            else{
                                                red_error("Not enough Components to produce a Product");
                                            }
                                        }
                                        else{
                                            red_error("Not enough storage to store a Product");
                                        }
                                    }
                                }
                                None => red_error("No ProductionAgent available")
                            }
                            /*
                            let pa = exail.get_production_agent();
                            match &pa{
                                Some(pa) =>{
                                    let components = exail.get_components(6);
                                    match components{
                                        Ok(components) =>{
                                            if let WorkerEnum::ProductionAgent(pa) = &pa.borrow().job{
                                                let _ = pa.produce(components);
                                            }
                                        }
                                        Err(err) => println!("{}", err),
                                    }
                                }
                                None => println!("No ProductionAgent available")
                            }
                            */
                        }
                        MyCommand::RentOffice(string) =>{
                            let worker = exail.get_office_manager();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::OfficeManager(om) = &mut w.job {
                                        match string{
                                            Some(string) =>{
                                                let mut money = 0;
                                                let building_category_wanted = match string.as_str(){
                                                    "Office" =>{
                                                        //let office = Building::new(BuildingCategory::Office, false, Vec::new(), OFFICE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST);
                                                        money = OFFICE_MENSUAL_COST;
                                                        Ok(BuildingCategory::Office)
                                                    }
                                                    "Workshop" =>{
                                                        money = WORKSHOP_MENSUAL_COST;
                                                        Ok(BuildingCategory::Workshop)
                                                    }
                                                    "Storage" =>{
                                                        money = STORAGE_MENSUAL_COST;
                                                        Ok(BuildingCategory::Storage(None))
                                                    }
                                                    _ =>{
                                                        Err("Invalid building".to_string())
                                                    }
                                                };
                                                if money as isize > exail.money{
                                                    red_error("You don't have enough money to rent this building");
                                                }
                                                else if let Ok(build) = building_category_wanted{
                                                    om.status = OfficeManagerStatus::RentOffice(build);
                                                    om.busy_for = OFFICE_MANAGER_RENT_TIME;
                                                }
                                                else if let Err(err) = building_category_wanted{
                                                    red_error( &err);
                                                }
                                            }
                                            None =>{
                                                red_error("Please give the building you want (Office/Workshop/Storage)")     // never reached 
                                            }
                                        }
                                    }
                                }
                                None => red_error("No OfficeManager available")
                            }
                            /*
                            let om = exail.get_office_manager();
                            match &om{
                                Some(om) =>{
                                    if let WorkerEnum::OfficeManager(om) = &om.borrow().job{
                                        match string{
                                            Some(string) =>{                                            
                                                let building_category_wanted = match string.as_str(){
                                                    "Office" =>{
                                                        //let office = Building::new(BuildingCategory::Office, false, Vec::new(), OFFICE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST);
                                                        Ok(BuildingCategory::Office)
                                                    }
                                                    "Workshop" =>{
                                                        Ok(BuildingCategory::Workshop)
                                                    }
                                                    "Storage" =>{
                                                        Ok(BuildingCategory::Storage(None))
                                                    }
                                                    _ =>{
                                                        Err("Invalid building".to_string())
                                                    }
                                                };
                                                match building_category_wanted{
                                                    Ok(building_wanted) =>{
                                                        let office = om.rent(building_wanted, &mut exail.money);
                                                        match office{
                                                            Ok(office) => {
                                                                exail.monthly_costs += office.mensual_cost;
                                                                if let BuildingCategory::Storage(storage) = &office.category{
                                                                    exail.storages.push(storage.clone().unwrap());
                                                                    // note that this storage can't store things because it's not furnished (logical)
                                                                }
                                                                exail.buildings.push(office);                                                            
                                                            },
                                                            Err(err) => println!("{}", err)
                                                        }
                                                    }
                                                    Err(err) => println!("{}", err)
                                                }
                                            }
                                            None =>{
                                                println!("Please give the building you want (Office/Workshop/Storage)")     // never reached 
                                            }
                                        }
                                    } // ----
                                    
                                    //let building = om.borrow().rent(office_type, &mut exail.money);
                                }
                                None => println!("No OfficeManager available")
                            }
                            */
                        }
                        MyCommand::FurnishOffice(string) =>{
                            let worker = exail.get_office_manager();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::OfficeManager(om) = &mut w.job {
                                        match string{
                                            Some(string) =>{
                                                let mut money = 0;
                                                let building_category_wanted = match string.as_str(){
                                                    "Office" =>{
                                                        //let office = Building::new(BuildingCategory::Office, false, Vec::new(), OFFICE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST);
                                                        money = OFFICE_ONESHOT_COST;
                                                        Ok(BuildingCategory::Office)
                                                    }
                                                    "Workshop" =>{
                                                        money = WORKSHOP_ONESHOT_COST;
                                                        Ok(BuildingCategory::Workshop)
                                                    }
                                                    "Storage" =>{
                                                        money = STORAGE_ONESHOT_COST;
                                                        Ok(BuildingCategory::Storage(None))
                                                    }
                                                    _ =>{
                                                        Err("Invalid building".to_string())
                                                    }
                                                };
                                                if money as isize > exail.money{
                                                    red_error("You don't have enough money to furnish this building");
                                                }
                                                else if let Ok(build) = building_category_wanted{
                                                    if exail.check_if_office_unfurnished(&build){
                                                        om.status = OfficeManagerStatus::FurnishOffice(build);
                                                        om.busy_for = OFFICE_MANAGER_FURNISH_TIME;
                                                    }
                                                    else{
                                                        red_error("All buildings of the type you specified are already furnished");
                                                    }
                                                }
                                                else if let Err(err) = building_category_wanted{
                                                    red_error(&err);
                                                }
                                            }
                                            None =>{
                                                red_error("Please give the building you want (Office/Workshop/Storage)")     // never reached 
                                            }
                                        }
                                    }
                                }
                                None => red_error("No OfficeManager available")
                            }


                            /* 
                            let om = exail.get_office_manager();
                            match &om{
                                Some(om) =>{
                                    if let WorkerEnum::OfficeManager(om) = &om.borrow().job{
                                        match string{
                                            Some(string) =>{
                                                let building_category_wanted = match string.as_str(){
                                                    "Office" =>{
                                                        //let office = Building::new(BuildingCategory::Office, false, Vec::new(), OFFICE_SPACE_PER_WORKER, OFFICE_MATERIAL_PER_WORKER, 1, OFFICE_MENSUAL_COST, OFFICE_ONESHOT_COST);
                                                        Ok(BuildingCategory::Office)
                                                    }
                                                    "Workshop" =>{
                                                        Ok(BuildingCategory::Workshop)
                                                    }
                                                    "Storage" =>{
                                                        Ok(BuildingCategory::Storage(None))
                                                    }
                                                    _ =>{
                                                        println!("Invalid building");
                                                        Err("Invalid building".to_string())
                                                    }
                                                };
                                                match &building_category_wanted{
                                                    Ok(building_category_wanted) =>{
                                                        let mut found = false;
                                                        for building in &mut exail.buildings{
                                                            if std::mem::discriminant(&building.category) == std::mem::discriminant(building_category_wanted){
                                                                if !building.is_furnished{
                                                                    let result = om.furnish(building, &mut exail.money);
                                                                    match result{
                                                                        Ok(_) => {
                                                                            found = true;    
                                                                            break
                                                                        },
                                                                        Err(err) => {
                                                                            println!("{}", err);
                                                                            break
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        if !found{
                                                            println!("No unfurnished Building for your input");
                                                        }
                                                    }
                                                    Err(_) => {}
                                                }
                                            }
                                            None =>{
                                                println!("Please provide the building you want to furnish (Office/Workshop/Storage)");
                                            }
                                        }
                                    } // -------
                                }
                                None => println!("No OfficeManager available")
                            }
                            */
                        }
                        MyCommand::ProspectProfiles(string) =>{
                            let worker = exail.get_human_resources();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::HumanResources(hr) = &mut w.job {
                                        match string{
                                            Some(string) =>{
                                                let mut workers_wanted: Vec<Job> = Vec::new();
                                                let str_lst:Vec<_> = string.split_whitespace().map(|s| s.to_string()).collect(); // ["Commercial", "Commercial", "Commercial"]
                                                let mut error = false;
                                                for str in str_lst{
                                                    match str.as_str(){
                                                        "TeamManager" =>{
                                                            workers_wanted.push(Job::TeamManager);
                                                        }
                                                        "ServiceDirector" =>{
                                                            workers_wanted.push(Job::ServiceDirector);
                                                        }
                                                        "PurchasingManager" =>{
                                                            workers_wanted.push(Job::PurchasingManager);
                                                        }
                                                        "LogisticsAgent" =>{
                                                            workers_wanted.push(Job::LogisticsAgent);
                                                        }
                                                        "ProductionAgent" =>{
                                                            workers_wanted.push(Job::ProductionAgent);
                                                        }
                                                        "QualityManager" =>{
                                                            workers_wanted.push(Job::QualityManager);
                                                        }
                                                        "HumanResources" =>{
                                                            workers_wanted.push(Job::HumanResources);
                                                        }
                                                        "OfficeManager" =>{
                                                            workers_wanted.push(Job::OfficeManager);
                                                        }
                                                        "Commercial" =>{
                                                            workers_wanted.push(Job::Commercial);
                                                        }
                                                        "MarketingManager" =>{
                                                            workers_wanted.push(Job::MarketingManager);
                                                        }
                                                        _ => {
                                                            red_error("One of the job provided is invalid");
                                                            error = true;
                                                            break
                                                        }
                                                    }
                                                }
                                                println!("{}", workers_wanted.len());
                                                if workers_wanted.len() > HUMAN_RESOURCES_MAX_PROFILES || workers_wanted.len() == 0 {
                                                    red_error("Too much or not enough profiles");
                                                    error = true;
                                                }
                                                if !error{
                                                    hr.status = HumanResourcesStatus::ProspectProfiles(workers_wanted);
                                                    hr.busy_for = HUMAN_RESOURCES_PROSPECT_TIME;
                                                }
                                            }
                                            None =>{
                                                red_error("Please provide between 1 and 3 jobs to hire")
                                            }
                                        }
                                    }
                                }
                                None => red_error("No HumanResources available")
                            }



                            



                            /*
                            let hr = exail.get_human_resources();
                            match &hr{
                                Some(hr)=>{
                                    match string{
                                        Some(string) =>{
                                            let mut workers_wanted: Vec<WorkerEnum> = Vec::new();
                                            let str_lst:Vec<_> = string.split_whitespace().map(|s| s.to_string()).collect(); // ["Commercial", "Commercial", "Commercial"]
                                            let mut error = false;
                                            for str in str_lst{
                                                match str.as_str(){
                                                    "TeamManager" =>{
                                                        workers_wanted.push(WorkerEnum::TeamManager(TeamManager { status: TeamManagerStatus::Free, busy_for:0, services:Vec::new(), under_team:Vec::new() }));
                                                    }
                                                    "ServiceDirector" =>{
                                                        workers_wanted.push(WorkerEnum::ServiceDirector(ServiceDirector { status: ServiceDirectorStatus::Free, busy_for:0, services:Vec::new()}));
                                                    }
                                                    "PurchasingManager" =>{
                                                        workers_wanted.push(WorkerEnum::PurchasingManager(PurchasingManager { status: PurchasingManagerStatus::Free, busy_for:0 }));
                                                    }
                                                    "LogisticsAgent" =>{
                                                        workers_wanted.push(WorkerEnum::LogisticsAgent(LogisticsAgent { status: LogisticsAgentStatus::Free, busy_for:0, storage:None}));
                                                    }
                                                    "ProductionAgent" =>{
                                                        workers_wanted.push(WorkerEnum::ProductionAgent(ProductionAgent { status: ProductionAgentStatus::Free, busy_for:0 }));
                                                    }
                                                    "QualityManager" =>{
                                                        workers_wanted.push(WorkerEnum::QualityManager(QualityManager { status: QualityManagerStatus::Free, busy_for:0 }));
                                                    }
                                                    "HumanResources" =>{
                                                        workers_wanted.push(WorkerEnum::HumanResources(HumanResources { status: HumanResourcesStatus::Free, busy_for:0 }));
                                                    }
                                                    "OfficeManager" =>{
                                                        workers_wanted.push(WorkerEnum::OfficeManager(OfficeManager { status: OfficeManagerStatus::Free, busy_for:0 }));
                                                    }
                                                    "Commercial" =>{
                                                        workers_wanted.push(WorkerEnum::Commercial(Commercial { status: CommercialStatus::Free, busy_for:0 }));
                                                    }
                                                    "MarketingManager" =>{
                                                        workers_wanted.push(WorkerEnum::MarketingManager(MarketingManager { status: MarketingManagerStatus::Free, busy_for:0 }));
                                                    }
                                                    _ => {
                                                        println!("One of the job provided is invalid");
                                                        error = true;
                                                        break
                                                    }
                                                }
                                            }
                                            if !error{
                                                let profiles = hr.borrow().prospect(workers_wanted);
                                                match profiles{
                                                    Ok(profiles) =>{
                                                        exail.profiles.extend(profiles);
                                                    }
                                                    Err(err) =>{
                                                        println!("{}", err);
                                                    }
                                                }
                                            }
                                        }
                                        None =>{
                                            println!("Please provide between 1 and 3 jobs to hire")
                                        }
                                    }
                                }
                                None =>{
                                    println!("No HumanResources available")
                                }
                            }
                            */
                        }
                        MyCommand::HireProfile(string) =>{
                            let worker = exail.get_human_resources();
                            match worker {
                                Some(worker) => {
                                    let mut w = worker.borrow_mut();
                                    if let WorkerEnum::HumanResources(hr) = &mut w.job {
                                        match string{
                                            Some(string) =>{
                                                let job = match string.as_str(){
                                                    "TeamManager" => Some(Job::TeamManager),
                                                    "ServiceDirector" => Some(Job::ServiceDirector),
                                                    "PurchasingManager" => Some(Job::PurchasingManager),
                                                    "LogisticsAgent" => Some(Job::LogisticsAgent),
                                                    "ProductionAgent" => Some(Job::ProductionAgent),
                                                    "QualityManager" => Some(Job::QualityManager),
                                                    "HumanResources" => Some(Job::HumanResources),
                                                    "OfficeManager" => Some(Job::OfficeManager),
                                                    "Commercial" => Some(Job::Commercial),
                                                    "MarketingManager" => Some(Job::MarketingManager),
                                                    _ => {
                                                        red_error("One of the job provided is invalid");
                                                        None
                                                    }
                                                };
                                                match job{
                                                    Some(job)=>{
                                                        let check = exail.get_profile(string);
                                                        match check{
                                                            Some(oui) =>{
                                                                if exail.can_attribute_profile_to_office(oui.0){
                                                                    hr.status = HumanResourcesStatus::HireProfile(oui.0.potential_job.clone());
                                                                    hr.busy_for = HUMAN_RESOURCES_HIRE_TIME;
                                                                }
                                                                else{
                                                                    red_error("Can't hire this Profile as there is no adequate Office available");
                                                                }
                                                                
                                                            }
                                                            None => {
                                                                red_error("This profile's Job is not in the Company's Profile list")
                                                            }
                                                        }
                                                    }
                                                    None =>{}
                                                }

                                                
                                            }
                                            None =>{

                                            }
                                        }
                                        //hr.status = HumanResourcesStatus::HireProfile(());
                                        //hr.busy_for = HUMAN_RESOURCES_HIRE_TIME;
                                    }
                                }
                                None => red_error("No HumanResources available")
                            }










                            /*
                            let hr = exail.get_human_resources();
                            match &hr{
                                Some(hr)=>{
                                    match string{
                                        Some(string) =>{
                                            let profile = exail.get_profile(string);
                                            match profile{
                                                Some((profile, index))=>{
                                                    let worker = hr.borrow().hire(profile, &exail.buildings);
                                                    match worker{
                                                        Ok(worker)=>{
                                                            let ptr = Rc::new(RefCell::new(worker));
                                                            // now, let's remove that profile from the Company Profile's list
                                                            let result = exail.attribute_worker_to_office(ptr.clone());
                                                            match result{
                                                                Ok(_) =>{
                                                                    exail.workers.push(ptr.clone()); // adding worker to the Company Worker's list
                                                                    exail.profiles.remove(index); // no panic for sure at this point of code
                                                                }
                                                                Err(err) => {
                                                                    println!("{}", err);
                                                                }
                                                            }
                                                        }
                                                        Err(err) =>{
                                                            println!("{}", err);
                                                        }
                                                    }
                                                }
                                                None => {
                                                    println!("This job is not in the Profile list");
                                                }
                                            }
                                        }
                                        None =>{
                                            println!("Please provide a job to hire")
                                        }
                                    }
                                }
                                None =>{
                                    println!("No HumanResources available")
                                }
                            }
                            */
                        }
                        MyCommand::NextMonth =>{
                            //exail.months_passed+=1;
                            print!("\x1B[2J\x1B[1;1H"); // "clear" screen
                            exail.next_month();
                            if exail.money < 0{
                                println!();
                                println!("{}", format!("{}", "You lost !").red());
                                println!("{}", format!("{}", "Your monthly expenses were higher than your balance, so you are now bankrupt").red());
                                println!("{}", format!("{}", "Here is a recap of the progress made so far by your business :").red());
                                println!("{}", exail);
                                println!();
                                println!("{}", format!("{}", "Thanks for playing !").green());
                                println!();
                                println!();
                                println!("=================================================================");
                                println!();
                                break
                            }
                            println!("{}", exail);
                        }
                        MyCommand::Exit =>{
                            break
                        }
                    }
                }
                else if let Err(err) = result {
                    println!("{}", format!("{}", err).red());
                    //println!("{}", format!("Not a command").red()); // reached
                }
                /*
                match &line {

                }*/
            }
            Err(err) => {
                red_error(&("ReadlineError: ".to_owned() + &err.to_string())); // reached in case of ReadlineError
                match err {
                    ReadlineError::Interrupted => {
                        // CTRL + C
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}
