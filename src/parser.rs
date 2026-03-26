pub enum MyCommand {
    Help,
    Display,
    NextMonth,
    Exit,
    // MANUAL GAMEMODE :
    ProspectCustomer,
    SellToCustomer(Option<String>),
    DeliverToCustomer(Option<String>),
    ProspectSupplier,
    BuyComponents(Option<String>),
    ProduceProduct,
    RentOffice(Option<String>),
    FurnishOffice(Option<String>),
    ProspectProfiles(Option<String>),
    HireProfile(Option<String>),
    // AUTOMATIC GAMEMODE
    ProductionIncreaseComponents(Option<String>),
    ProductionIncreaseProducts(Option<String>),
    CommercialIncreaseOrders(Option<String>),
    CommercialFocusOrders(Option<String>),
    IncreaseStorageRessources(Option<String>),
    IncreaseProductionRessources(Option<String>),
    IncreaseJobRessources(Option<String>)
}

pub enum Token {
    Command(String),
    Value(String),
}

pub fn tokenize_input(input: &str) -> Vec<Token> {
    // command value(s)
    // for eg:
    // ProspectCustomer
    // ProspectProfiles Commercial,OfficeManager
    let str_tokens: Vec<_> = input.split(' ').collect();
    let mut tokens = Vec::new();
    for (index, token) in str_tokens.iter().enumerate() {
        if index == 0 {
            // First token must be the command
            tokens.push(Token::Command(token.to_string()));
        }
        else if !token.is_empty(){
            tokens.push(Token::Value(token.to_string()));
        }
    }
    tokens
}

pub fn validate(tokens: Vec<Token>, is_automatic_gamemode: bool) -> std::result::Result<MyCommand, String> {
    if tokens.is_empty() {
        return Err("write something".to_string()); // never reached (????)
    }
    let option = &tokens.get(1); // try to get option (tokens[1])
    let command = if let Token::Command(cmd) = &tokens[0] {
        if !is_automatic_gamemode {
            match cmd.to_lowercase().as_str() {
                "help" | "h" => {
                    Ok(MyCommand::Help)
                }
                "display" | "d" => Ok(MyCommand::Display),
                "prospectcustomer" | "pc" => Ok(MyCommand::ProspectCustomer),
                "selltocustomer" | "stc" => {
                    match option {
                        Some(_) => Ok(MyCommand::SellToCustomer(Some({
                            let options = if let Token::Value(val) = &tokens[1] {
                                val
                                }
                                else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            Err("Please enter a number".to_string())
                        }
                    }
                },
                "delivertocustomer" | "dtc" => {
                    match option {
                        Some(_) => Ok(MyCommand::DeliverToCustomer(Some({
                            let options = if let Token::Value(val) = &tokens[1] {
                                val
                                }
                                else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            Err("Please enter a number".to_string())
                        }
                    }
                },
                "prospectsupplier" | "ps" => Ok(MyCommand::ProspectSupplier),
                "buycomponents" | "bc" => {
                    match option {
                        Some(_) => Ok(MyCommand::BuyComponents(Some({
                            let options = if let Token::Value(val) = &tokens[1] {
                                val
                                }
                                else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            Err("Please enter a number between 1 and 5".to_string())
                        }
                    }
                }
                "produceproduct" | "pp"=> Ok(MyCommand::ProduceProduct),
                "rentoffice" | "ro" => {
                    match option {
                        Some(_) => Ok(MyCommand::RentOffice(Some({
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
                "furnishoffice" | "fo" => {
                    match option {
                        Some(_) => Ok(MyCommand::FurnishOffice(Some({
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
                "prospectprofiles" | "ppr" => {
                    match option{
                        Some(_) => Ok(MyCommand::ProspectProfiles(Some({
                            let get = |i| match tokens.get(i) {
                                Some(Token::Value(val)) => val,
                                _ => "",
                            };
                            let option_one   = get(1);      // at least one job provided
                            let option_two   = get(2);      // 2 jobs, if not then ""
                            let option_three = get(3);      // 3, if not then ""
                            let option_four = get(4);       // quick check to see if user provided more than 3 args
                            if !option_four.is_empty() {          // ""
                                log::warn!("User provided more than 3 Profiles or no Profile at all");
                                return Err("Please give 3 profiles".to_string());
                            }
                            let full_str = format!("{} {} {}", option_one, option_two, option_three); // "Commercial Commercial Commercial"
                            full_str
                        }))),
                        None =>{
                            log::warn!("User provided more than 3 Profiles or no Profile at all");
                            Err("Please give 3 profiles".to_string())
                        }
                    }
                },
                "hireprofile" | "hp" => {
                    match option{
                        Some(_) => Ok(MyCommand::HireProfile(Some({
                            let get = |i| match tokens.get(i) {
                                Some(Token::Value(val)) => val,
                                _ => "",
                            };
                            let option_one   = get(1);      // one Job provided
                            let option_two   = get(2);      // one TeamManager/ServiceDirector, so another Job/JobService provided
                            let option_three = get(3);      // quick check to see if user provided more than 3 args
                            if !option_three.is_empty() {         // ""
                                log::warn!("User gave more than 2 arguments or no arguments at all in the HireProfile Command call");
                                return Err("Please give 1 Job".to_string());    // a preciser
                            }
                            let full_str = format!("{} {} {}", option_one, option_two, option_three);
                            full_str
                        }))),
                        None =>{
                            Err("Please give a profile to hire".to_string())
                        }
                    }
                },
                "nextmonth" | "n" | "nm" => {
                    Ok(MyCommand::NextMonth)
                }
                "exit" | "q" => Ok(MyCommand::Exit),
                //"1" | "2" => {Ok(MyCommand)},
                _ => {
                    log::warn!("{} is an unknown Command", cmd);
                    Err("Not a command".to_string()) // reached
                }
            }
        }
        else {
            match cmd.to_lowercase().as_str() {
                "help" | "h" => {
                    Ok(MyCommand::Help)
                }
                "display" | "d" => Ok(MyCommand::Display),
                "productionincreasecomponents" | "pic" => {
                    match option{
                        Some(_) => Ok(MyCommand::ProductionIncreaseComponents(Some({
                            let get = |i| match tokens.get(i) {
                                Some(Token::Value(val)) => val,
                                _ => "",
                            };
                            let option_one   = get(1);      // quantity of Components wanted
                            let option_two   = get(2);      // priority
                            let option_three = get(3);       // quick check to see if user provided more than 2 args
                            if !option_three.is_empty() {          // ""
                                log::warn!("User provided more than 2 args in the ProductionIncreaseComponents Command");
                                return Err("Please give a number of Components and a priority".to_string());
                            }
                            let full_str = format!("{} {} {}", option_one, option_two, option_three);
                            full_str
                        }))),
                        None =>{
                            log::warn!("User provided no args at all in the ProductionIncreaseComponents Command");
                            Err("Please give a number of Components and a priority".to_string())
                        }
                    }
                },
                "productionincreaseproducts" | "pip" => {
                    match option{
                        Some(_) => Ok(MyCommand::ProductionIncreaseProducts(Some({
                            let get = |i| match tokens.get(i) {
                                Some(Token::Value(val)) => val,
                                _ => "",
                            };
                            let option_one   = get(1);      // quantity of Products wanted
                            let option_two   = get(2);      // priority
                            let option_three = get(3);       // quick check to see if user provided more than 2 args
                            if !option_three.is_empty() {          // ""
                                log::warn!("User provided more than 2 args in the ProductionIncreaseProducts Command");
                                return Err("Please give a number of Products and a priority".to_string());
                            }
                            let full_str = format!("{} {} {}", option_one, option_two, option_three);
                            full_str
                        }))),
                        None =>{
                            log::warn!("User provided no args at all in the ProductionIncreaseProducts Command");
                            Err("Please give a number of Products and a priority".to_string())
                        }
                    }
                },
                "commercialincreaseorders" | "cio" => {
                    match option{
                        Some(_) => Ok(MyCommand::CommercialIncreaseOrders(Some({
                            let get = |i| match tokens.get(i) {
                                Some(Token::Value(val)) => val,
                                _ => "",
                            };
                            let option_one   = get(1);      // desired quantity of Products to be delivered
                            let option_two   = get(2);      // priority
                            let option_three = get(3);       // quick check to see if user provided more than 2 args
                            if !option_three.is_empty() {          // ""
                                log::warn!("User provided more than 2 args in the CommercialIncreaseOrders Command");
                                return Err("Please give a number of Products to deliver and a priority".to_string());
                            }
                            let full_str = format!("{} {} {}", option_one, option_two, option_three);
                            full_str
                        }))),
                        None =>{
                            log::warn!("User provided no args at all in the CommercialIncreaseOrders Command");
                            Err("Please give a number of Products to deliver and a priority".to_string())
                        }
                    }
                },
                "commercialfocusorders" | "cfo" => {
                    match option {
                        Some(_) => Ok(MyCommand::CommercialFocusOrders(Some({
                            let options = if let Token::Value(val) = &tokens[1] {
                                val
                                }
                                else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            log::warn!("User provided no args at all in the CommercialFocusOrders Command");
                            Err("Please enter a priority between 1 and 5".to_string())
                        }
                    }
                },
                "increasestorageressources" | "isr" => {
                    match option {
                        Some(_) => Ok(MyCommand::IncreaseStorageRessources(Some({
                            let options = if let Token::Value(val) = &tokens[1] {
                                val
                                }
                                else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            log::warn!("User provided no args at all in the IncreaseStorageRessources Command");
                            Err("Please enter a priority between 1 and 5".to_string())
                        }
                    }
                },
                "increaseproductionressources" | "ipr" => {
                    match option {
                        Some(_) => Ok(MyCommand::IncreaseProductionRessources(Some({
                            let options = if let Token::Value(val) = &tokens[1] {
                                val
                                }
                                else{
                                ""
                            };
                            options.to_string()
                        }))),
                        None => {
                            log::warn!("User provided no args at all in the IncreaseProductionRessources Command");
                            Err("Please enter a priority between 1 and 5".to_string())
                        }
                    }
                },
                "increasejobressources" | "ijr" => {
                    match option{
                        Some(_) => Ok(MyCommand::IncreaseJobRessources(Some({
                            let get = |i| match tokens.get(i) {
                                Some(Token::Value(val)) => val,
                                _ => "",
                            };
                            let option_one   = get(1);      // what Job user wants to hire 
                            let option_two   = get(2);      // priority
                            let option_three = get(3);       // quick check to see if user provided more than 2 args
                            if !option_three.is_empty() {
                                log::warn!("User provided more than 2 args in the IncreaseJobRessources Command");
                                return Err("Please give a Job to hire and a priority".to_string());
                            }
                            if option_one.is_empty() || option_two.is_empty() {
                                log::warn!("User did not provide both a Job and a priority in the IncreaseJobRessources Command");
                                return Err("Please give a Job to hire and a priority".to_string());
                            }
                            format!("{} {}", option_one, option_two)
                        }))),
                        None =>{
                            log::warn!("User provided no args at all in the IncreaseJobRessources Command");
                            Err("Please give a Job to hire and a priority".to_string())
                        }
                    }
                },
                "nextmonth" | "n" | "nm" => {
                    Ok(MyCommand::NextMonth)
                }
                "exit" | "q" => Ok(MyCommand::Exit),
                _ => {
                    log::warn!("{} is an unknown Command", cmd);
                    Err("Not a command".to_string()) // reached
                }
            }
        }
        
    }
    else{
        Err("Error".to_string()) // never reached
    };
    command
}