use crate::structs_enums_api::*;
use crate::*;
use rustyline::Editor;
use rustyline::history::FileHistory;

pub fn automatic_gamemode(command: MyCommand, line: String, rl: &mut Editor<(), FileHistory>, exail: &mut Arc<RwLock<Company>>, no_profit_months_counter: &usize) {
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