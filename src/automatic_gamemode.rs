use crate::structs_enums_api::*;
use crate::*;
use rustyline::Editor;
use rustyline::history::FileHistory;
use std::thread;



pub fn automatic_gamemode(command: MyCommand, line: String, rl: &mut Editor<(), FileHistory>, exail: &mut Arc<RwLock<Company>>, tx_to_main: &Sender<core::result::Result<Command, String>>, 
                                                                                                                                rx_from_main: &Receiver<core::result::Result<Command, String>> ) {
    match command {
        MyCommand::Help => {
            log::info!("User ran Help Command");
            println!("{}", help());
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::Display => {
            log::info!("User ran Display Command");
            println!("{}", exail.read().unwrap());
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::ProductionIncreaseComponents(string_command) => {
            // envoi de la commande+priorité au thread du directeur concerné
            // ou enregistrement de la commande+priorité dans un director

            tx_to_main.send(Ok(Command { command:CommandEnum::ProductionIncreaseComponents, time: 2, priority: 2})).unwrap();
            //tx_to_main.send(Err("sqd".to_string())).unwrap();

            /*
            let mut qds = exail.clone();
            let handle = thread::spawn(move || {
                let mut ds = qds.read().unwrap();
                let test = ds.workers.clone();
            });
            handle.join().unwrap();
            */

            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::ProductionIncreaseProducts(string_command) => {
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::CommercialIncreaseOrders(string_command) => {
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::CommercialFocusOrders(string_command) => {
            if let Some(string) = string_command {
                let priority: usize = string.parse().unwrap_or(6);
                if priority > 5 {
                    red_error("The priority provided is not valid");
                    log::warn!("The priority provided by user ({}) is not valid for CommercialFocusOrders Command", priority);
                    return;
                }

            }
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::IncreaseStorageRessources(string_command) => {
            if let Some(string) = string_command {
                let priority: usize = string.parse().unwrap_or(6);
                if priority > 5 {
                    red_error("The priority provided is not valid");
                    log::warn!("The priority provided by user ({}) is not valid for IncreaseStorageRessources Command", priority);
                    return;
                }

            }
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::IncreaseProductionRessources(string_command) => {
            if let Some(string) = string_command {
                let priority: usize = string.parse().unwrap_or(6);
                if priority > 5 {
                    red_error("The priority provided is not valid");
                    log::warn!("The priority provided by user ({}) is not valid for IncreaseProductionRessources Command", priority);
                    return;
                }

            }
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::IncreaseJobRessources(string_command) => {
            let _ = rl.add_history_entry(line.as_str());
        }
        MyCommand::Exit =>{
            log::info!("User ran Exit Command");
            // break
        }
        _ => {

        }
    }
}