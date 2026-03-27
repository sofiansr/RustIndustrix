use crate::structs_enums_api::*;
use crate::*;
use std::sync::RwLock;
use std::sync::Arc;



impl Company {
    pub fn next_month(&mut self) {
        *self.months_passed.write().unwrap() += 1;
        *self.money.write().unwrap() -= *self.monthly_costs.read().unwrap() as isize;
        let mut components_used = 0;
        let mut money_spent = 0;
        let mut to_hire_lst: Vec<Arc<RwLock<Worker>>> = Vec::new(); // Rc::new(RefCell::new(worker))
        for worker in self.workers.read().unwrap().iter() {
            {
                let mut w = worker.write().unwrap();
                match &mut w.job {
                    WorkerEnum::ServiceDirector(sd) => {
                        if std::mem::discriminant(&sd.status) != std::mem::discriminant(&ServiceDirectorStatus::Free) && sd.busy_for > 0 {
                            sd.busy_for -= 1;
                            if sd.busy_for == 0 {
                                sd.status = ServiceDirectorStatus::Free;
                            }
                        }
                    }
                    WorkerEnum::TeamManager(tm) => {
                        if std::mem::discriminant(&tm.status) != std::mem::discriminant(&TeamManagerStatus::Free) && tm.busy_for > 0 {
                            tm.busy_for -= 1;
                            if tm.busy_for == 0 { tm.status = TeamManagerStatus::Free; }
                        }
                    }
                    WorkerEnum::PurchasingManager(pm) => {
                        if std::mem::discriminant(&pm.status) != std::mem::discriminant(&PurchasingManagerStatus::Free) && pm.busy_for > 0 {
                            pm.busy_for -= 1;
                            if pm.busy_for == 0 {
                                match pm.status{
                                    PurchasingManagerStatus::ProspectSupplier => {
                                        let supplier = pm.prospect();
                                        self.suppliers.write().unwrap().push(Arc::new(RwLock::new(supplier)));
                                        green_message_log("A Purchasing Manager just finished prospecting a Supplier and is now free");
                                    }
                                    PurchasingManagerStatus::BuyComponents(quantity_wanted) => {
                                        // same issue than ProductionAgent
                                        // removing Components from Supplier from here avoids having mutliple PM buy the same components
                                        let eligible_supplier = self.get_affected_supplier();
                                        let check_storage = self.can_store_components(quantity_wanted);
                                        if check_storage{
                                            match eligible_supplier{
                                                Some(supplier) => {
                                                    let result = pm.buy(quantity_wanted, &mut supplier.write().unwrap()); // -10 components
                                                    match result{
                                                        Ok(components) =>{
                                                            let storage_try = self.store_components(components);
                                                            match storage_try{
                                                                Ok(_) => {
                                                                    // buy and store opperation sucess
                                                                    // money AND storage already debited and checked (from main.rs), and Components already given from main.rs
                                                                    // avoids having 2 PM buying Components at Storage edge cases
                                                                    *supplier.write().unwrap().affected.write().unwrap() = false;
                                                                    green_message_log(&format!("A Purchasing Manager just finished buying {} Components and is now free", components));
                                                                    money_spent += components*COMPONENT_PRICE;
                                                                }
                                                                Err(err) => {
                                                                    // not reachable
                                                                    println!("{}", err);
                                                                    log::error!("{}", &format!("/!\' User tried to BuyComponents {} but not enough storage is available", quantity_wanted));
                                                                }
                                                            }
                                                        }
                                                        Err(err) => println!("{}", err)
                                                    }
                                                }
                                                None =>{
                                                    log::warn!("{}", &format!("User tried to BuyComponents {} but all Suppliers are out of stock", quantity_wanted));
                                                    println!("No Suppliers available");
                                                }
                                            }
                                        }
                                        else{
                                            // unreachable
                                            log::warn!("Not enough Storage to store the amount of components user specified for BuyComponents {} Command", quantity_wanted);
                                        }
                                    }
                                    _ => {}
                                }
                                pm.status = PurchasingManagerStatus::Free;
                            }
                        }
                    }
                    WorkerEnum::LogisticsAgent(la) => {
                        if std::mem::discriminant(&la.status) != std::mem::discriminant(&LogisticsAgentStatus::Free) && la.busy_for > 0 {
                            la.busy_for -= 1;
                            if la.busy_for == 0 { la.status = LogisticsAgentStatus::Free; }
                        }
                    }
                    WorkerEnum::ProductionAgent(pa) => {
                        if std::mem::discriminant(&pa.status) != std::mem::discriminant(&ProductionAgentStatus::Free) {
                            pa.busy_for -= 1;
                            if pa.busy_for == 0 {
                                let check= self.can_store_products(1);
                                if check{
                                    /*  little sneaky fix here :
                                    *   we're now removing components in front to avoid having 2 ProductionAgent using
                                    *   the same Components
                                    *   for eg, if we had 7 components in stock, that was enough to have 2 PA to start working
                                    *   which is incorrect
                                    *   in short, Components are removed in real-time
                                    */
                                    // we can now produce safely because the front already checked that enough Components were available
                                    let product = pa.produce(PRODUCTION_AGENT_COMPONENTS_NEEDED);
                                    components_used = PRODUCTION_AGENT_COMPONENTS_NEEDED;
                                    match product{
                                        Ok(product) =>{
                                            let storage_try = self.store_products(product);
                                            match storage_try{
                                                Ok(_) => {
                                                    pa.status = ProductionAgentStatus::Free;
                                                    green_message_log("A Production Agent just finished producing a Product and is now free");
                                                }
                                                Err(err) => println!("{}", err),
                                            }
                                        }
                                        Err(err) => print!("{}", err)
                                    }
                                }
                                else{
                                    println!("WARNING: ProductionAgent can't store his Product. He'll stay busy until enough storage is available")
                                }
                            }
                        }
                    }
                    WorkerEnum::QualityManager(qm) => {
                        if std::mem::discriminant(&qm.status) != std::mem::discriminant(&QualityManagerStatus::Free) && qm.busy_for > 0 {
                            qm.busy_for -= 1;
                            if qm.busy_for == 0 { qm.status = QualityManagerStatus::Free; }
                        }
                    }
                    WorkerEnum::HumanResources(hr) => {
                        if std::mem::discriminant(&hr.status) != std::mem::discriminant(&HumanResourcesStatus::Free) && hr.busy_for > 0 {
                            hr.busy_for -= 1;
                            if hr.busy_for == 0 {
                                match &hr.status{
                                    HumanResourcesStatus::ProspectProfiles(profiles_wanted)=>{
                                        let profiles = hr.prospect_new(profiles_wanted.to_vec());
                                        match profiles{
                                            Ok(profiles) =>{
                                                // TODO oneline log
                                                for profile in profiles {
                                                    let prf = Arc::new(RwLock::new(profile));
                                                    self.profiles.write().unwrap().push(prf);
                                                }
                                                // self.profiles.write().unwrap().extend(profiles);
                                                print!("{}", "A Human Resources just finished prospecting the following Profiles : ".to_string().green());
                                                for worker in profiles_wanted{
                                                    print!("{}", format!("{}, ", worker).green());
                                                }
                                                green_message("and is now free");
                                                hr.status = HumanResourcesStatus::Free;
                                            }
                                            Err(err) => println!("{}", err)
                                        }
                                    }
                                    HumanResourcesStatus::HireProfile(profile, job_managed, service_managed) =>{
                                        let worker = hr.hire_new(profile, job_managed, service_managed);
                                        match worker{
                                            Ok(worker) =>{
                                                green_message_log(&format!("A Human Resources just finished hiring a {} Profile and is now free", profile));
                                                hr.status = HumanResourcesStatus::Free;
                                                to_hire_lst.push(Arc::new(RwLock::new(worker)))
                                            }
                                            Err(err) =>{
                                                println!("{}",err)
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    WorkerEnum::OfficeManager(om) => {
                        if std::mem::discriminant(&om.status) != std::mem::discriminant(&OfficeManagerStatus::Free) && om.busy_for > 0 {
                            om.busy_for -= 1;
                            if om.busy_for == 0 {
                                match &om.status{
                                    OfficeManagerStatus::RentOffice(office_wanted) =>{
                                        let office = om.rent(office_wanted.clone(), &mut self.money.write().unwrap());
                                        match office{
                                            Ok(building) =>{
                                                *self.monthly_costs.write().unwrap() += building.mensual_cost;
                                                if let BuildingCategory::Storage(ref storage) = building.category{
                                                    self.storages.write().unwrap().push(storage.clone().unwrap());
                                                    // note that this storage can't store things because it's not furnished (logical)
                                                }
                                                green_message_log(&format!("A Office Manager just finished renting a {} and is now free", building.category));
                                                self.buildings.write().unwrap().push(Arc::new(RwLock::new(building)));
                                                om.status = OfficeManagerStatus::Free;
                                            }
                                            Err(err) =>{
                                                println!("{}", err);
                                                log::warn!("{}", &format!("User tried to RentOffice a {} but doesn't have enough money ({})", office_wanted, self.money.read().unwrap()));
                                            }
                                        }
                                    }
                                    OfficeManagerStatus::FurnishOffice(building_category_wanted) =>{
                                        let mut found = false;
                                        for building in self.buildings.write().unwrap().iter() {
                                            let mut building_rwl = building.write().unwrap();
                                            if std::mem::discriminant(&building_rwl.category) == std::mem::discriminant(building_category_wanted) && !building_rwl.is_furnished && *building_rwl.affected.read().unwrap(){
                                                let result = om.furnish(&mut building_rwl, &mut self.money.write().unwrap());
                                                match result{
                                                    Ok(_) => {
                                                        found = true;
                                                        green_message_log(&format!("A Office Manager just finished furnishing a {} and is now free", building_rwl.category));
                                                        money_spent += building_rwl.one_shot_cost;
                                                        *building_rwl.affected.write().unwrap() = false;
                                                        break
                                                    },
                                                    Err(err) => {
                                                        println!("{}", err);
                                                        log::warn!("{}", &format!("User tried to FurnishOffice a {} but doesn't have enough money ({})", building_category_wanted, self.money.read().unwrap()));
                                                        break
                                                    }
                                                }
                                            }
                                        }
                                        if !found{
                                            println!("No unfurnished Building for your input");
                                            log::warn!("{}", &format!("User tried to FurnishOffice a {} but either all {} are already furnished or no {} exists", building_category_wanted, building_category_wanted, building_category_wanted));
                                        }
                                        else{
                                            om.status = OfficeManagerStatus::Free;
                                        }
                                    }
                                    _ =>{}
                                }
                            }
                        }
                    }
                    WorkerEnum::Commercial(c) => {
                        if std::mem::discriminant(&c.status) != std::mem::discriminant(&CommercialStatus::Free) && c.busy_for > 0 {
                            c.busy_for -= 1;
                            if c.busy_for == 0 {
                                match c.status{
                                    CommercialStatus::ProspectCustomer =>{
                                        // traitement du main :
                                        let mut id = 1;
                                        for customer in self.customers.read().unwrap().iter() {
                                            if customer.read().unwrap().id == id{
                                                id+=1;
                                            }
                                        }
                                        self.customers.write().unwrap().push(Arc::new(RwLock::new(c.prospect(id))));
                                        green_message_log("A Commercial just finished prospecting a Customer and is now free");
                                    }
                                    CommercialStatus::SellToCustomer(customer_id) =>{
                                        let customer = self.get_affected_customer_no_order_by_id(customer_id);
                                        match customer {
                                            Ok(customer) => {
                                                let qty = c.sell(customer.clone(), *self.months_passed.read().unwrap());
                                                *self.last_sold_quantities.write().unwrap() += qty;
                                                customer.write().unwrap().is_first_order = false;
                                                customer.write().unwrap().affected = false;
                                                green_message_log("A Commercial just finished selling an Order to a Customer and is now free");
                                            }
                                            Err(err) => {
                                                println!("No customer without order");
                                                red_error_log(&format!("Customer ID n°{} not found for SellToCustomer Command", customer_id));
                                                println!("{}", err)
                                            }
                                        }
                                    }
                                    CommercialStatus::DeliverToCustomer(customer_id) => {
                                        let customer = self.get_affected_customer_with_order_by_id(customer_id);
                                        match customer{
                                            Ok(customer) =>{
                                                // destock products
                                                let worker = self.get_logistics_agent();
                                                match worker{
                                                    Some(worker) =>{
                                                        if let WorkerEnum::LogisticsAgent(la) = &worker.read().unwrap().job{
                                                            let products = la.get_products(customer.read().unwrap().order.read().unwrap().clone().unwrap().quantity);
                                                            // safe unwrap because get_customer checked if there is an order in customer
                                                            match products{
                                                                Ok(products) =>{
                                                                    let delivery = c.deliver(customer.clone(), products, *self.months_passed.read().unwrap());
                                                                    match delivery {
                                                                        Ok(money) => {
                                                                            customer.write().unwrap().affected = false;
                                                                            *self.money.write().unwrap() += money;
                                                                            green_message_log(&format!("A Commercial just finished delivering {} products to Customer n°{} and is now free", products, customer_id))
                                                                        },
                                                                        Err(err) => {
                                                                            // log in commercial.rs
                                                                            println!("{}", err);
                                                                        }
                                                                    }
                                                                }
                                                                Err(err) => println!("{}", err) // log in logistics_agent.rs
                                                            }
                                                        }
                                                    }
                                                    None =>{
                                                        println!("Can't deliver because no LogisticsAgent available");
                                                        log::warn!("{}", "User tried DeliverToCustomer but no LogisticsAgent is available");
                                                    }
                                                }
                                            }
                                            Err(err) => {
                                                println!("{}", err);
                                                log::warn!("{}", &format!("User tried DeliverToCustomer but Customer n°{} does not exist or is already being delivered", customer_id));
                                            }
                                        }
                                    }
                                    CommercialStatus::Free => {}
                                }
                                c.status = CommercialStatus::Free;
                            }
                        }
                    }
                    WorkerEnum::MarketingManager(mm) => {
                        if std::mem::discriminant(&mm.status) != std::mem::discriminant(&MarketingManagerStatus::Free) && mm.busy_for > 0 {
                            mm.busy_for -= 1;
                            if mm.busy_for == 0 { mm.status = MarketingManagerStatus::Free; }
                        }
                    }
                }
            }
        }
        for worker in &to_hire_lst{
            let test = self.attribute_worker_to_office(worker.clone());
            match test {
                Ok(_) => {
                    if Job::TeamManager == worker.read().unwrap().job {
                        if let Err(err) = self.attribute_manager_to_service_director(worker.clone()) {
                            println!("{}", err);
                        }
                    }
                    else if (Job::TeamManager != worker.read().unwrap().job) && (Job::ServiceDirector != worker.read().unwrap().job){
                        if let Err(err) = self.attribute_worker_to_manager(worker.clone()) {
                            println!("{}", err);
                        }
                    }
                    *self.monthly_costs.write().unwrap() += worker.read().unwrap().salary;
                    // removing that profile from Company list
                    let mut indexx = 0;
                    for (index, profile) in self.profiles.read().unwrap().iter().enumerate(){
                        if profile.read().unwrap().potential_job == worker.read().unwrap().job && *profile.read().unwrap().hired_in_progress.read().unwrap() {
                            indexx = index+1;
                            break;
                        }
                    }
                    if indexx != 0{
                        self.profiles.write().unwrap().remove(indexx-1);
                    }
                }
                Err(err) => {
                    println!("{}", err);
                    log::warn!("{}", &format!("User tried to HireProfile {} but no adequate Office is available", worker.read().unwrap().job));
                }
            }
        }
        self.workers.write().unwrap().extend(to_hire_lst);
        self.update_customers();
        self.restock_supplier();
        self.update_profiles();
        if components_used != 0 {
            green_message_log(&format!("{} components has been used", components_used));
        }
        if money_spent != 0 {
            green_message(&format!("You spent {} euros", money_spent));
            log::info!("{}", &format!("User spent {} euros this month", money_spent));
        }
        println!("next_month() done");
    }

    pub fn update_profiles(&mut self){
        for profile in &mut self.profiles.write().unwrap().iter() {
            if profile.read().unwrap().not_hired_since_months != 6 && !*profile.read().unwrap().hired_in_progress.read().unwrap() {
                profile.write().unwrap().not_hired_since_months +=1;
            }       
        }
        // now removing profiles that are not hired since 6 months
        self.profiles.write().unwrap().retain(|profile| {
            if profile.read().unwrap().not_hired_since_months >= 6 && !*profile.read().unwrap().hired_in_progress.read().unwrap() {
                red_error(&format!("A {} profile was not hired since 6 months; therefore it has been lost", profile.read().unwrap().potential_job));
                false
            } else {
                true
            }
        });
    }

    pub fn update_customers(&mut self){
        let mut index_to_remove = 0;
        let mut do_remove = false;
        for (index, customer) in self.customers.read().unwrap().iter().enumerate() {
            let mut customer_rwl_write = customer.write().unwrap();
            let order_rwl_write = customer_rwl_write.order.write().unwrap().clone();
            match order_rwl_write {
                Some(order) => {
                    // *customer.deadline_exceeded_counter is incremented (if needed) in deliver() called by a Commercial in next_month()
                    if *self.months_passed.read().unwrap() >= order.start_time + 24 {
                        println!("The deadline for Customer n°{} has been exceeded by 2 years. Therefore this Customer has been lost.", customer_rwl_write.id);
                        log::warn!("{}", &format!("The deadline for Customer n°{} has been exceeded by 2 years. Therefore this Customer has been lost.", customer_rwl_write.id));
                        customer_rwl_write.deadline_exceeded_counter += 1;
                        index_to_remove = index;
                        do_remove = true;
                    }
                }
                None => {
                    if customer_rwl_write.no_order_since == 24{
                        println!("You did not signed an Order with Customer n°{} since 2 years. Therefore this Customer has been lost.", customer_rwl_write.id);
                        log::warn!("{}", &format!("User did not sign an Order with Customer n°{} since 2 years. Therefore this Customer has been lost", customer_rwl_write.id));
                        index_to_remove = index;
                        do_remove = true;
                    }
                    else {
                        customer_rwl_write.no_order_since +=1;
                    }
                }
            }
            if customer_rwl_write.deadline_exceeded_counter >= 2{
                println!("You exceeded the deadline {} times for the Customer n°{}. Therefore this Customer has been lost.", customer_rwl_write.deadline_exceeded_counter, customer_rwl_write.id);
                index_to_remove = index;
                do_remove = true;
            }
        }
        if do_remove {
            self.customers.write().unwrap().remove(index_to_remove);
        }
    }
    /// restock all suppliers after 2 months
    pub fn restock_supplier(&self) {
        for supplier in self.suppliers.read().unwrap().iter() {
            let mut supplier = supplier.write().unwrap();
            if let SupplierStatus::OutOfStock(ref mut months) = supplier.status{
                if *months == 0 {
                    supplier.status = SupplierStatus::Free;
                    supplier.quantity_available = SUPPLIER_MAX_COMPONENT;
                } else {
                    *months -= 1;
                }
            }
        }
    }
}