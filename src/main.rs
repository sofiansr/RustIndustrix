use std::{sync::{mpsc::{channel, Receiver, Sender},Arc, RwLock,},thread};
// Files import (src/structs_enum_api) :
mod structs_enums_api;
mod help;
mod game_start_init;
mod manual_gamemode;
mod automatic_gamemode;
use crate::{automatic_gamemode::*,game_start_init::*,help::*,manual_gamemode::*,structs_enums_api::*,};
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
    _status: ThreadStatus, // useless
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
    Rustyline(ServiceDirectorDecision),
    Shutdown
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
    
    let exail = Arc::new(RwLock::new(comp.unwrap()));
    print!("\x1B[2J\x1B[1;1H"); // "clear" screen
    println!("{}", exail.read().unwrap());
    
    

    let (tx_to_clock, rx_tms_to_clock) = channel::<TeamManagerToClockMessage>();   // des TMs à la clock
    let (tx_bidirectionnal_clock_rustyline_to_tm_pm, rx_bidirectionnal_clock_rustyline_to_tm_pm) = channel::<ToTMChannel>();    // de la clock au TM PM  !!!ET!!! de rustyline au TM PM 
    let (tx_bidirectionnal_clock_rustyline_to_tm_pa, rx_bidirectionnal_clock_rustyline_to_tm_pa) = channel::<ToTMChannel>();    // de la clock au TM PA  !!!ET!!! de rustyline au TM PA 
    let (tx_bidirectionnal_clock_rustyline_to_tm_cm, rx_bidirectionnal_clock_rustyline_to_tm_cm) = channel::<ToTMChannel>();    // de la clock au TM Commercial et etc 
    let (tx_bidirectionnal_clock_rustyline_to_tm_om, rx_bidirectionnal_clock_rustyline_to_tm_om) = channel::<ToTMChannel>();    // de la clock au TM OM et etc 
    let (tx_bidirectionnal_clock_rustyline_to_tm_rh, rx_bidirectionnal_clock_rustyline_to_tm_rh) = channel::<ToTMChannel>();    // de la clock au TM HR et etc 

    let pm_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::PurchasingManager,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_pm.clone(),
        _status: ThreadStatus::ThreadStatusIdle,
    }));
    let pa_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::ProductionAgent,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_pa.clone(),
        _status: ThreadStatus::ThreadStatusIdle,
    }));
    let commercial_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::Commercial,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_cm.clone(),
        _status: ThreadStatus::ThreadStatusIdle,
    }));
    let om_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::OfficeManager,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_om.clone(),
        _status: ThreadStatus::ThreadStatusIdle,
    }));
    let hr_thread = Arc::new(RwLock::new(ManagerThreadClient {
        job: Job::HumanResources,
        tx: tx_bidirectionnal_clock_rustyline_to_tm_rh.clone(),
        _status: ThreadStatus::ThreadStatusIdle,
    }));
    let mut manager_thread_vec: Vec<Arc<RwLock<ManagerThreadClient>>> = Vec::new();
    manager_thread_vec.push(pm_thread.clone());
    manager_thread_vec.push(pa_thread.clone());
    manager_thread_vec.push(commercial_thread.clone());
    manager_thread_vec.push(om_thread.clone());
    manager_thread_vec.push(hr_thread.clone());



    let exail_clock_clone = exail.clone();
    let clock = thread::spawn(move || {
        let mut active_threads: Vec<Job> = Vec::new();          // threads currently working
        let mut cycle_ready: Vec<Job> = Vec::new();             // threads that have finished their current cycle
        loop {
            if let Ok(val) = rx_tms_to_clock.recv() {
                match val.message {
                    ClockThreadMessage::ThreadWorkStart => {
                        // a thread just started working => push it to the vec
                        if !active_threads.contains(&val.job) {
                            active_threads.push(val.job.clone());
                        }
                        println!("[clock] {} started", val.job);
                    }
                    ClockThreadMessage::ThreadCycleCompleted => {
                        // thread finished its cycle => wait for all active threads to end before next_month()
                        if !cycle_ready.contains(&val.job) {
                            cycle_ready.push(val.job.clone());
                        }
                        println!("[clock] {} cycle done", val.job);
                        if !active_threads.is_empty() && cycle_ready.len() == active_threads.len() {
                            // all active threads are done => next_month()
                            println!("[clock] next_month() (ThreadCycleCompleted)");
                            exail_clock_clone.write().unwrap().next_month();
                            // ask all actives threads to restart so they can continue their work
                            for job in &active_threads {
                                let tx = get_tx(job.clone(), &manager_thread_vec);
                                if let Some(tx) = tx {
                                    tx.send(ToTMChannel::Clock(ThreadStatus::ThreadStatusRunning)).unwrap();
                                }
                            }
                            cycle_ready.clear();
                        }
                    }
                    ClockThreadMessage::ThreadWorkDone => {
                        // a thread finished all its work => remove from the vec
                        active_threads.retain(|j| *j != val.job);
                        cycle_ready.retain(|j| *j != val.job);
                        println!("[clock] {} done", val.job);
                        // if other threads are still waiting for this one to complete the cycle, check again
                        if !active_threads.is_empty() && cycle_ready.len() == active_threads.len() {
                            println!("[clock] next_month() (ThreadWorkDone)");
                            exail_clock_clone.write().unwrap().next_month();
                            for job in &active_threads {
                                let tx = get_tx(job.clone(), &manager_thread_vec);
                                if let Some(tx) = tx {
                                    tx.send(ToTMChannel::Clock(ThreadStatus::ThreadStatusRunning)).unwrap();
                                }
                            }
                            cycle_ready.clear();
                        }
                        println!("{}", exail_clock_clone.read().unwrap()); // print after a Decision ends
                    }
                }
                if *exail_clock_clone.read().unwrap().no_profit_months_counter.read().unwrap() == 36 || *exail_clock_clone.read().unwrap().months_passed.read().unwrap() >= 12*30 || *exail_clock_clone.read().unwrap().money.read().unwrap() < 0 {
                    for job in &active_threads {
                        let tx = get_tx(job.clone(), &manager_thread_vec);
                        if let Some(tx) = tx {
                            tx.send(ToTMChannel::Shutdown).unwrap();
                        }
                    }
                    for job in &cycle_ready {
                        let tx = get_tx(job.clone(), &manager_thread_vec);
                        if let Some(tx) = tx {
                            tx.send(ToTMChannel::Shutdown).unwrap();
                        }
                    }
                    break;
                }
                else {
                    // println!("{}", exail_clock_clone.read().unwrap());
                }
            }
        }
    });
    



    let mut tx_vec = Vec::new(); // to automatic_gamemode()
    
    //let (tx_to_main, rx_from_rustyline) = channel::<ServiceDirectorDecision>(); // de rustyline a ici
    let (tx_to_rustyline, rx_from_main) = channel::<core::result::Result<(), String>>();  // d'ici/des TMs a rustyline

    //let (tx_to_tm_pm, rx_from_pass_tm_pm) = channel::<ToTMChannel>(); // de rustyline au TM PM
    tx_vec.push(SDCommand{job: Job::PurchasingManager, tx: tx_bidirectionnal_clock_rustyline_to_tm_pm.clone()});
    tx_vec.push(SDCommand{job: Job::ProductionAgent, tx: tx_bidirectionnal_clock_rustyline_to_tm_pa.clone()});
    tx_vec.push(SDCommand{job: Job::Commercial, tx: tx_bidirectionnal_clock_rustyline_to_tm_cm.clone()});
    tx_vec.push(SDCommand{job: Job::OfficeManager, tx: tx_bidirectionnal_clock_rustyline_to_tm_om.clone()});
    tx_vec.push(SDCommand{job: Job::HumanResources, tx: tx_bidirectionnal_clock_rustyline_to_tm_rh.clone()});

    
    
    let exail_pm_clone = exail.clone();
    let tx_to_rustyline_pm = tx_to_rustyline.clone();
    let tx_to_clock_pm = tx_to_clock.clone();
    let handle_pm = thread::spawn(move || {
        'outer: loop {
            if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_pm.recv() {
                println!("{:?}", val);
                println!("ping PM");
                match val {
                    ToTMChannel::Clock(_) => continue,
                    ToTMChannel::Rustyline(val) => {
                        if let ServiceDirectorDecisionType::ProductionIncreaseComponents(components_needed) = val.decision {
                            let mut components_generated = 0;
                            // make the thread active to the clock
                            tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::PurchasingManager, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            let mut error_pm = false;
                            loop {
                                let tm_worker = exail_pm_clone.read().unwrap().get_team_manager_by_job(Job::PurchasingManager);
                                if let Some(tm_pm_worker) = tm_worker {
                                    let mut all_pm_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_pm_worker.read().unwrap().job {
                                        for pm in &tm.subteam {
                                            if let WorkerEnum::PurchasingManager(pm) = &mut pm.write().unwrap().job {
                                                if pm.status != PurchasingManagerStatus::Free {
                                                    all_pm_free = false;
                                                } else if components_generated < components_needed {
                                                    let batch = std::cmp::min(10, components_needed - components_generated); // components_needed % 10 + R
                                                    let eligible_supplier = exail_pm_clone.read().unwrap().get_unaffected_supplier(batch);
                                                    if let Some(supplier) = eligible_supplier {
                                                        if (batch*COMPONENT_PRICE) as isize > *exail_pm_clone.read().unwrap().money.read().unwrap() {
                                                            tx_to_rustyline_pm.send(Err("not enough money".to_string())).unwrap();
                                                            error_pm = true;
                                                            break;
                                                        }
                                                        else if exail_pm_clone.read().unwrap().can_store_components(batch) {
                                                            if exail_pm_clone.read().unwrap().reserve_storage_slots(batch).is_ok() {
                                                                supplier.write().unwrap().quantity_available = 0;
                                                                *supplier.write().unwrap().affected.write().unwrap() = true;
                                                                pm.status = PurchasingManagerStatus::BuyComponents(batch);
                                                                pm.busy_for = PURCHASING_MANAGER_BUY_TIME;
                                                                components_generated += batch;
                                                                all_pm_free = false;
                                                            }
                                                            else {
                                                                tx_to_rustyline_pm.send(Err("not enough storage".to_string())).unwrap();
                                                                error_pm = true;
                                                                break;
                                                            }
                                                        }
                                                        else {
                                                            tx_to_rustyline_pm.send(Err("not enough storage".to_string())).unwrap();
                                                            error_pm = true;
                                                            break;
                                                        }
                                                    }
                                                    else {
                                                        // no supplier available, so we prospect one
                                                        pm.status = PurchasingManagerStatus::ProspectSupplier;
                                                        pm.busy_for = PURCHASING_MANAGER_PROSPECT_TIME;
                                                        all_pm_free = false;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    // end when enough components generated && all PM free (ie work fully done)
                                    if error_pm || (components_generated >= components_needed && all_pm_free) {
                                        break;
                                    }
                                    // else, Ask clock for next_month()
                                    tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::PurchasingManager, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_pm.recv() {
                                        match clock_val {
                                            ToTMChannel::Rustyline(_) => continue,
                                            ToTMChannel::Clock(_) => continue,
                                            ToTMChannel::Shutdown => break 'outer,
                                        }
                                    }
                                }
                            }
                            println!("done PM : {} {}", components_needed, components_generated);
                            tx_to_clock_pm.send(TeamManagerToClockMessage { job: Job::PurchasingManager, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                        }
                    }
                    ToTMChannel::Shutdown => break
                }
            }
        }
    });

    let exail_pa_clone = exail.clone();
    let tx_to_rustyline_pa = tx_to_rustyline.clone();
    let tx_to_clock_pa = tx_to_clock.clone();

    let handle_pa = thread::spawn(move || {
        'outer: loop {
            if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_pa.recv() {
                println!("{:?}", val);
                println!("ping PA");
                match val {
                    ToTMChannel::Clock(_) => continue,
                    ToTMChannel::Rustyline(val) => {
                        if let ServiceDirectorDecisionType::ProductionIncreaseProducts(products_needed) = val.decision {
                            let mut products_generated = 0;
                            // make the thread active to the clock
                            tx_to_clock_pa.send(TeamManagerToClockMessage { job: Job::ProductionAgent, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            let mut error_pa = false;
                            loop {
                                let tm_worker = exail_pa_clone.read().unwrap().get_team_manager_by_job(Job::ProductionAgent);
                                if let Some(tm_pa_worker) = tm_worker {
                                    let mut all_pa_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_pa_worker.read().unwrap().job {
                                        for pa in &tm.subteam {
                                            if let WorkerEnum::ProductionAgent(pa) = &mut pa.write().unwrap().job {
                                                if pa.status != ProductionAgentStatus::Free {
                                                    all_pa_free = false;
                                                } else if products_generated < products_needed {
                                                    if !exail_pa_clone.read().unwrap()._can_get_components(PRODUCTION_AGENT_COMPONENTS_NEEDED) {
                                                        tx_to_rustyline_pa.send(Err("not enough components".to_string())).unwrap();
                                                        error_pa = true;
                                                        break;
                                                    }
                                                    else if !exail_pa_clone.read().unwrap().can_store_products(1) {
                                                        tx_to_rustyline_pa.send(Err("not enough storage".to_string())).unwrap();
                                                        error_pa = true;
                                                        break;
                                                    }
                                                    else if exail_pa_clone.read().unwrap().reserve_storage_slots(PRODUCT_SIZE).is_err() {
                                                        tx_to_rustyline_pa.send(Err("not enough storage".to_string())).unwrap();
                                                        error_pa = true;
                                                        break;
                                                    }
                                                    else {
                                                        exail_pa_clone.read().unwrap().get_components(6).unwrap();
                                                        pa.status = ProductionAgentStatus::ProduceProduct;
                                                        pa.busy_for = PRODUCTION_AGENT_PRODUCE_TIME;
                                                        products_generated += 1;
                                                        all_pa_free = false;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    // exit when enough products generated && all PA free (ie work fully done)
                                    if error_pa || (products_generated >= products_needed && all_pa_free) {
                                        break;
                                    }
                                    // ask clock for next_month()
                                    tx_to_clock_pa.send(TeamManagerToClockMessage { job: Job::ProductionAgent, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_pa.recv() {
                                        match clock_val {
                                            ToTMChannel::Rustyline(_) => continue,
                                            ToTMChannel::Clock(_) => continue,
                                            ToTMChannel::Shutdown => break 'outer,
                                        }
                                    }
                                }
                            }
                            println!("done PA : {} {}", products_needed, products_generated);
                            tx_to_clock_pa.send(TeamManagerToClockMessage { job: Job::ProductionAgent, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                        }
                    }
                    ToTMChannel::Shutdown => break
                }
            }
        }
    });
    



    let exail_cm_clone = exail.clone();
    let tx_to_clock_cm = tx_to_clock.clone();
    let tx_to_rustyline_cm = tx_to_rustyline.clone();
    let commercial_handle = thread::spawn(move || {
        'first_outer: loop {
            if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_cm.recv() {
                println!("{:?}", val);
                println!("ping Commercial");
                match val {
                    ToTMChannel::Shutdown => break,
                    ToTMChannel::Clock(_) => continue,
                    ToTMChannel::Rustyline(val) => {
                        if let ServiceDirectorDecisionType::CommercialIncreaseOrders(products_to_sell_needed) = val.decision {
                            let mut products_sold = 0;
                            *exail_cm_clone.read().unwrap().last_sold_quantities.write().unwrap() = 0;      // reset the shared counter
                            // make the thread active to the clock
                            tx_to_clock_cm.send(TeamManagerToClockMessage { job: Job::Commercial, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            loop {
                                let tm_worker = exail_cm_clone.read().unwrap().get_team_manager_by_job(Job::Commercial);
                                if let Some(tm_cm_worker) = tm_worker {
                                    let mut all_cm_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_cm_worker.read().unwrap().job {
                                        for cm in &tm.subteam {
                                            if let WorkerEnum::Commercial(cm) = &mut cm.write().unwrap().job {
                                                if cm.status != CommercialStatus::Free {
                                                    all_cm_free = false;
                                                }
                                                else if products_sold < products_to_sell_needed {
                                                    if let Ok(customer) = exail_cm_clone.read().unwrap().get_unaffected_customer_no_order() {
                                                        // sell
                                                        customer.write().unwrap().affected = true;
                                                        cm.status = CommercialStatus::SellToCustomer(customer.read().unwrap().id);
                                                        cm.busy_for = COMMERCIAL_SELL_TIME;
                                                        all_cm_free = false;
                                                    }
                                                    else {
                                                        // prospect
                                                        cm.status = CommercialStatus::ProspectCustomer;
                                                        cm.busy_for = COMMERCIAL_PROSPECT_TIME;
                                                        all_cm_free = false;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    products_sold = *exail_cm_clone.read().unwrap().last_sold_quantities.read().unwrap();
                                    // end when enough orders_sold && all CM free (ie work fully done)
                                    if products_sold >= products_to_sell_needed && all_cm_free {
                                        break;
                                    }
                                    // else, Ask clock for next_month()
                                    tx_to_clock_cm.send(TeamManagerToClockMessage { job: Job::Commercial, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_cm.recv() {
                                        match clock_val {
                                            ToTMChannel::Rustyline(_) => continue,
                                            ToTMChannel::Clock(_) => continue,
                                            ToTMChannel::Shutdown => break 'first_outer,
                                        }
                                    }
                                }
                            }
                            println!("done CM : {} {}", products_to_sell_needed, products_sold);
                            tx_to_clock_cm.send(TeamManagerToClockMessage { job: Job::Commercial, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                        }
                        else if let ServiceDirectorDecisionType::CommercialFocusOrders = val.decision {
                            tx_to_clock_cm.send(TeamManagerToClockMessage { job: Job::Commercial, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            'outer: loop {
                                let tm_worker = exail_cm_clone.read().unwrap().get_team_manager_by_job(Job::Commercial);
                                if let Some(tm_cm_worker) = tm_worker {
                                    let mut all_cm_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_cm_worker.read().unwrap().job {
                                        for cm in &tm.subteam {
                                            if let WorkerEnum::Commercial(cm) = &mut cm.write().unwrap().job {
                                                if cm.status != CommercialStatus::Free {
                                                    all_cm_free = false;
                                                }
                                                else {
                                                    if let Ok(customer) = exail_cm_clone.read().unwrap().get_unaffected_customer_with_order() {
                                                        {
                                                            let customer_guard = customer.read().unwrap();
                                                            let order_guard = customer_guard.order.read().unwrap();
                                                            let order = order_guard.as_ref().unwrap();
                                                            if !exail_cm_clone.read().unwrap().can_get_products(order.quantity) {
                                                                tx_to_rustyline_cm.send(Err("Stopped: Not enough products for an Order".to_string())).unwrap();
                                                                break 'outer;
                                                            }
                                                        }
                                                        customer.write().unwrap().affected = true;
                                                        cm.status = CommercialStatus::DeliverToCustomer(customer.read().unwrap().id);
                                                        cm.busy_for = COMMERCIAL_DELIVER_TIME;
                                                        all_cm_free = false;
                                                    }
                                                    else {
                                                        tx_to_rustyline_cm.send(Err("no customers".to_string())).unwrap();
                                                        break 'outer;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if all_cm_free {
                                        break;
                                    }
                                    // else, Ask clock for next_month()
                                    tx_to_clock_cm.send(TeamManagerToClockMessage { job: Job::Commercial, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_cm.recv() {
                                        match clock_val {
                                            ToTMChannel::Shutdown => break 'first_outer,
                                            ToTMChannel::Rustyline(_) => continue,
                                            ToTMChannel::Clock(_) => continue,
                                        }
                                    }
                                }
                            }
                            println!("done CM");
                            tx_to_clock_cm.send(TeamManagerToClockMessage { job: Job::Commercial, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                        }
                    }
                }
            }
        }
    });




    let exail_om_clone = exail.clone();
    let tx_to_clock_om = tx_to_clock.clone();
    let tx_to_rustyline_om = tx_to_rustyline.clone();
    let (tx_om_to_hr, rx_hr_from_om) = channel::<Job>();    // OM to HR
    let om_handle = thread::spawn(move || {
        'first_outer: loop {
            if let Ok(val) = rx_bidirectionnal_clock_rustyline_to_tm_om.recv() {
                println!("{:?}", val);
                println!("ping OM");
                match val {
                    ToTMChannel::Shutdown => break 'first_outer,
                    ToTMChannel::Clock(_) => continue,
                    ToTMChannel::Rustyline(val) => {
                        if let ServiceDirectorDecisionType::IncreaseStorageResources = val.decision {
                            // make the thread active to the clock
                            let mut ping_hr = false;
                            tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            'outer: loop {
                                if *exail_om_clone.read().unwrap().money.read().unwrap() <= 0 {
                                    tx_to_rustyline_om.send(Err("Not enough money to rent storage".to_string())).unwrap();
                                    break;
                                }
                                let tm_worker = exail_om_clone.read().unwrap().get_team_manager_by_job(Job::OfficeManager);
                                if let Some(tm_om_worker) = tm_worker {
                                    let mut all_om_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_om_worker.read().unwrap().job {
                                        for om in &tm.subteam {
                                            if let WorkerEnum::OfficeManager(om) = &mut om.write().unwrap().job {
                                                if std::mem::discriminant(&om.status) != std::mem::discriminant(&OfficeManagerStatus::Free) {
                                                    all_om_free = false;
                                                }
                                                else {
                                                    if *exail_om_clone.read().unwrap().money.read().unwrap() - ((STORAGE_MENSUAL_COST + STORAGE_ONESHOT_COST) as isize) < 0 {
                                                        tx_to_rustyline_om.send(Err("Not enough money to rent storage".to_string())).unwrap();
                                                        break 'outer;
                                                    }
                                                    if let Ok(building_storage) = exail_om_clone.read().unwrap().check_if_office_unfurnished(&BuildingCategory::Storage(None)) {
                                                        // furnish 
                                                        if *exail_om_clone.read().unwrap().money.read().unwrap() - ((STORAGE_MENSUAL_COST + STORAGE_ONESHOT_COST) as isize) < 0 {
                                                            tx_to_rustyline_om.send(Err("Not enough money to furnish storage".to_string())).unwrap();
                                                            break 'outer;
                                                        }
                                                        *building_storage.write().unwrap().affected.write().unwrap() = true;
                                                        om.status = OfficeManagerStatus::FurnishOffice(BuildingCategory::Storage(None));
                                                        om.busy_for = OFFICE_MANAGER_FURNISH_TIME;
                                                        all_om_free = false;
                                                        ping_hr = true;
                                                    }
                                                    else if !ping_hr {
                                                        // rent
                                                        om.status = OfficeManagerStatus::RentOffice(BuildingCategory::Storage(None));
                                                        om.busy_for = OFFICE_MANAGER_RENT_TIME;
                                                        all_om_free = false;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    // end when rent+furnish done (ie work fully done)
                                    if all_om_free && ping_hr {
                                        break;
                                    }
                                    // else, Ask clock for next_month()
                                    tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_om.recv() {
                                        match clock_val {
                                            ToTMChannel::Rustyline(_) => {
                                                continue;
                                            }
                                            ToTMChannel::Clock(_) => {
                                                continue;
                                            },
                                            ToTMChannel::Shutdown => break 'first_outer,
                                        }
                                    }
                                }
                            }
                            println!("done OM");
                            tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            if ping_hr {
                                tx_om_to_hr.send(Job::LogisticsAgent).unwrap();
                            }
                        }
                        else if let ServiceDirectorDecisionType::IncreaseProductionResources = val.decision {
                            // make the thread active to the clock
                            let mut ping_hr = false;
                            tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadWorkStart }).unwrap();
                            'outer: loop {
                                if *exail_om_clone.read().unwrap().money.read().unwrap() <= 0 {
                                    tx_to_rustyline_om.send(Err("Not enough money to continue".to_string())).unwrap();
                                    break;
                                }
                                let tm_worker = exail_om_clone.read().unwrap().get_team_manager_by_job(Job::OfficeManager);
                                if let Some(tm_om_worker) = tm_worker {
                                    let mut all_om_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_om_worker.read().unwrap().job {
                                        for om_arc in &tm.subteam {
                                            let is_free = {
                                                let om_read = om_arc.read().unwrap();
                                                if let WorkerEnum::OfficeManager(om) = &om_read.job {
                                                    std::mem::discriminant(&om.status) == std::mem::discriminant(&OfficeManagerStatus::Free)
                                                } else {
                                                    false
                                                }
                                            };
                                            if !is_free {
                                                all_om_free = false;
                                                continue;
                                            }
                                            if exail_om_clone.read().unwrap().can_attribute_profile_to_office(&Job::ProductionAgent) {
                                                // tell HR to prospect then hire
                                                ping_hr = true;
                                            }
                                            else {
                                                // no Workshop available, let's rent+furnish one
                                                if let Ok(building_workshop) = exail_om_clone.read().unwrap().check_if_office_unfurnished(&BuildingCategory::Workshop) {
                                                    // furnish 
                                                    if *exail_om_clone.read().unwrap().money.read().unwrap() - ((WORKSHOP_MENSUAL_COST + WORKSHOP_ONESHOT_COST) as isize) < 0 {
                                                        tx_to_rustyline_om.send(Err("Not enough money to rent/furnish Workshop".to_string())).unwrap();
                                                        break 'outer;
                                                    }
                                                    *building_workshop.write().unwrap().affected.write().unwrap() = true;
                                                    let mut om_write = om_arc.write().unwrap();
                                                    if let WorkerEnum::OfficeManager(om) = &mut om_write.job {
                                                        om.status = OfficeManagerStatus::FurnishOffice(BuildingCategory::Workshop);
                                                        om.busy_for = OFFICE_MANAGER_FURNISH_TIME;
                                                    }
                                                    all_om_free = false;
                                                    ping_hr = true;     // Workshop now available, tell HR to prospect then hire
                                                }
                                                else if !ping_hr {
                                                    // rent
                                                    let mut om_write = om_arc.write().unwrap();
                                                    if let WorkerEnum::OfficeManager(om) = &mut om_write.job {
                                                        om.status = OfficeManagerStatus::RentOffice(BuildingCategory::Workshop);
                                                        om.busy_for = OFFICE_MANAGER_RENT_TIME;
                                                    }
                                                    all_om_free = false;
                                                }
                                            }
                                        }
                                    }
                                    // end when rent+furnish done or asked HR (ie work fully done)
                                    if all_om_free && ping_hr /*|| all_om_free */ {
                                        break;
                                    }
                                    // else, Ask clock for next_month()
                                    tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_om.recv() {
                                        match clock_val {
                                            ToTMChannel::Rustyline(_) => {
                                                continue;
                                            }
                                            ToTMChannel::Clock(_) => {
                                                continue;
                                            },
                                            ToTMChannel::Shutdown => break 'first_outer,
                                        }
                                    }
                                }
                            }
                            println!("done OM");
                            tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            if ping_hr {
                                tx_om_to_hr.send(Job::ProductionAgent).unwrap();
                            }
                        }
                        else if let ServiceDirectorDecisionType::IncreaseJobResources(job_wanted) = val.decision {
                            // make the thread active to the clock
                            let mut ping_hr = false;
                            tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            'outer: loop {
                                if *exail_om_clone.read().unwrap().money.read().unwrap() <= 0 {
                                    tx_to_rustyline_om.send(Err("Not enough money to continue".to_string())).unwrap();
                                    break;
                                }
                                let tm_worker = exail_om_clone.read().unwrap().get_team_manager_by_job(Job::OfficeManager);
                                if let Some(tm_om_worker) = tm_worker {
                                    let mut all_om_free = true;
                                    if let WorkerEnum::TeamManager(tm) = &tm_om_worker.read().unwrap().job {
                                        for om_arc in &tm.subteam {
                                            let is_free = {
                                                let om_read = om_arc.read().unwrap();
                                                if let WorkerEnum::OfficeManager(om) = &om_read.job {
                                                    std::mem::discriminant(&om.status) == std::mem::discriminant(&OfficeManagerStatus::Free)
                                                } else {
                                                    false
                                                }
                                            };
                                            if !is_free {
                                                all_om_free = false;
                                                continue;
                                            }
                                            if exail_om_clone.read().unwrap().can_attribute_profile_to_office(&job_wanted) {
                                                ping_hr = true;
                                            }
                                            else {
                                                let category = match &job_wanted {
                                                    Job::LogisticsAgent => BuildingCategory::Storage(None),
                                                    Job::ProductionAgent => BuildingCategory::Workshop,
                                                    _ => BuildingCategory::Office,
                                                };
                                                if let Ok(building_workshop) = exail_om_clone.read().unwrap().check_if_office_unfurnished(&category) {
                                                    if *exail_om_clone.read().unwrap().money.read().unwrap() - ((OFFICE_MENSUAL_COST + OFFICE_ONESHOT_COST) as isize) < 0 {
                                                        tx_to_rustyline_om.send(Err("Not enough money to furnish the building".to_string())).unwrap();
                                                        break 'outer;
                                                    }
                                                    *building_workshop.write().unwrap().affected.write().unwrap() = true;
                                                    let mut om_write = om_arc.write().unwrap();
                                                    if let WorkerEnum::OfficeManager(om) = &mut om_write.job {
                                                        match &job_wanted {
                                                            Job::LogisticsAgent => om.status = OfficeManagerStatus::FurnishOffice(BuildingCategory::Storage(None)),
                                                            Job::ProductionAgent => om.status = OfficeManagerStatus::FurnishOffice(BuildingCategory::Workshop),
                                                            _ => om.status = OfficeManagerStatus::FurnishOffice(BuildingCategory::Office),
                                                        }
                                                        om.busy_for = OFFICE_MANAGER_FURNISH_TIME;
                                                    }
                                                    all_om_free = false;
                                                    ping_hr = true;
                                                }
                                                else if !ping_hr {
                                                    let mut om_write = om_arc.write().unwrap();
                                                    if let WorkerEnum::OfficeManager(om) = &mut om_write.job {
                                                        match &job_wanted {
                                                            Job::LogisticsAgent => om.status = OfficeManagerStatus::RentOffice(BuildingCategory::Storage(None)),
                                                            Job::ProductionAgent => om.status = OfficeManagerStatus::RentOffice(BuildingCategory::Workshop),
                                                            _ => om.status = OfficeManagerStatus::RentOffice(BuildingCategory::Office),
                                                        }
                                                        om.busy_for = OFFICE_MANAGER_RENT_TIME;
                                                    }
                                                    all_om_free = false;
                                                }
                                            }
                                        }
                                    }
                                    // end when rent+furnish done or asked HR (ie work fully done)
                                    if all_om_free && ping_hr /*|| all_om_free */ {
                                        break;
                                    }
                                    // else, Ask clock for next_month()
                                    tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                                    if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_om.recv() {
                                        match clock_val {
                                            ToTMChannel::Rustyline(_) => {
                                                continue;
                                            }
                                            ToTMChannel::Clock(_) => {
                                                continue;
                                            },
                                            ToTMChannel::Shutdown => break 'first_outer,
                                        }
                                    }
                                }
                            }
                            println!("done OM");
                            tx_to_clock_om.send(TeamManagerToClockMessage { job: Job::OfficeManager, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                            if ping_hr {
                                tx_om_to_hr.send(job_wanted).unwrap();
                            }
                        }
                    }
                }
            }
        }
    });






    let exail_hr_clone = exail.clone();
    let tx_to_clock_hr = tx_to_clock.clone();
    let tx_to_rustyline_hr = tx_to_rustyline.clone();
    let hr_handle = thread::spawn(move || {
        'first_outer: loop {
            if let Ok(val) = rx_hr_from_om.recv() {
                println!("ping HR");
                tx_to_clock_hr.send(TeamManagerToClockMessage { job: Job::HumanResources, message: ClockThreadMessage::ThreadWorkStart }).unwrap_or_else(|_| println!("SendUnwrapError"));
                let mut hired = false;
                'outer: loop { // ?
                    let tm_worker = exail_hr_clone.read().unwrap().get_team_manager_by_job(Job::HumanResources);
                    if let Some(tm_hr_worker) = tm_worker {
                        let mut all_hr_free = true;
                        if let WorkerEnum::TeamManager(tm) = &tm_hr_worker.read().unwrap().job {
                            for hr_arc in &tm.subteam {
                                let is_free = {
                                    let hr_read = hr_arc.read().unwrap();
                                    if let WorkerEnum::HumanResources(hr) = &hr_read.job {
                                        std::mem::discriminant(&hr.status) == std::mem::discriminant(&HumanResourcesStatus::Free)
                                    } else {
                                        false
                                    }
                                };
                                if !is_free {
                                    all_hr_free = false;
                                    continue;
                                }
                                if !hired {
                                    if let Some(profile) = exail_hr_clone.read().unwrap().get_profile(&val) {
                                        // hire
                                        if !exail_hr_clone.read().unwrap().can_attribute_profile_to_office(&val) {
                                            tx_to_rustyline_hr.send(Err("Can't attribute Job to Office".to_string())).unwrap();
                                            break 'outer; 
                                        }
                                        let mut hr_write = hr_arc.write().unwrap();
                                        if let WorkerEnum::HumanResources(hr) = &mut hr_write.job {
                                            hr.status = HumanResourcesStatus::HireProfile(val.clone(), None, None);
                                            hr.busy_for = HUMAN_RESOURCES_HIRE_TIME;
                                        }
                                        *profile.0.write().unwrap().hired_in_progress.write().unwrap() = true;
                                        all_hr_free = false;
                                        hired = true;
                                    }
                                    else {
                                        let mut hr_write = hr_arc.write().unwrap();
                                        if let WorkerEnum::HumanResources(hr) = &mut hr_write.job {
                                            hr.status = HumanResourcesStatus::ProspectProfiles(vec![val.clone()]);
                                            hr.busy_for = HUMAN_RESOURCES_PROSPECT_TIME;
                                        }
                                        all_hr_free = false;
                                    }
                                }
                            }
                        }
                        if all_hr_free {
                            break;
                        }
                        tx_to_clock_hr.send(TeamManagerToClockMessage { job: Job::HumanResources, message: ClockThreadMessage::ThreadCycleCompleted }).unwrap_or_else(|_| println!("SendUnwrapError"));
                        if let Ok(clock_val) = rx_bidirectionnal_clock_rustyline_to_tm_rh.recv() {
                            match clock_val {
                                ToTMChannel::Rustyline(_) => {
                                    continue;
                                }
                                ToTMChannel::Clock(_) => {
                                    continue;
                                },
                                ToTMChannel::Shutdown => break 'first_outer,
                            }
                        }
                    }
                }
                println!("done HR");
                tx_to_clock_hr.send(TeamManagerToClockMessage { job: Job::HumanResources, message: ClockThreadMessage::ThreadWorkDone }).unwrap_or_else(|_| println!("SendUnwrapError"));
                //break;
            }
        }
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
