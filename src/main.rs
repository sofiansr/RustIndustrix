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


#[derive(Clone)]
pub struct ManagerThreadClient {
    job: Job,
    // rx: Receiver<ClockThreadMessage>,
    tx: Sender<ToTMChannel>,
    status: ThreadStatus,
}

#[derive(PartialEq, Clone, Debug)]
pub enum ThreadStatus {
    ThreadStatusIdle,
    ThreadStatusRunning
}

#[derive(PartialEq)]
pub enum ClockThreadMessage {   // CTM
    ThreadWorkStart,        // started
    ThreadCycleCompleted,   // in progress (month completed)
    ThreadWorkDone          // finished
}

pub struct TeamManagerToClockMessage {  // TMTCM
    job: Job,
    message: ClockThreadMessage
}

#[derive(Debug)]
pub enum ToTMChannel {
    Clock(ThreadStatus),
    Rustyline(ServiceDirectorDecision)
}

pub fn get_tx(job: Job, threads: &Vec<Arc<RwLock<ManagerThreadClient>>>) -> Option<Sender<ToTMChannel>> {
    for thread in threads {
        if thread.read().unwrap().job == job {
            return Some(thread.read().unwrap().tx.clone());
        }
    }
    None
}
 

#[derive(Clone)]
pub struct SDCommand {   // SDC
    job: Job,                               // to identify which Job tx relates to in rustyline
    tx: Sender<ToTMChannel>,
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
    
    

    let (tx_to_clock, rx_tms_to_clock) = channel::<TeamManagerToClockMessage>();   // des TMs à la clock
    let (tx_bidirectionnal_clock_rustyline_to_tm_pm, rx_bidirectionnal_clock_rustyline_to_tm_pm) = channel::<ToTMChannel>();    // de la clock au TM PM  !!!ET!!! de rustyline au TM PM 
    let (tx_bidirectionnal_clock_rustyline_to_tm_pa, rx_bidirectionnal_clock_rustyline_to_tm_pa) = channel::<ToTMChannel>();    // de la clock au TM PM  !!!ET!!! de rustyline au TM PM 

    let (tx_clock_to_tm_pa, rx_tm_pa_clock) = channel::<ToTMChannel>();
    let (tx_clock_to_tm_hr, rx_tm_hr_clock) = channel::<ToTMChannel>();
    let (tx_clock_to_tm_commercial, rx_tm_commercial_clock) = channel::<()>();

    let pm_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::PurchasingManager,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_pm.clone(),
        //rx: rx_from_pass_tm_pm,
        status: ThreadStatus::ThreadStatusIdle,
    }));
    let pa_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::ProductionAgent,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_pm.clone(),
        //rx: rx_from_pass_tm_pm,
        status: ThreadStatus::ThreadStatusIdle,
    }));
    let mut manager_thread_vec: Vec<Arc<RwLock<ManagerThreadClient>>> = Vec::new();
    manager_thread_vec.push(pm_thread.clone());
    manager_thread_vec.push(pa_thread.clone());


    let exail_clock_clone = exail.clone();
    let clock = thread::spawn(move || {
        loop {
            println!("a");
            if let Ok(val) = rx_tms_to_clock.recv() {
                println!("b");
                let tx = get_tx(val.job, &manager_thread_vec);
                if val.message == ClockThreadMessage::ThreadCycleCompleted || val.message == ClockThreadMessage::ThreadWorkDone {
                    println!("c");
                    let mut are_all_done = true;
                    for thread in &manager_thread_vec {
                        println!("d");
                        if thread.read().unwrap().status == ThreadStatus::ThreadStatusRunning {
                            println!("e");
                            are_all_done = false;
                        }
                    }
                    if are_all_done {
                        println!("next_month()");
                        exail_clock_clone.write().unwrap().next_month();
                        println!("rrrrrr");
                        if val.message == ClockThreadMessage::ThreadWorkDone {
                            println!("f");
                            //tx.clone().unwrap().send(ToTMChannel::Clock(ThreadStatus::ThreadStatusIdle)).unwrap();
                        }
                        else {
                            println!("g");
                            tx.clone().unwrap().send(ToTMChannel::Clock(ThreadStatus::ThreadStatusRunning)).unwrap();
                        }
                    }
                }
            }
        }
    });
    



    let mut tx_vec = Vec::new(); // to automatic_gamemode()
    
    //let (tx_to_main, rx_from_rustyline) = channel::<ServiceDirectorDecision>(); // de rustyline a ici
    let (tx_to_rustyline, rx_from_main) = channel::<core::result::Result<(), String>>();  // d'ici/des TMs a rustyline

    //let (tx_to_tm_pm, rx_from_pass_tm_pm) = channel::<ToTMChannel>(); // de rustyline au TM PM
    tx_vec.push(SDCommand{job: Job::PurchasingManager, tx: tx_bidirectionnal_clock_rustyline_to_tm_pm.clone()});
    tx_vec.push(SDCommand{job: Job::ProductionAgent, tx: tx_bidirectionnal_clock_rustyline_to_tm_pm.clone()});

    
    
    let exail_pm_clone = exail.clone();
    let tx_to_rustyline_pm = tx_to_rustyline.clone();
    let tx_to_clock_pm = tx_to_clock.clone();

    let pm_thread_clone = pm_thread.clone();
    let handle = thread::spawn(move || {
        loop {
            if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_pm.recv() {
                println!("{:?}", val);
                // rustyline
                println!("ping!");
                
                let mut components_generated = 0;
                let mut components_needed = 0;
                match val {
                    ToTMChannel::Clock(_) => continue,
                    ToTMChannel::Rustyline(val) => {
                        if let ServiceDirectorDecisionType::ProductionIncreaseComponents(cpnts) = val.decision {
                            components_needed = cpnts;
                            //println!("ping!");
                            while components_generated <= components_needed {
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
                                                    else if exail_pm_clone.read().unwrap().can_store_components(10) && pm.status == PurchasingManagerStatus::Free {
                                                        if exail_pm_clone.read().unwrap().reserve_storage_slots(10).is_ok() {
                                                            supplier.write().unwrap().quantity_available = 0;
                                                            *supplier.write().unwrap().affected.write().unwrap() = true;
                                                            pm.status = PurchasingManagerStatus::BuyComponents(10);
                                                            pm.busy_for = PURCHASING_MANAGER_BUY_TIME;
                                                            components_generated += 10;
                                                        }
                                                    }
                                                }
                                                else if pm.status == PurchasingManagerStatus::Free {
                                                    // aucun supplier dispo donc on prospecte
                                                    pm.status = PurchasingManagerStatus::ProspectSupplier;
                                                    pm.busy_for = PURCHASING_MANAGER_PROSPECT_TIME;
                                                }
                                                tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::PurchasingManager, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap();
                                            }
                                        }
                                    }
                                    if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_pm.recv() {
                                        println!("pinggg!");
                                        // clock
                                        match val {
                                            ToTMChannel::Rustyline(_) => continue,
                                            ToTMChannel::Clock(val) => {
                                                if val == ThreadStatus::ThreadStatusRunning {
                                                    continue;
                                                }
                                                else {
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            println!("done : {} {}", components_needed, components_generated);
                            tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::PurchasingManager, message: ClockThreadMessage::ThreadWorkDone }).unwrap();
                        }
                        else if let ServiceDirectorDecisionType::ProductionIncreaseProducts(products_needed) = val.decision {
                            let mut products_generated = 0;
                            while products_generated < products_needed {
                                let tm_worker = exail_pm_clone.read().unwrap().get_team_manager_by_job(Job::ProductionAgent);
                                if let Some(tm_pa_worker) = tm_worker {
                                    if let WorkerEnum::TeamManager(tm) = &tm_pa_worker.read().unwrap().job {
                                        for pa in &tm.subteam {
                                            if let WorkerEnum::ProductionAgent(pa) = &mut pa.write().unwrap().job {
                                                if !exail_pm_clone.read().unwrap()._can_get_components(PRODUCTION_AGENT_COMPONENTS_NEEDED) {
                                                    tx_to_rustyline_pm.send(Err("not enough components".to_string())).unwrap();
                                                    break;
                                                }
                                                else if !exail_pm_clone.read().unwrap().can_store_products(1) {
                                                    tx_to_rustyline_pm.send(Err("not enough storage".to_string())).unwrap();
                                                    break;
                                                }
                                                /*
                                                else if exail_pm_clone.read().unwrap().reserve_storage_slots(PRODUCT_SIZE).is_err() {
                                                    tx_to_rustyline_pm.send(Err("not enough storage".to_string())).unwrap();
                                                    break;
                                                }
                                                */
                                                /*
                                                if exail_pm_clone.read().unwrap().can_store_components(10) && pm.status == PurchasingManagerStatus::Free {
                                                     if exail_pm_clone.read().unwrap().reserve_storage_slots(10).is_ok()
                                                */
                                                else if pa.status == ProductionAgentStatus::Free {
                                                    if exail_pm_clone.read().unwrap().reserve_storage_slots(PRODUCT_SIZE).is_err() {
                                                        tx_to_rustyline_pm.send(Err("not enough storage".to_string())).unwrap();
                                                        break;
                                                    }
                                                    else {
                                                        pa.status = ProductionAgentStatus::ProduceProduct;
                                                        pa.busy_for = PRODUCTION_AGENT_PRODUCE_TIME;
                                                        products_generated +=1;
                                                    }
                                                }
                                            }
                                            tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::ProductionAgent, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap();
                                        }
                                    }
                                    if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_pm.recv() {
                                        match val {
                                            ToTMChannel::Rustyline(_) => continue,
                                            ToTMChannel::Clock(val) => {
                                                if val == ThreadStatus::ThreadStatusRunning {
                                                    continue;
                                                }
                                                else {
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            println!("done : {} {}", products_generated, products_generated);
                            tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::ProductionAgent, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap();
                        }
                    }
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
