use crate::structs_enums_api::*;
use crate::*;
use rustyline::Editor;
use rustyline::history::FileHistory;
use std::thread;

pub fn get_tx(job: Job, txs: &Vec<SDCommand>) -> Option<Sender<ToTMChannel>> {
    for tx in txs {
        if tx.job == job {
            return Some(tx.tx.clone());
        }
    }
    None
}


pub fn automatic_gamemode(is_automatic_gamemode:bool, rl: &mut Editor<(), FileHistory>, exail: Arc<RwLock<Company>>, txs_to_tm: Arc<RwLock<Vec<SDCommand>>>, rx_from_main: Receiver<core::result::Result<(), String>> ) {
    let err_handle = thread::spawn(move || {
        loop {
            if let Ok(val) = rx_from_main.recv() {
                println!("{}", val.unwrap_err());
            }
        }
    });

    *exail.read().unwrap().no_profit_months_counter.write().unwrap() = 0; // gamerule : game lost if no profit since 36 months
    *exail.read().unwrap().old_money.write().unwrap() = MANUAL_GAMEMODE_INITIAL_MONEY as isize;  // var needed for that gamerule

    loop {
        if *exail.read().unwrap().old_money.read().unwrap() > *exail.read().unwrap().money.read().unwrap() {
            *exail.read().unwrap().no_profit_months_counter.write().unwrap() += 1;
        }
        else{
            *exail.read().unwrap().no_profit_months_counter.write().unwrap() = 0;
        }
        *exail.read().unwrap().old_money.write().unwrap() = *exail.read().unwrap().money.read().unwrap();
        if *exail.read().unwrap().months_passed.read().unwrap() == 12*30 {
            log::info!("User won the game");
            println!();
            println!("{}", "You win !".to_string().green());
            println!("{}", "Here is a recap of the progress made so far by your business :".to_string().red());
            println!("{}", exail.read().unwrap());
            println!();
            println!("{}", "Thanks for playing !".to_string().cyan());
            println!();
            println!();
            println!("=================================================================");
            println!();
            break;
        }
        else if *exail.read().unwrap().no_profit_months_counter.write().unwrap() == 36 {
            log::info!("User lose the game");
            println!();
            println!("{}","You lost !".to_string().red());
            println!("{}", "You made no profit since 36 months".to_string().red());
            println!("{}", "Here is a recap of the progress made so far by your business :".to_string().red());
            println!("{}", exail.read().unwrap());
            println!();
            println!("{}", "Thanks for playing !".to_string().green());
            println!();
            println!();
            println!("=================================================================");
            println!();
            break;
        }
        else if *exail.read().unwrap().money.read().unwrap() < 0 {
            log::info!("User lose the game");
            println!();
            println!("{}","You lost !".to_string().red());
            println!("{}", "Your monthly expenses were higher than your balance, so you are now bankrupt".to_string().red());
            println!("{}", "Here is a recap of the progress made so far by your business :".to_string().red());
            println!("{}", exail.read().unwrap());
            println!();
            println!("{}", "Thanks for playing !".to_string().green());
            println!();
            println!();
            println!("=================================================================");
            println!();
            break;
        }
        let readline = rl.readline(">>> ");
        match readline {
            Ok(line) => {
                let tokens_lst = tokenize_input(&line); // [ Token{Command("Help")} ]
                let result = validate(tokens_lst, is_automatic_gamemode);
                if let Ok(command) = result {
                    match command {
                        MyCommand::Help => {
                            log::info!("User ran Help Command");
                            println!("{}", help_automatic_gamemode());
                            let _ = rl.add_history_entry(line.as_str());
                        }
                        MyCommand::Display => {
                            log::info!("User ran Display Command");
                            println!("{}", exail.read().unwrap());
                            let _ = rl.add_history_entry(line.as_str());
                        }
                        MyCommand::ProductionIncreaseComponents(string_command) => {
                            if let Some(string) = string_command {
                                log::info!("User ran ProductionIncreaseComponents {} Command", string);
                                let mut iter = string.split_whitespace();
                                let components: usize = iter.next().unwrap().parse().unwrap_or(0);
                                let priority: usize = iter.next().unwrap().parse().unwrap_or(6);
                                if components <= 0 || priority <= 0 || priority > 5 {
                                    red_error("Priority or components quantity is invalid");
                                    log::warn!("Priority or components quantity provided by user is invalid for ProductionIncreaseComponents");
                                }
                                else {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::Operations);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::ProductionIncreaseComponents(components), priority: priority, time: 0 });
                                            let pm = get_tx(Job::PurchasingManager, &txs_to_tm.read().unwrap()).unwrap();
                                            pm.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::ProductionIncreaseComponents(components), priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to increase components stock up to {} with a {} priority", components, priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                        }
                        MyCommand::ProductionIncreaseProducts(string_command) => {
                            if let Some(string) = string_command {
                                log::info!("User ran ProductionIncreaseProducts {} Command", string);
                                let mut iter = string.split_whitespace();
                                let products: usize = iter.next().unwrap().parse().unwrap_or(0);
                                let priority: usize = iter.next().unwrap().parse().unwrap_or(6);
                                if products <= 0 || priority <= 0 || priority > 5 {
                                    red_error("Priority or Products quantity is invalid");
                                    log::warn!("Priority or Products quantity provided by user is invalid for ProductionIncreaseProducts");
                                }
                                else {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::Operations);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::ProductionIncreaseProducts(products), priority: priority, time: 0 });
                                            let pa = get_tx(Job::ProductionAgent, &txs_to_tm.read().unwrap()).unwrap();
                                            pa.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::ProductionIncreaseProducts(products), priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to increase products stock up to {} with a {} priority", products, priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                        }
                        MyCommand::CommercialIncreaseOrders(string_command) => {
                            if let Some(string) = string_command {
                                log::info!("User ran CommercialIncreaseOrders {} Command", string);
                                let mut iter = string.split_whitespace();
                                let products_to_deliver: usize = iter.next().unwrap().parse().unwrap_or(0);
                                let priority: usize = iter.next().unwrap().parse().unwrap_or(6);
                                if products_to_deliver <= 0 || priority <= 0 || priority > 5 {
                                    red_error("Priority or Products quantity is invalid");
                                    log::warn!("Priority or Products quantity provided by user is invalid for CommercialIncreaseOrders");
                                }
                                else {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::Commercial);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::CommercialIncreaseOrders(products_to_deliver), priority: priority, time: 0 });
                                            let commercial: Sender<ToTMChannel> = get_tx(Job::Commercial, &txs_to_tm.read().unwrap()).unwrap();
                                            commercial.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::CommercialIncreaseOrders(products_to_deliver), priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to increase Orders up to {} products to deliver with a {} priority", products_to_deliver, priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                        }
                        MyCommand::CommercialFocusOrders(string_command) => {
                            if let Some(string) = string_command {
                                let priority: usize = string.parse().unwrap_or(6);
                                if priority > 5 {
                                    red_error("The priority provided is not valid");
                                    log::warn!("The priority provided by user ({}) is not valid for CommercialFocusOrders Command", priority);
                                }
                                else {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::Commercial);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::CommercialFocusOrders, priority: priority, time: 0 });
                                            let commercial = get_tx(Job::Commercial, &txs_to_tm.read().unwrap()).unwrap();
                                            commercial.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::CommercialFocusOrders, priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to focus on delivering all Orders with a {} priority", priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                            // let _ = rl.add_history_entry(line.as_str());
                        }
                        MyCommand::IncreaseStorageResources(string_command) => {
                            if let Some(string) = string_command {
                                let priority: usize = string.parse().unwrap_or(6);
                                if priority > 5 {
                                    red_error("The priority provided is not valid");
                                    log::warn!("The priority provided by user ({}) is not valid for IncreaseStorageResources Command", priority);
                                }
                                else {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::General);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseStorageResources, priority: priority, time: 0 });
                                            let om = get_tx(Job::OfficeManager, &txs_to_tm.read().unwrap()).unwrap();
                                            om.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseStorageResources, priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to focus on increasing Storage resources with a {} priority", priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                        }
                        MyCommand::IncreaseProductionResources(string_command) => {
                            if let Some(string) = string_command {
                                let priority: usize = string.parse().unwrap_or(6);
                                if priority > 5 {
                                    red_error("The priority provided is not valid");
                                    log::warn!("The priority provided by user ({}) is not valid for IncreaseProductionResources Command", priority);
                                }
                                else {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::General);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseProductionResources, priority: priority, time: 0 });
                                            //let hr = get_tx(Job::OfficeManager, &txs_to_tm.read().unwrap()).unwrap();
                                            //hr.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseProductionResources, priority: priority, time: 0 })).unwrap();
                                            let om = get_tx(Job::OfficeManager, &txs_to_tm.read().unwrap()).unwrap();
                                            om.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseProductionResources, priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to focus on increasing production capacity with a {} priority", priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                        }
                        MyCommand::IncreaseJobResources(string_command) => {
                            let mut ok = true;
                            if let Some(string) = string_command {
                                let parts: Vec<&str> = string.split_whitespace().collect();
                                if parts.len() != 2 {
                                    red_error("Usage: ijr <job> <priority>");
                                    log::warn!("Invalid number of args for IncreaseJobResources: {}", string);
                                    ok = false;
                                }
                                let job_str = parts[0];
                                let priority: usize = match parts[1].parse() {
                                    Ok(p) => p,
                                    Err(_) => {
                                        red_error("The priority must be a number (1-5)");
                                        log::warn!("The priority provided by user ({}) is not a valid number for IncreaseJobResources Command", parts[1]);
                                        ok = false;
                                        0
                                    }
                                };
                                if priority < 1 || priority > 5 {
                                    red_error("The priority provided is not valid (must be 1-5)");
                                    log::warn!("The priority provided by user ({}) is not valid for IncreaseJobResources Command", priority);
                                    ok = false;
                                }
                                let job: Option<Job> = match job_str.to_lowercase().as_str(){
                                    "teammanager" | "tm" => {
                                        todo!()
                                    },
                                    "servicedirector" | "sd" => {
                                        todo!()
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
                                        ok = false;
                                        None
                                    }
                                };
                                if ok {
                                    let worker = exail.read().unwrap().get_service_director_by_service(JobService::General);
                                    if let Some(worker) = worker {
                                        let mut w = worker.write().unwrap();
                                        if let WorkerEnum::ServiceDirector(sd) = &mut w.job && job.is_some() {
                                            sd.decisions.push(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseJobResources(job.clone().unwrap()), priority: priority, time: 0 });
                                            let om = get_tx(Job::OfficeManager, &txs_to_tm.read().unwrap()).unwrap();
                                            om.send(ToTMChannel::Rustyline(ServiceDirectorDecision { decision: ServiceDirectorDecisionType::IncreaseJobResources(job.clone().unwrap()), priority: priority, time: 0 })).unwrap();
                                            green_message_log(&format!("A Service Director is now looking to focus on hiring more {} with a {} priority", job.unwrap(), priority));
                                            let _ = rl.add_history_entry(line.as_str());
                                        }
                                    }
                                }
                            }
                        }
                        MyCommand::Exit => {
                            log::info!("User ran Exit Command");
                            break
                        }
                        _ => {}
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
    
}