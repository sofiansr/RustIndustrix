// use std::vec;
// use std::{cell::RefCell, rc::Rc}; // smartPointers
use std::sync::Arc;
use std::sync::RwLock;
use std::thread;
use std::sync::mpsc::{Receiver, Sender, channel};

// Files import (src/structs_enum_api) :
mod structs_enums_api;
use structs_enums_api::*;
mod help;
use crate::help::*;
mod game_start_init;
use crate::game_start_init::*;
mod manual_gamemode;
use crate::manual_gamemode::*;
mod automatic_gamemode;
use crate::automatic_gamemode::*;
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



pub struct Command {
    command: CommandEnum,
    time: usize,
    priority: usize
}

pub enum CommandEnum {
    ProductionIncreaseComponents,
    ProductionIncreaseProducts,
    CommercialIncreaseOrders,
    CommercialFocusOrders,
    IncreaseStorageRessources,
    IncreaseProductionRessources,
    IncreaseJobRessources(Job),
}

#[derive(Clone)]
pub struct SDCommand{
    job: Job,
    tx: Sender<ServiceDirectorDecision>,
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
    let mut is_automatic_gamemode = false;

    let mut comp: Option<Company> = None;
    loop {
        println!("Enter 1 for the manual mode");
        println!("Enter 2 for the automatic mode");
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let x: usize = line.parse().unwrap_or(0);
                if x==2 {
                    is_automatic_gamemode = true;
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
    
    let mut exail = Arc::new(RwLock::new(comp.unwrap()));
    print!("\x1B[2J\x1B[1;1H"); // "clear" screen
    println!("{}", exail.read().unwrap());
    
    
    
    let handle = thread::spawn(move || {
        // rustyline (commandes) ???
    });


    let (tx_to_clock, rx_from_tms) = channel::<()>();   // des TMs à la clock
    let exail_clock_clone = exail.clone();
    let mut wait = Arc::new(RwLock::new(false));
    let rwl_clone = wait.clone();
    let clock = thread::spawn(move || {
        loop {
            if let Ok(val) = rx_from_tms.recv() {
                let mut rwl = wait.write().unwrap();
                if *rwl {
                    println!("next_month()");
                    exail_clock_clone.write().unwrap().next_month();
                    *rwl = false;
                }
            }
        }
    });



    let mut tx_vec = Vec::new();
    
    let (tx_to_main, rx_from_rustyline) = channel::<ServiceDirectorDecision>(); // de rustyline a ici
    let (tx_to_rustyline, rx_from_main) = channel::<core::result::Result<(), String>>();  // d'ici a rustyline

    let (tx_to_tm_pm, rx_from_pass_tm_pm) = channel::<ServiceDirectorDecision>(); // de rustyline au TM PM
    tx_vec.push(SDCommand{job: Job::PurchasingManager, tx: tx_to_tm_pm.clone()});
    
    let exail_pm_clone = exail.clone();
    let tx_to_rustyline_pm = tx_to_rustyline.clone();
    let tx_to_clock_pm = tx_to_clock.clone();
    let handle = thread::spawn(move || {
        loop {
            if let Ok(val) = rx_from_pass_tm_pm.recv() {
                match val.decision {
                    ServiceDirectorDecisionType::ProductionIncreaseComponents(components) => {
                        let mut components_generated = 0;
                        while components_generated <= components {
                            let mut rwl = rwl_clone.write().unwrap();
                            if !*rwl {
                                let tm_worker = exail_pm_clone.read().unwrap().get_team_manager_by_job(Job::PurchasingManager);
                                if let Some(tm_pm_worker) = tm_worker {
                                    if let WorkerEnum::TeamManager(tm) = &tm_pm_worker.read().unwrap().job {
                                        for pm in &tm.subteam {
                                            if let WorkerEnum::PurchasingManager(pm) = &mut pm.write().unwrap().job {
                                                let eligible_supplier = exail_pm_clone.read().unwrap().get_unaffected_supplier(10);
                                                if let Some(supplier) = eligible_supplier {
                                                    if (10*COMPONENT_PRICE) as isize > *exail_pm_clone.read().unwrap().money.read().unwrap() {
                                                        // err to rustyline
                                                        tx_to_rustyline_pm.send(Err("not enough money".to_string())).unwrap();
                                                        break;
                                                    }
                                                    else if exail_pm_clone.read().unwrap().can_store_components(10) && exail_pm_clone.read().unwrap().reserve_storage_slots(10).is_ok() && pm.status == PurchasingManagerStatus::Free {
                                                        supplier.write().unwrap().quantity_available = 0;
                                                        *supplier.write().unwrap().affected.write().unwrap() = true;
                                                        pm.status = PurchasingManagerStatus::BuyComponents(10);
                                                        pm.busy_for = PURCHASING_MANAGER_PROSPECT_TIME;
                                                        components_generated += 10;
                                                    }
                                                }
                                                else if pm.status == PurchasingManagerStatus::Free {
                                                    // aucun supplier dispo donc on prospecte
                                                    pm.status = PurchasingManagerStatus::ProspectSupplier;
                                                    pm.busy_for = PURCHASING_MANAGER_PROSPECT_TIME;
                                                }
                                                *rwl = true;
                                                tx_to_clock_pm.send(()).unwrap();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        println!("done : {} {}", components, components_generated);
                    }
                    _ => unreachable!()
                }
            }
        }
    });
    




    let handle = thread::spawn(move || {
        // thread manager y
    });
    let handle = thread::spawn(move || {
        // thread manager
    });
    let handle = thread::spawn(move || {
        // thread manager
    });

    if is_automatic_gamemode {
        automatic_gamemode(is_automatic_gamemode, &mut rl, exail, Arc::new(RwLock::new(tx_vec)), rx_from_main);
    }
    else {
        manual_gamemode(is_automatic_gamemode, &mut rl, exail.clone());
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
