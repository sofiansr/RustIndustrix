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
    let handle = thread::spawn(move || {
        // clock
    });




    
    let (tx_to_main, rx_from_rustyline) = channel::<ServiceDirectorDecision>(); // de rustyline a ici
    let (tx_to_rustyline, rx_from_main) = channel::<core::result::Result<(), String>>();  // d'ici a rustyline

    let (tx_to_tm_pm, rx_from_pass_tm_pm) = channel::<ServiceDirectorDecision>(); // de la passerelle au TM
    let (tx_to_pass, rx_from_tm_pm) = channel::<core::result::Result<(), String>>(); // du TM à la passerelle

    let tx_to_rustyline_cl_tm_pm: Sender<std::result::Result<(), String>> = tx_to_rustyline.clone();   // du TM a rustyline


    let handle = thread::spawn(move || {
        loop {
            // les commandes du TM PM arrivent ici depuis la passerelle
            if let Ok(val) = rx_from_pass_tm_pm.recv() {
                match val.command {
                    CommandEnum::ProductionIncreaseComponents => {
                        // traitement
                    }
                    CommandEnum::ProductionIncreaseProducts => {
                        // traitement
                    }
                    _ => unreachable!()
                }
                println!("aaaaa");
                // traitement du pm manager
                if true {    // if error dans un des threads des managers
                    tx_to_rustyline_cl_tm_pm.send(Err("err".to_string())).unwrap();  // envoi de l'erreur a rustyline pour affichage
                }
            }

            // tx_response_tm_pm a cloner partout ("envoyeur universel vers rustyline pour chaque tm")
            // rx_response_tm_pm ("receveur universel depuis n'importe quel tm")
        }
        
    });

    let handle = thread::spawn(move || {
        loop {
            if let Ok(val) = rx_from_rustyline.recv() {
                // les commandes rustyline arrivent ici
                // match de la command
                // envoi de la commande au thread concerné
                match val.decision {
                    ServiceDirectorDecisionType::ProductionIncreaseComponents(_) => tx_to_tm_pm.send(val).unwrap(),
                    ServiceDirectorDecisionType::ProductionIncreaseProducts(_) => tx_to_tm_pm.send(val).unwrap(),
                    ServiceDirectorDecisionType::CommercialIncreaseOrders(_) => unimplemented!(),
                    ServiceDirectorDecisionType::CommercialFocusOrders => unimplemented!(),
                    ServiceDirectorDecisionType::IncreaseStorageRessources => unimplemented!(),
                    ServiceDirectorDecisionType::IncreaseProductionRessources => unimplemented!(),
                    ServiceDirectorDecisionType::IncreaseJobRessources(_) => unimplemented!(),
                    
                    _ => {}
                }
                println!("bbbbbbb");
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
    loop {
        if old_money > *exail.write().unwrap().money.read().unwrap() {
            no_profit_months_counter+=1;
        }
        else{
            no_profit_months_counter = 0;
        }
        old_money = *exail.write().unwrap().money.read().unwrap();

        
        
        
        //handle.join().unwrap();
        
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let tokens_lst = tokenize_input(&line); // [ Token{Command("Help")} ]
                let result = validate(tokens_lst, is_automatic_gamemode);
                if let Ok(command) = result {
                    if !is_automatic_gamemode {
                        manual_gamemode(command, line, &mut rl, &mut exail, &no_profit_months_counter);
                    }
                    else {
                        automatic_gamemode(command, line, &mut rl, &mut exail, &tx_to_main, &rx_from_main);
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
