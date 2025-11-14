use std::{rc::Rc, cell::RefCell}; // smartPointers

// Rustyline (CLI)
use rustyline::error::ReadlineError;
use rustyline::{DefaultEditor, Result};
use colorize::AnsiColor;

enum MyCommand{
    // command(Option<T>) ?
    Help,
    Display,
    ProspectClients,
    SellToCustomer(Option<String>),
    DeliverToCustomer(Option<String>),
    ProspectSupplier,
    BuyComponents(Option<String>),
    StoreComponents,
    StoreProducts,
    ProduceProduct,
    RentOffice(Option<String>),
    FurnishOffice(Option<String>),
    ProspectProfiles(Option<String>),
    HireProfiles(Option<String>),
    NextMonth,
    Exit,
}

enum Token{
    Command(String),
    Value(String)
}

fn tokenize_input(input: &str) -> Vec<Token>{
    // command value(s)
    // for eg:
    // ProspectClients 
    // ProspectProfiles Commercial,OfficeManager
    let str_tokens: Vec<_> = input.split(' ').collect();
    let mut tokens = Vec::new();
    for(index, token) in str_tokens.iter().enumerate(){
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

fn validate(tokens: Vec<Token>) -> std::result::Result<MyCommand, String>{
    if tokens.len() == 0{
        return Err("write something".to_string()); // never reached (????)
    }
    let option=&tokens.get(1);  // try to get option (tokens[1])
    let command = if let Token::Command(cmd) = &tokens[0] {
        //let options = if let Token::Value(val) = &tokens[1]{       
            //println!("{}", cmd);
            match cmd.as_str(){            
                "Help" => {
                    //println!("checkpoint 1");
                    Ok(MyCommand::Help)
                }
                "Display" => {
                    Ok(MyCommand::Display)
                }
                "ProspectClients" => {
                    Ok(MyCommand::ProspectClients)
                }
                "SellToCustomer" => {
                    Ok(MyCommand::SellToCustomer(None))
                }
                "DeliverToCustomer" => {
                    Ok(MyCommand::DeliverToCustomer(None))
                }
                "ProspectSupplier" => {
                    Ok(MyCommand::ProspectSupplier)
                }
                "BuyComponents" => {                    
                    match option{
                        Some(opt) => Ok(MyCommand::BuyComponents(Some({
                            let options = if let Token::Value(val) = &tokens[1]{
                                val
                            }
                            else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            println!("wooooooooo");
                            Err("Please enter a number between 0 and 10".to_string())
                        } 
                    }
                    //Ok(MyCommand::BuyComponents(Some(val.to_string())))
                }
                "StoreComponents" => {
                    Ok(MyCommand::StoreComponents)
                }
                "StoreProducts" => {
                    Ok(MyCommand::StoreProducts)
                }
                "ProduceProduct" => {
                    Ok(MyCommand::ProduceProduct)
                }
                "RentOffice" => {
                    Ok(MyCommand::RentOffice(None))
                }
                "FurnishOffice" => {
                    Ok(MyCommand::FurnishOffice(None))
                }
                "ProspectProfiles" => {
                    Ok(MyCommand::ProspectProfiles(None))
                }
                "HireProfiles" => {
                    Ok(MyCommand::HireProfiles(None))
                }
                "Exit" => {
                    Ok(MyCommand::Exit)
                }
                _ =>{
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




fn main() -> Result<()> {
    /*
    /*
    let office = BuildingCategory::OpenSpace;
    let mut entrepot = Building::new(office, vec![], 1, 2, 3, 4, 7);

    let office = BuildingCategory::Storage(None);

    let mut entrepot = Building::new(office, vec![], 1, 2, 3, 4, 7);
    println!("aaa");*/

    // test office API/display
    let worker0 = Worker::new(1, WorkerEnum::LogisticsAgent(LogisticsAgent));
    let mut patate = Building::new(BuildingCategory::Storage(None), false, vec![worker0],12,12,12,12,12);
    // println!("{:?}", patate);
    // println!("{}", patate);

    let worker1 = Worker::new(1, WorkerEnum::LogisticsAgent(LogisticsAgent));

    let director1 = Worker::new_director(2, vec![JobService::General]);
    let manager1 = Worker::new_manager(1, vec![JobService::Operations], vec![WorkerEnum::Commercial(Commercial)]);
    //println!("{:?}", director1);
    //println!("{:?}", manager1);
    println!("{}", director1);
    println!("{}", manager1);

    // ----------------------------------
    let commercial1: Commercial = Commercial {}; // hardcodé en fait
    let commercial2 = Worker::new(5, WorkerEnum::Commercial((Commercial)));
    {
        // en vrai ça marche mais faut écrire un pavé dans impl Worker
        // donc soit ça soit if let
        let araar = commercial2.prospect();
        println!();
        println!("{}", commercial2);
        println!("{}", araar);
        println!();
    }
    if let WorkerEnum::Commercial(commercial) = commercial2.job {
        let ttt = commercial.prospect();
    } // bonne facon de faire 
    // ------
    let commercial3 = Worker::new(5, WorkerEnum::Commercial(Commercial));
    if let WorkerEnum::Commercial(commercial) = &commercial3.job {
        let yyy = commercial.prospect();
    } // bonne facon de faire avec ref
    /*
    let client1 = match commercial1{
        WorkerEnum::Commercial(commercial1) => Commercial::prospect(),
        _ => Customer::new(0, Vec::new()),
    };*/
    let mut client1 = commercial1.prospect();
    println!("{:?}", client1);
    commercial1.sell(&mut client1, 0);
    println!("{}", client1);
    let a = commercial1.deliver(&mut client1, Vec::new(), 50);
    println!("{}", client1);
    println!("{:?}", a);

    // test stockage ---------------------------------------
    let ouvrier = Worker::new(5, WorkerEnum::LogisticsAgent((LogisticsAgent)));
    let mut entrepot = Building::new(BuildingCategory::Storage((None)), false, vec![ouvrier], 6,6,6,6,6);
    /*
    // attention changement de type de warehouse, cette ligne va peut etre crash quand tu decommente :
    if let WorkerEnum::LogisticsAgent(ref logistic_agent) = ouvrier.job{
        if let BuildingCategory::Storage(Some(ref mut storage)) = entrepot.category{
            println!("{:?}", storage);
        }
        // let verif = logistic_agent.store(vec![Component{}], vec![Product{}], entrepot.category);
        // println!("{:?}", entrepot);
        // println!("{:?}", verif);
    }
    */
    if let BuildingCategory::Storage(Some(ref mut storage)) = entrepot.category {
        storage.products.push(Product);
        storage.products.push(Product);
        storage.components.push(Component);
        storage.components.push(Component);
        storage.components.push(Component);
        println!("Products: {:?}", storage.products);
        println!("Components: {:?}", storage.components);
        println!("{}", storage);
    }

    // test HR -------------------------------
    let mut hr = Worker::new(456, WorkerEnum::HumanResources(HumanResources));
    let mut hr_wanted = vec![WorkerEnum::QualityManager(QualityManager)];
    if let WorkerEnum::HumanResources(hum) = &hr.job {
        match hum.prospect(hr_wanted) {
            Ok(profils) => {
                /*
                // profil_ref est une référence vers le Profile dans le Vec, pas de move
                let profil_ref = &profils[0];
                // pour lire le WorkerEnum à l'intérieur sans le déplacer :
                println!("Premier profil: {:?}", &profil_ref.potential_job);
                // ...utiliser profil_ref en lecture uniquement...
                let marchepas = Profile{potential_job:WorkerEnum::QualityManager(QualityManager)};
                match hum.hire(profil_ref, vec![Building::new(BuildingCategory::Office, true, Vec::new(), 78, 78, 78, 78, 78)]){
                    Ok(rrr) => {
                        println!("{}", rrr);
                    }
                    Err(str) =>{
                        println!("{}", str);
                    }
                }
                */
                for profil in profils{
                    match hum.hire(profil, &vec![Building::new(BuildingCategory::Office, true, Vec::new(), 78, 78, 78, 78, 78)]){
                        Ok(rrr) => {
                            println!("{}", rrr);
                        }
                        Err(str) =>{
                            println!("{}", str);
                        }
                    }
                }
            }
            Err(e) => {
                println!("Erreur lors du recrutement: {}", e);
            }
        }
    }
    */

    // --------------------------------------------------------------------------------------- 
    // GAME START CONDITIONS
    let mut exail = Company{
        money: INITIAL_MONEY,
        monthly_costs: (OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST) as usize,
        buildings: {
            vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Building::new(BuildingCategory::Office, true, Vec::new(), 10+30, 50+30, 1, 320, 800),
                Building::new(BuildingCategory::Workshop, true, Vec::new(), 50, 200, 1, 200, 800),
                Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, 200, 800)                
            ]},
        profiles: Vec::new(),
        workers:{
            vec![
                Rc::new(RefCell::new(Worker::new(1, WorkerEnum::PurchasingManager(PurchasingManager{is_busy: false, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(2, WorkerEnum::LogisticsAgent(LogisticsAgent{is_busy: false, busy_for:0, storage: None})))),
                Rc::new(RefCell::new(Worker::new(3, WorkerEnum::ProductionAgent(ProductionAgent{is_busy: false, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(4, WorkerEnum::HumanResources(HumanResources{is_busy: false, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(5, WorkerEnum::Commercial(Commercial{is_busy: false, busy_for: 0}))))
            ]},
        storages:Vec::new(),
        customers: Vec::new(),
        suppliers: Vec::new(),
        months_passed: 0            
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
    let al = LogisticsAgent{is_busy: false, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Rc::new(RefCell::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings[2].workers.push(worker_al.clone());
    exail.buildings[2].category = bc;
    exail.storages.push(storage);
    println!("{}", exail.buildings[2]);
    exail.workers[1] = worker_al;



    let commercial = exail.search_worker(WorkerEnum::Commercial(Commercial{is_busy: false, busy_for: 0}));
    println!("{:?}", commercial);
    match &commercial{
        Some(aaa) => println!("commercial found"),
        None => println!("commercial not found")
    }
    if let WorkerEnum::Commercial(c) = &commercial.unwrap().borrow().job {
        // you are a Commercial in this scope
        let mut client = c.prospect();
        //println!("oiu");
        println!("{:?}", client);
        // println!("{}", exail.customers[0]);
        c.sell(&mut client, exail.months_passed);
        exail.customers.push(client); // obligé de sell puis push parce que push prend la pleine pro de client
        println!("{:?}", exail.customers[0]);
    }

    // new way
    if let Some(hr) = exail.get_human_resources(){
        let lst_profiles_wanted = vec![WorkerEnum::OfficeManager(OfficeManager{is_busy: false, busy_for: 0}), WorkerEnum::MarketingManager(MarketingManager{is_busy: false, busy_for: 0})];
        let profiles_wanted = hr.borrow().prospect(lst_profiles_wanted);
        let mut lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut lst2: Vec<Profile> = Vec::new();
        for profile in profiles_wanted.unwrap(){
            let tmp = hr.borrow().hire(&profile, &exail.buildings).unwrap();
            lst2.push(profile);
            lst.push(Rc::new(RefCell::new(tmp)));
        }
        exail.workers.extend( lst); // or append(&mut lst)
        exail.profiles.extend(lst2);
        // crash if try to use hr after this line        
    }

    
    /* Lionel :
    let human = exail.search_worker(WorkerEnum::HumanResources(HumanResources));
    println!("{:?}", human);
    let mut new_workers = if let Some(worker) = human { // 3
        let new_workers = if let WorkerEnum::HumanResources(ref hr) = worker.job { // 2
            // you are a HR in this scope
            let lst_profiles_wanted = vec![WorkerEnum::OfficeManager(OfficeManager), WorkerEnum::MarketingManager(MarketingManager)];
            let new_workers = if let Ok(profiles_wanted) = hr.prospect(lst_profiles_wanted) { // 1
                let mut new_workers = Vec::new();
                for profile in &profiles_wanted {
                    if let Ok(hired_worker) = hr.hire(profile, &exail.buildings) {
                        new_workers.push(Rc::new(hired_worker));
                    }
                    // exail.profiles.push(profile);                    
                }
                new_workers
            } else { // 1
                Vec::new()
            };
            new_workers
        } else { // 2
            Vec::new()
        };
        new_workers
    } else { // 3
        Vec::new()
    };
    exail.workers.append(&mut new_workers);
    */

    if let Some(om) = exail.get_office_manager(){
        let new_build = om.borrow().rent(BuildingCategory::Office, &mut exail.money);
        let test = new_build.unwrap();
        println!("{}", test);
        exail.buildings.push(test);
    }
    if let Some(om) = exail.get_office_manager(){
        for office in &mut exail.buildings{
            if office.is_furnished == false{
                om.borrow().furnish(office, exail.money);
            }
        }
    }

    println!();
    println!();
    println!();
    // to be deleted
    for storage in &exail.storages{
        println!("@@@@@@@ {}", storage.borrow());
    }

    if let Some(la) = exail.get_logistics_agent(){
        println!("546{:?}", la.borrow());
        la.borrow().store(0, 6);
        println!("--- {:?}", la.borrow().storage.clone().unwrap());
    }
    if let BuildingCategory::Storage(storage) = &exail.buildings[2].category{
        println!("---/ {}", storage.as_ref().unwrap().borrow());
    }
    for storage in &exail.storages{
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

    println!();
    println!();
    for storage in &exail.storages{
        println!("@@@@@@@ {}", storage.borrow());
    }
    println!();
    exail.store_components(4);
    println!();
    exail.store_products(15);
    println!();
    for storage in &exail.storages{
        println!("@@@@@@@ {}", storage.borrow());
    }

    print!("\x1B[2J\x1B[1;1H"); // "clear" screen
    println!("{}", exail);
    //println!("{:?}", exail.profiles);



    /* Me: 
    let exail_clone = exail.clone();    // read
    let human: Option<&Worker> = exail_clone.search_worker(WorkerEnum::HumanResources(HumanResources));
    println!("{:?}", human);
    match human{
        Some(aaa) => println!("lets gooo"),
        None => println!("pas lets goooo")
    }
    if let WorkerEnum::HumanResources(hr) = &human.unwrap().job {
        // you are a HR in this scope
        let lst_profiles_wanted = vec![WorkerEnum::OfficeManager(OfficeManager), WorkerEnum::MarketingManager(MarketingManager)];
        let profiles_wanted = hr.prospect(lst_profiles_wanted);
        for profile in profiles_wanted.unwrap(){
            let tmp = hr.hire(&profile, &exail.buildings).unwrap();
            exail.profiles.push(profile);
            exail.workers.push(tmp.into());
        }
    }

    let pmanager = exail_clone.search_worker(WorkerEnum::PurchasingManager(PurchasingManager));
    println!("{:?}", pmanager);
    if let WorkerEnum::PurchasingManager(pm) = &pmanager.unwrap().job {
        // you are a PurchasingManager in this scope
        let supplier = pm.prospect();
        exail.suppliers.push(supplier);
        let component = pm.buy(6, &mut exail.suppliers[0], &mut exail.money);
        println!("{:?}", exail.money);

        let agent = exail_clone.search_worker(WorkerEnum::LogisticsAgent(LogisticsAgent));
        println!("{:?}", agent);
        if let WorkerEnum::LogisticsAgent(la) = &agent.unwrap().job{
            let test = la.store(component, Vec::new(), &mut exail.buildings[2]);
            match test{
                Ok(aa) => println!("oiu"),
                Err(err) => println!("{}", err),
            }
            if let BuildingCategory::Storage(storage) = &exail.buildings[2].category{ // ah bon
                println!("{}", storage.clone().unwrap());
            }
        }
    }
    */
    

    // RUSTYLINE ---------------------------------------------------------------------------------------
    let mut rl = DefaultEditor::new()?;
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let tokens_lst = tokenize_input(&line); // [ Token{Command("Help")} ]
                let result = validate(tokens_lst); 
                if let Ok(command) = result{
                    match command{
                        MyCommand::Help => {
                            println!("{}", help());
                        }
                        MyCommand::Display =>{
                            println!("{}", exail);
                        }
                        MyCommand::ProspectClients =>{
                            let commercial = exail.get_commercial();
                            match &commercial{
                                Some(commercial) =>{
                                    exail.customers.push(commercial.borrow().prospect())
                                }
                                None => println!("No commercial available")
                            }
                        }
                        MyCommand::SellToCustomer(string) => {
                            let commercial = exail.get_commercial();
                            match &commercial{
                                Some(commercial) =>{
                                    let mut customer = exail.get_free_customer();
                                    match customer{
                                        Some(customer) =>{
                                            commercial.borrow().sell(customer, 0);
                                        }
                                        None =>{
                                            println!("No customer without order")
                                        }
                                    }
                                }
                                None => println!("No commercial available")
                            }
                        }
                        MyCommand::DeliverToCustomer(string) => {
                            let mut products = 0;
                            let commercial = exail.get_commercial();
                            let mut commercial_exists = false;
                            let mut customer_exists = false;
                            match &commercial{
                                Some(commercial) =>{
                                    commercial_exists = true;
                                    let customer = exail.get_customer();
                                    // a customer with orders
                                    match customer{
                                        Some(customer) =>{
                                            match &customer.order{
                                                Some(order) =>{
                                                    customer_exists = true;
                                                    products = order.quantity;
                                                }
                                                None =>{
                                                    // should not happen (because get_customer() check
                                                    // if there is a order in customer)
                                                }
                                            }
                                        }
                                        None =>{
                                            println!("No customer to sell")
                                        }
                                    }
                                }
                                None =>{
                                    println!("No commercial available");

                                }
                            }
                            if commercial_exists && customer_exists{
                                let la = exail.get_logistics_agent();
                                match la{
                                    Some(la) =>{
                                        let products = la.borrow_mut().get_products(products);
                                        match products{
                                            Ok(products) =>{
                                                let customer = exail.get_customer();
                                                // we can safely unwrap because at this point we're sure commercial is a Some()
                                                let delivery = commercial.unwrap().borrow().deliver(customer.unwrap(), products, 0);
                                                match delivery{
                                                    Ok(money) => exail.money += money,
                                                    Err(err) => println!("{}", err)
                                                }
                                            }
                                            Err(err) =>{
                                                println!("{}", err)
                                            }
                                        }
                                    }
                                    None =>{
                                        println!("Can't deliver because no LogisticsAgent available")
                                    }
                                }
                            }
                        }
                        MyCommand::ProspectSupplier =>{
                            let pm = exail.get_purchasing_manager();
                            match &pm{
                                Some(pm) =>{
                                    exail.suppliers.push(pm.borrow().prospect())
                                }
                                None => println!("No PurchasingManager available")
                            }
                        }
                        MyCommand::BuyComponents(string) => {
                            // match-ception
                            match string{
                                Some(string) =>{
                                    let quantity_wanted = match string.parse(){
                                        Ok(quantity) => quantity,
                                        Err(_) => 11    // will trigger an err after
                                    };
                                    let check_storage = exail.can_store_components(quantity_wanted);
                                    let pm = exail.get_purchasing_manager();
                                    match &pm{
                                        Some(pm) =>{
                                            let eligible_supplier = exail.get_supplier(quantity_wanted);
                                            match eligible_supplier{
                                                Some(supplier)=>{
                                                    if check_storage{   // fixed with that i guess... WIP
                                                        let result = pm.borrow().buy(quantity_wanted, supplier); // -10 components
                                                        match result{
                                                            Ok(quantity) =>{
                                                                
                                                                let storage_try = exail.store_components(quantity); // can fail if not enough storage
                                                                match storage_try{
                                                                    Ok(_) => {
                                                                        // buy and store opperation sucess      // if so, supplier still lose 10 components
                                                                        exail.buy(COMPONENT_PRICE*quantity_wanted as isize);
                                                                    }
                                                                    Err(err) => println!("{}", err)
                                                                }
                                                            }
                                                            Err(err) =>{
                                                                println!("{}", err)
                                                            }
                                                        }
                                                    }
                                                    else{
                                                        println!("ERROR: not enough space in storages");
                                                    }
                                                }
                                                None =>{
                                                    println!("No suppliers available for this amount of components")
                                                }
                                            }
                                        }
                                        None => println!("No PurchasingManager available")
                                    }
                                }
                                None => println!("Please give how much components you want (<=10)") // never reached
                            }
                            
                        }
                        MyCommand::StoreComponents =>{

                        }
                        MyCommand::StoreProducts =>{

                        }
                        MyCommand::ProduceProduct =>{

                        }
                        MyCommand::RentOffice(string) =>{

                        }
                        MyCommand::FurnishOffice(string) =>{

                        }
                        MyCommand::ProspectProfiles(string) =>{

                        }
                        MyCommand::HireProfiles(string) =>{

                        }
                        MyCommand::NextMonth =>{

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
                println!("ReadlineError: {}", err); // reached in case of ReadlineError
                match err{
                    ReadlineError::Interrupted =>{
                        // CTRL + C
                        break
                    }
                    _ =>{

                    }
                }
            }
        }
    }
    Ok(())
}