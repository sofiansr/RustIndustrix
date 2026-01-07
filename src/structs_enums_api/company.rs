use std::{cell::RefCell, fmt::{self}, mem::{Discriminant, discriminant}, rc::Rc};
use crate::{red_error, structs_enums_api::{
    building::*, commercial::*, customer::*, human_resources::*, logistics_agent::*, marketing_manager::*, office_manager::*, production_agent::*, purchasing_manager::*, quality_manager::*, service_director::*, supplier::*, team_manager::*, worker::*
}};
use std::fmt::Display;

use std::ops::Add;


/// Ressources
/////////////
/// Components (storage)
/// Products (storage)
/// Supplier (global)
/// Customer (global)
/// Profile (global)
/// Money (global)

#[derive(Debug, Clone)]
pub struct AffectableResource<T> {
    pub available: T,
    pub affected: T,
    pub debt: T,
}

impl AffectableResource<usize> {
    pub fn new(initial_value: usize) -> AffectableResource<usize> {
        AffectableResource {
            available: initial_value,
            affected: 0,
            debt: 0
        }
    }

    pub fn current(&self) -> isize {
        (self.available + self.affected - self.debt).try_into().unwrap()
    }

    pub fn available(&self) -> usize {
        self.available
    }

    pub fn affected(&self) -> usize {
        self.affected
    }

    pub fn debt(&self) -> usize {
        self.debt
    }

    pub fn positive(&self) -> usize {
        self.available + self.affected
    }

    pub fn affect(&mut self, amount: usize) -> bool {
        if self.available >= amount {
            self.affected += amount;
            self.available -= amount;
            true
        } else {
            false
        }
    }

    pub fn consume(&mut self, amount: usize) {
        if self.affected >= amount {
            self.affected -= amount;
        } else {
            unreachable!("AffectableResource::consume() should not fail")
        }
    }

    pub fn gain(&mut self, mut amount: usize) {
        if self.debt >= amount {
            self.debt -= amount;
        } else if self.debt > 0 {
            amount -= self.debt;
            self.debt = 0;
            self.available += amount;
        } else {
            self.available += amount;
        }
    }

    pub fn lose(&mut self, amount: usize) {
        if self.available >= amount {
            self.available -= amount;
        } else {
            self.debt += amount - self.available;
            self.available = 0;
        }
    }
}

impl<T> AffectableResource<Vec<T>> {
    pub fn new() -> AffectableResource<Vec<T>> {
        AffectableResource {
            available: Vec::new(),
            affected: Vec::new(),
            debt: Vec::new()
        }
    }
    pub fn to_affected(&mut self) -> bool {
        if let Some(building) = self.available.pop() {
            self.affected.push(building);
            true
        } else {
            false
        }
    }
    pub fn to_available(&mut self) -> bool {
        if let Some(building) = self.available.pop() {
            self.available.push(building);
            true
        } else {
            false
        }
    }
}

impl AffectableResource<Vec<Customer>> {
    pub fn current(&self) -> Vec<Customer>{
        let mut lst = self.available.clone();
        lst.extend(self.affected.clone());
        lst
    }
}

impl AffectableResource<Vec<Profile>> {
    pub fn current(&self) -> Vec<Profile>{
        let mut lst = self.available.clone();
        lst.extend(self.affected.clone());
        lst
    }
}

impl AffectableResource<Vec<Building>> {
    pub fn current(&self) -> Vec<Building>{
        let mut lst = self.available.clone();
        lst.extend(self.affected.clone());
        lst
    }
    /*
    pub fn building_to_affected(&mut self) -> bool {
        if let Some(building) = self.available.pop() {
            self.affected.push(building);
            true
        } else {
            false
        }
    }
    pub fn building_to_available(&mut self) -> bool {
        if let Some(building) = self.available.pop() {
            self.available.push(building);
            true
        } else {
            false
        }
    }
    */
}

impl Display for AffectableResource<usize> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.current())
    }
}

#[derive(Clone)]
pub struct Company {
    pub money: AffectableResource<usize>,
    pub monthly_costs: usize,
    pub buildings: Vec<Building>,
    pub storages: Vec<Rc<RefCell<Storage>>>,
    pub profiles: Vec<Profile>,     // for HR
    pub workers: Vec<Rc<RefCell<Worker>>>,
    pub customers: Vec<Customer>,
    pub suppliers: RefCell<Vec<Rc<RefCell<Supplier>>>>,
    pub months_passed: usize,
}

/// Ressources
/////////////
/// Components (storage)
/// Products (storage)
/// Supplier (global)
/// Customer (global)
/// Profile (global)
/// Money (global)



// Company CONSTS ------------------------------------------------------
// INITIAL GAME START
pub const INITIAL_MONEY: usize = 20000;



// API ------------------------------------------------------
// Catch Worker's API from a WorkerEnum from Company
impl Company {
    pub fn _search_worker(&self, job: WorkerEnum) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            // cf Jean (thanks)
            if std::mem::discriminant(&job) == std::mem::discriminant(&worker.borrow().job) {
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn buy(&mut self, money: isize) {
        self.money.lose(money.try_into().unwrap()); // change to affect / consume pattern?!
    }
    pub fn next_month(&mut self) {
        self.months_passed += 1;
        // self.money -= self.monthly_costs as isize;
        self.money.lose(self.monthly_costs);
        let mut components_used = 0;
        let mut money_spent = 0;
        let mut to_hire_lst: Vec<Rc<RefCell<Worker>>> = Vec::new(); // Rc::new(RefCell::new(worker))
        for worker in &self.workers{
            {
                let mut w = worker.borrow_mut();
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
                                        self.suppliers.borrow_mut().push(Rc::new(RefCell::new(supplier)));
                                        green_message("A Purchasing Manager just finished prospecting a Supplier and is now free");
                                    }
                                    PurchasingManagerStatus::BuyComponents(quantity_wanted) => {
                                        // same issue than ProductionAgent
                                        // removing Components from Supplier from here avoids having mutliple PM buy the same components
                                        /*
                                        if let Err(err) = self.store_components(quantity_wanted){
                                            println!("{}", err);
                                        }
                                        else{
                                            green_message(&format!("A Purchasing Manager just finished buying {} Components and is now free", quantity_wanted));
                                            money_spent += quantity_wanted*COMPONENT_PRICE as usize;
                                        }
                                        */
                                        let eligible_supplier = self.get_affected_supplier(quantity_wanted);
                                        let check_storage = self.can_store_components(quantity_wanted);
                                        if check_storage{
                                            match eligible_supplier{
                                                Some(supplier) => {
                                                    let result = pm.buy(quantity_wanted, &mut supplier.borrow_mut()); // -10 components
                                                    match result{
                                                        Ok(components) =>{
                                                            let storage_try = self.store_components(components);
                                                            match storage_try{
                                                                Ok(_) => {
                                                                    // buy and store opperation sucess
                                                                    // money already debited from main.rs
                                                                    *supplier.borrow_mut().affected.borrow_mut() = false;
                                                                    green_message(&format!("A Purchasing Manager just finished buying {} Components and is now free", components));
                                                                    money_spent += components*COMPONENT_PRICE as usize;
                                                                }
                                                                Err(err) => println!("{}", err),
                                                            }
                                                        }
                                                        Err(err) => println!("{}", err)
                                                    }
                                                }
                                                None =>{
                                                    println!("No suppliers available");
                                                }
                                            }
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
                                                    green_message("A Production Agent just finished producing a Product and is now free");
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
                                                self.profiles.extend(profiles);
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
                                    HumanResourcesStatus::HireProfile(profile) =>{
                                        let worker = hr.hire_new(profile);
                                        match worker{
                                            Ok(worker) =>{
                                                green_message(&format!("A Human Resources just finished hiring a {} Profile and is now free", profile));
                                                hr.status = HumanResourcesStatus::Free;
                                                to_hire_lst.push(Rc::new(RefCell::new(worker)))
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
                                        let office = om.rent(office_wanted.clone(), &mut self.money);
                                        match office{
                                            Ok(building) =>{
                                                self.monthly_costs+=building.mensual_cost;
                                                if let BuildingCategory::Storage(ref storage) = building.category{
                                                    self.storages.push(storage.clone().unwrap());
                                                    // note that this storage can't store things because it's not furnished (logical)
                                                }
                                                green_message(&format!("A Office Manager just finished renting a {} and is now free", building.category));
                                                self.buildings.push(building);
                                                om.status = OfficeManagerStatus::Free;
                                            }
                                            Err(err) =>{
                                                println!("{}", err)
                                            }
                                        }
                                    }
                                    OfficeManagerStatus::FurnishOffice(building_category_wanted) =>{
                                        let mut found = false;
                                        for building in &mut self.buildings{
                                            if std::mem::discriminant(&building.category) == std::mem::discriminant(building_category_wanted) && !building.is_furnished && *building.affected.borrow(){
                                                let result = om.furnish(building, &mut self.money);
                                                match result{
                                                    Ok(_) => {
                                                        found = true;
                                                        om.status = OfficeManagerStatus::Free;
                                                        green_message(&format!("A Office Manager just finished furnishing a {} and is now free", building.category));
                                                        money_spent += building.one_shot_cost;
                                                        *building.affected.borrow_mut() = false;
                                                        break
                                                    },
                                                    Err(err) => {
                                                        println!("{}", err);
                                                        break
                                                    }
                                                }
                                            }
                                        }
                                        if !found{
                                            println!("No unfurnished Building for your input");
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
                                        // faire une fonction qui renvoie affected+available done
                                        for customer in &self.customers{
                                            if customer.id == id{
                                                id+=1;
                                            }
                                        }
                                        self.customers.push(c.prospect(id));
                                        green_message("A Commercial just finished prospecting a Customer and is now free");
                                    }
                                    CommercialStatus::SellToCustomer(customer_id) =>{
                                        let customer = self.get_affected_customer_no_order_by_id(customer_id);
                                        match customer {
                                            Ok(customer) => {
                                                c.sell(customer, self.months_passed);
                                                *customer.is_first_order.borrow_mut() = false;
                                                *customer.affected.borrow_mut() = false;
                                                green_message("A Commercial just finished selling an Order to a Customer and is now free");
                                            }
                                            Err(err) => {
                                                println!("No customer without order");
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
                                                        if let WorkerEnum::LogisticsAgent(la) = &worker.borrow().job{
                                                            let products = la.get_products(customer.order.borrow().clone().unwrap().quantity);
                                                            // safe unwrap because get_customer checked if there is an order in customer
                                                            match products{
                                                                Ok(products) =>{
                                                                    let delivery = c.deliver(customer, products, self.months_passed);
                                                                    match delivery {
                                                                        Ok(money) => {
                                                                            *customer.affected.borrow_mut() = false;
                                                                            self.money.gain(money as usize);
                                                                            green_message(&format!("A Commercial just finished delivering {} products to Customer n°{} and is now free", products, customer_id))
                                                                        },
                                                                        Err(err) => println!("{}", err),
                                                                    }
                                                                }
                                                                Err(err) => println!("{}", err)
                                                            }
                                                        }
                                                    }
                                                    None =>{
                                                        println!("Can't deliver because no LogisticsAgent available")
                                                    }
                                                }
                                            }
                                            Err(err) => {
                                                println!("{}", err)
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
            match test{
                Ok(_) => {
                    self.monthly_costs += worker.borrow().salary;
                    // removing that profile from Company list
                    let mut indexx = 0;
                    for (index, profile) in self.profiles.iter().enumerate(){
                        if profile.potential_job == worker.borrow().job && *profile.hired_in_progress.borrow(){
                            indexx = index+1;
                            break;
                        }
                    }
                    if indexx != 0{
                        self.profiles.remove(indexx-1);
                    }                    
                }
                Err(err) => println!("{}", err)
            }
        }
        self.workers.extend(to_hire_lst);
        self.update_customers();
        self.restock_supplier();
        self.update_profiles();
        if components_used != 0 {
            green_message(&format!("{} components has been used", components_used));
        }
        if money_spent != 0 {
            green_message(&format!("You spent {} euros", money_spent));
        }
    }

    pub fn update_profiles(&mut self){
        for profile in &mut self.profiles{
            if profile.not_hired_since_months != 6 && *profile.hired_in_progress.borrow() != true{
                profile.not_hired_since_months +=1;
            }       
        }
        // now removing profiles that are not hired since 6 months
        self.profiles.retain(|profile| {
            if profile.not_hired_since_months >= 6 && *profile.hired_in_progress.borrow() != true{
                red_error(&format!("A {} profile was not hired since 6 months; therefore it has been lost", profile.potential_job));
                false
            } else {
                true
            }
        });
    }

    pub fn update_customers(&mut self){
        let mut index_to_remove = 0;
        let mut do_remove = false;
        // faire une fonction qui renvoie affected+available (pas choquant)
        for (index, customer) in self.customers.iter().enumerate(){
            match customer.order.borrow().clone(){
                Some(order) => {
                    // *customer.deadline_exceeded_counter is incremented (if needed) in deliver() called by a Commercial in next_month()
                    if self.months_passed >= order.start_time + 24 {
                        println!("The deadline for Customer n°{} has been exceeded by 2 years. Therefore this Customer has been lost.", customer.id);
                        *customer.deadline_exceeded_counter.borrow_mut() += 1;
                        index_to_remove = index;
                        do_remove = true;
                    }
                }
                None => {
                    if *customer.no_order_since.borrow() == 24{
                        println!("You did not signed an Order with Customer n°{} since 2 years. Therefore this Customer has been lost.", customer.id);
                        index_to_remove = index;
                        do_remove = true;
                    }
                    else {
                        *customer.no_order_since.borrow_mut() +=1;
                    }
                }
            }
            if *customer.deadline_exceeded_counter.borrow() >= 2{
                println!("You exceeded the deadline {} times for the Customer n°{}. Therefore this Customer has been lost.", *customer.deadline_exceeded_counter.borrow(), customer.id);
                index_to_remove = index;
                do_remove = true;
            }
        }
        if do_remove {
            // faire une fonction qui renvoie affected+available ? (pas choquant)
            self.customers.remove(index_to_remove);
        }
    }

    pub fn _get_service_director(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::ServiceDirector(sd) = &worker.borrow().job {
                if std::mem::discriminant(&sd.status) != std::mem::discriminant(&ServiceDirectorStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn _get_team_manager(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::TeamManager(tm) = &worker.borrow().job {
                if std::mem::discriminant(&tm.status) != std::mem::discriminant(&TeamManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_purchasing_manager(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::PurchasingManager(pm) = &worker.borrow().job {
                if std::mem::discriminant(&pm.status) != std::mem::discriminant(&PurchasingManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_logistics_agent(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::LogisticsAgent(la) = &worker.borrow().job {
                if std::mem::discriminant(&la.status) != std::mem::discriminant(&LogisticsAgentStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_production_agent(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::ProductionAgent(pa) = &worker.borrow().job {
                if std::mem::discriminant(&pa.status) != std::mem::discriminant(&ProductionAgentStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn _get_quality_manager(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::QualityManager(qm) = &worker.borrow().job {
                if std::mem::discriminant(&qm.status) != std::mem::discriminant(&QualityManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_office_manager(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::OfficeManager(om) = &worker.borrow().job {
                if std::mem::discriminant(&om.status) != std::mem::discriminant(&OfficeManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_commercial(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::Commercial(c) = &worker.borrow().job {
                if std::mem::discriminant(&c.status) != std::mem::discriminant(&CommercialStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn _get_marketing_manager(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::MarketingManager(mm) = &worker.borrow().job {
                if std::mem::discriminant(&mm.status) != std::mem::discriminant(&MarketingManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_human_resources(&self) -> Option<Rc<RefCell<Worker>>> {
        for worker in &self.workers {
            if let WorkerEnum::HumanResources(hr) = &worker.borrow().job {
                if std::mem::discriminant(&hr.status) != std::mem::discriminant(&HumanResourcesStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }

    pub fn _get_free_customer(&self) -> Option<&Customer> {
        for customer in &self.customers {
            if customer.get_order_copy().is_none() {
                return Some(customer);
            }
        }
        None
    }

    pub fn _get_customer(&self) -> Option<&Customer> {
        // get a customer with an awaiting order
        for customer in &self.customers {
            if customer.get_order_copy().is_some() {
                return Some(customer);
            }
        }
        None
    }
    pub fn get_unaffected_customer_no_order_by_id(&self, id: usize) -> Result<&Customer, String> {
        // get a customer without order, 
        for customer in &self.customers {
            if let None = customer.get_order_copy() && customer.id == id && !*customer.affected.borrow_mut(){
                return Ok(customer);
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn get_affected_customer_no_order_by_id(&self, id: usize) -> Result<&Customer, String> {
        // get a customer without order, 
        for customer in &self.customers {
            if let None = customer.get_order_copy() && customer.id == id && *customer.affected.borrow_mut(){
                return Ok(customer);
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn get_unaffected_customer_with_order_by_id(&self, id: usize) -> Result<&Customer, String> {
        // get a customer with an awaiting order, 
        for customer in &self.customers {
            if let Some(_) = customer.get_order_copy() && customer.id == id && !*customer.affected.borrow_mut(){
                return Ok(customer);
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn get_affected_customer_with_order_by_id(&self, id: usize) -> Result<&Customer, String> {
        // get a customer with an awaiting order, 
        for customer in &self.customers {
            if let Some(_) = customer.get_order_copy() && customer.id == id && *customer.affected.borrow_mut(){
                return Ok(customer);
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn _get_free_storage(&self) -> Option<Rc<RefCell<Storage>>> {
        for storage in &self.storages {
            if storage.borrow().storage_left == 0 {
                continue;
            }
            return Some(storage.clone());
        }
        None
    }
    pub fn get_components(&self, quantity: usize) -> Result<usize, String> {
        for storage in &self.storages {
            let mut borrow = storage.borrow_mut();
            if quantity > borrow.components {
                continue;
            }
            else{
                borrow.components -= quantity;
                borrow.storage_left += COMPONENT_SIZE*quantity;
                return Ok(quantity);
            }
        }
        Err("No components in any storage".to_string())
    }
    pub fn _get_products(&self, quantity: usize) -> Result<usize, String> {
        for storage in &self.storages {
            let mut borrow = storage.borrow_mut();
            if quantity > borrow.products {
                continue;
            }
            else{
                borrow.products -= quantity;
                borrow.storage_left += PRODUCT_SIZE * quantity;
                return Ok(quantity);
            }
        }
        Err("No products in any storage".to_string())
    }
    pub fn can_get_products(&self, quantity: usize) -> bool {
        for storage in &self.storages{
            let borrow = storage.borrow_mut();
            if quantity > borrow.products {
                continue;
            }
            else{
                return true;
            }
        }
        false
    }
    pub fn _can_get_components(&self, quantity: usize) -> bool {
        for storage in &self.storages{
            let borrow = storage.borrow_mut();
            if quantity > borrow.components {
                continue;
            }
            else{
                return true;
            }
        }
        false
    }
    pub fn store_components(&self, quantity: usize) -> Result<(), String> {
        for storage in &self.storages {
            if storage.borrow().storage_left<quantity 
                || storage.borrow().components + quantity > STORAGE_MAXIMUM_SPACE
                || storage.borrow().products + quantity > STORAGE_MAXIMUM_SPACE{
                    continue;
                }
                storage.borrow_mut().components += quantity;
                storage.borrow_mut().storage_left -= quantity;
                return Ok(());
        }
        Err("Not enough space in all storages".to_string())
    }
    pub fn store_products(&self, quantity: usize) -> Result<(), String> {
        for worker in &self.workers {
            let worker_borrow = worker.borrow_mut();
            match &worker_borrow.job{
                WorkerEnum::LogisticsAgent(la) =>{
                    match la.store(0, quantity){
                    Ok(_) => return Ok(()),
                    Err(err) => return Err(err),
                    }
                }
                _ => continue
            }
        }
        Err("Not enough space in storages".to_string())
    }
    pub fn can_store_components(&self, quantity: usize) -> bool {
        for storage in &self.storages {
            let st = storage.borrow();
            if st.storage_left >= COMPONENT_SIZE*quantity && st.components + COMPONENT_SIZE*quantity <= STORAGE_MAXIMUM_SPACE {
                return true;
            }
        }
        false
    }
    pub fn can_store_products(&self, quantity: usize) -> bool {
        for storage in &self.storages {
            let st = storage.borrow();
            if st.storage_left >= PRODUCT_SIZE*quantity && st.products + PRODUCT_SIZE*quantity <= STORAGE_MAXIMUM_SPACE {
                return true;
            }
        }
        false
    }
    pub fn get_unaffected_supplier(&self, quantity_wanted: usize) -> Option<Rc<RefCell<Supplier>>> {
        for supplier in &*self.suppliers.borrow() {
            if supplier.borrow().quantity_available >= quantity_wanted && discriminant(&supplier.borrow().status) != discriminant(&SupplierStatus::OutOfStock(0)) && !*supplier.borrow().affected.borrow() {
                return Some(supplier.clone());
            }
        }
        None
    }
    pub fn get_affected_supplier(&self, quantity_wanted: usize) -> Option<Rc<RefCell<Supplier>>> {
        for supplier in &*self.suppliers.borrow() {
            if discriminant(&supplier.borrow().status) != discriminant(&SupplierStatus::OutOfStock(0)) && *supplier.borrow().affected.borrow() {
                return Some(supplier.clone());
            }
        }
        None
    }
    /// restock all suppliers after 2 months
    pub fn restock_supplier(&self) {
        for supplier in self.suppliers.borrow().iter() {
            let mut supplier = supplier.borrow_mut();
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
    pub fn get_profile(&self, job: &Job) -> Option<(&Profile, usize)>{
        for (index, profile) in self.profiles.iter().enumerate(){
            if std::mem::discriminant(&profile.potential_job) == std::mem::discriminant(&job) && !*profile.hired_in_progress.borrow() {
                return Some((profile, index));
            }
        }
        None
    }
    pub fn attribute_worker_to_office(&mut self, worker: Rc<RefCell<Worker>>) -> Result<(), String>{
        for building in &mut self.buildings {
            match &worker.borrow().job {
                WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_)
                | WorkerEnum::QualityManager(_) | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) 
                | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => {
                    // Directors and Executives
                    match building.category {
                        BuildingCategory::Office => {
                            // Ok
                            if !building.is_furnished {
                                continue;
                            }
                            let mut total_directors_space = 0;
                            let mut total_executive_space = 0;
                            for worker in &building.workers{
                                match worker.borrow().category{
                                    JobCategory::Director => total_directors_space += OFFICE_SPACE_PER_WORKER,
                                    JobCategory::Executive => total_executive_space +=OPENSPACE_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            match worker.borrow().job{
                                WorkerEnum::ServiceDirector(_) => {
                                    if total_directors_space+OFFICE_SPACE_PER_WORKER > 120{
                                        continue;
                                    }
                                }
                                _ => {
                                    if total_executive_space + OPENSPACE_SPACE_PER_WORKER > 200 {
                                        continue;
                                    }
                                }
                            }
                            // if still no errors once arrived here, it's a adeaquate office
                            building.workers.push(worker.clone());
                            return Ok(());
                        }
                        _ => {
                            // not ok (no adequate office available)
                            continue;
                        }
                    }
                }
                WorkerEnum::ProductionAgent(_) => {
                    match &building.category {
                        BuildingCategory::Workshop => {
                            // Ok for ProductionAgent
                            if !building.is_furnished {
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building.workers {
                                if let JobCategory::Technician = worker.borrow().category {
                                    total += WORKSHOP_SPACE_PER_WORKER;
                                }
                            }
                            if total + WORKSHOP_SPACE_PER_WORKER > 200 {
                                // no space
                                continue;
                            }
                            building.workers.push(worker.clone());
                            return Ok(());
                        }
                        _ => {
                            // not ok (no adequate workshop available)
                            continue;
                        }
                    }
                }
                WorkerEnum::LogisticsAgent(_) => {
                    match &building.category {
                        BuildingCategory::Storage(st) => {
                            if !building.is_furnished {
                                // err
                                continue;
                            }
                            if !building.workers.is_empty() {
                                // 1 LogisticsAgent per Storage
                                continue;
                            }
                            st.clone().unwrap().borrow_mut().is_assigned = true;
                            building.workers.push(worker.clone());
                            return Ok(());
                        }
                        _ => {
                            // not ok (no adequate Storage available)
                            continue;
                        }
                    }
                }
            }
        }
        Err("No suitable building available".to_string())
    }
    pub fn can_attribute_profile_to_office(&self, profile: Job) -> bool{
        for building in &self.buildings {
            match &profile {
                Job::ServiceDirector | Job::TeamManager | Job::PurchasingManager
                | Job::QualityManager | Job::HumanResources | Job::OfficeManager 
                | Job::Commercial | Job::MarketingManager => {
                    // directeurs et cadres
                    match building.category {
                        BuildingCategory::Office => {
                            // Ok
                            if !building.is_furnished {
                                continue;
                            }
                            let mut total_directors_space = 0;
                            let mut total_executive_space = 0;
                            for worker in &building.workers{
                                match worker.borrow().category{
                                    JobCategory::Director => total_directors_space += OFFICE_SPACE_PER_WORKER,
                                    JobCategory::Executive => total_executive_space += OPENSPACE_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            match profile{
                                Job::ServiceDirector => {
                                    if total_directors_space+OFFICE_SPACE_PER_WORKER > 120{
                                        continue;
                                    }
                                }
                                _ => {
                                    if total_executive_space + OPENSPACE_SPACE_PER_WORKER > 200 {
                                        continue;
                                    }
                                }
                            }
                            // if still no errors once arrived here, it's a adeaquate office
                            return true;
                        }
                        _ => {
                            // not ok (no adequate office available)
                            continue;
                        }
                    }
                }
                Job::ProductionAgent => {
                    match &building.category {
                        BuildingCategory::Workshop => {
                            // Ok for ProductionAgent
                            if !building.is_furnished {
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building.workers {
                                if let WorkerEnum::ProductionAgent(_) = worker.borrow().job {
                                    total += WORKSHOP_SPACE_PER_WORKER
                                }
                            }
                            if total + WORKSHOP_SPACE_PER_WORKER > 200 {
                                // no space
                                continue;
                            }
                            return true;
                        }
                        _ => {
                            // not ok (no adequate workshop available)
                            continue;
                        }
                    }
                }
                Job::LogisticsAgent => {
                    match &building.category {
                        BuildingCategory::Storage(_) => {
                            if !building.is_furnished {
                                // err
                                continue;
                            }
                            if !building.workers.is_empty() {
                                // 1 LogisticsAgent per Storage
                                continue;
                            }
                            return true;
                        }
                        _ => {
                            // not ok (no adequate Storage available)
                            continue;
                        }
                    }
                }
            }
        }
        false
    }
    pub fn check_if_office_unfurnished(&self, building: &BuildingCategory) -> Result<&Building, String>{
        for company_building in &self.buildings{
            if std::mem::discriminant(&company_building.category) == std::mem::discriminant(building) && !company_building.is_furnished && !*company_building.affected.borrow(){
                return Ok(company_building);
            }
        }
        Err("All buildings of the type you specified are already furnished".to_string())
    }
}



// Display ------------------------------------------------------
fn green_message(message: &str){
    println!("{}", message.to_string().green());
}

use colorize::AnsiColor;

#[allow(clippy::print_in_format_impl)]
impl fmt::Display for Company {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        println!();
        println!();
        println!("========================= RustIndustrix =========================");
        println!("                         © Sofiane NISAR                      ");
        println!();
        println!("{}", format!("TIME = {}", self.months_passed).blue());
        println!("{}", format!("MONEY = {}", self.money).green());
        println!("{}", format!("MONTHLY COSTS = {}", self.monthly_costs).green());

        let mut total_office = 0;
        let mut total_furnished_office = 0;
        let mut total_workshop = 0;
        let mut total_furnished_workshop = 0;
        let mut total_storage = 0;
        let mut total_furnished_storage = 0;
        let mut total_assigned_storages = 0;
        // faire une fonction qui renvoie affected+available done
        for building in &self.buildings {
            match &building.category {
                BuildingCategory::Office => {
                    total_office+=1;
                    if building.is_furnished{
                        total_furnished_office += 1;
                    }
                },
                BuildingCategory::Workshop => {
                    total_workshop += 1;
                    if building.is_furnished{
                        total_furnished_workshop += 1;
                    }
                },
                BuildingCategory::Storage(st) => {
                    total_storage += 1;
                    if building.is_furnished{
                        total_furnished_storage += 1;
                        if let Some(st) = st && st.borrow().is_assigned{
                            total_assigned_storages += 1;
                        }
                    }
                },
            };
        }
        println!("{}", format!("{} OFFICES               {} furnished", total_office, total_furnished_office).red());
        println!("{}", format!("{} WORKSHOPS             {} furnished", total_workshop, total_furnished_workshop).red());
        println!("{}", format!("{} STORAGES              {} furnished, {} assigned", total_storage, total_furnished_storage, total_assigned_storages).red());

        // components & products
        let mut total_components = 0;
        let mut total_products = 0;
        let mut total_storage_left = 0;
        for storage in &self.storages {
            if storage.borrow().is_assigned{
                total_components += storage.borrow().components;
                total_products += storage.borrow().products;
                total_storage_left += storage.borrow().storage_left;
            }
        }
        println!("{}", format!("{} storage left :", total_storage_left).cyan());
        println!("{}", format!("    {} components", total_components).cyan());
        println!("{}", format!("    {} products", total_products).cyan());

        let mut sd_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut tm_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut pm_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut la_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut pa_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut qm_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut hr_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut om_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut c_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut mm_workers_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        for worker in &self.workers{
            match &worker.borrow().job{
                WorkerEnum::ServiceDirector(_) => {
                    sd_workers_lst.push(worker.clone());
                },
                WorkerEnum::TeamManager(_) => {
                    tm_workers_lst.push(worker.clone());
                },
                WorkerEnum::PurchasingManager(_) => {
                    pm_workers_lst.push(worker.clone());
                },
                WorkerEnum::LogisticsAgent(_) => {
                    la_workers_lst.push(worker.clone());
                },
                WorkerEnum::ProductionAgent(_) => {
                    pa_workers_lst.push(worker.clone());
                },
                WorkerEnum::QualityManager(_) => {
                    qm_workers_lst.push(worker.clone());
                },
                WorkerEnum::HumanResources(_) => {
                    hr_workers_lst.push(worker.clone());
                },
                WorkerEnum::OfficeManager(_) => {
                    om_workers_lst.push(worker.clone());
                },
                WorkerEnum::Commercial(_) => {
                    c_workers_lst.push(worker.clone());
                },
                WorkerEnum::MarketingManager(_) => {
                    mm_workers_lst.push(worker.clone());
                }
            }
        }
        let mut all_workers_ordered_lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        all_workers_ordered_lst.extend(sd_workers_lst);
        all_workers_ordered_lst.extend(tm_workers_lst);
        all_workers_ordered_lst.extend(pm_workers_lst);
        all_workers_ordered_lst.extend(la_workers_lst);
        all_workers_ordered_lst.extend(pa_workers_lst);
        all_workers_ordered_lst.extend(qm_workers_lst);
        all_workers_ordered_lst.extend(hr_workers_lst);
        all_workers_ordered_lst.extend(om_workers_lst);
        all_workers_ordered_lst.extend(c_workers_lst);
        all_workers_ordered_lst.extend(mm_workers_lst);
        for worker in all_workers_ordered_lst{
            println!("{}", format!("{}", worker.borrow()).magenta());
        }        
        /*
        let mut total_service_directors = 0;
        let mut total_free_service_directors = 0;
        let mut total_team_managers = 0;
        let mut total_free_team_managers = 0;
        let mut total_purchasing_managers = 0;
        let mut total_free_purchasing_managers = 0;
        let mut total_logistics_agents = 0;
        let mut total_free_logistics_agents = 0;
        let mut total_production_agents = 0;
        let mut total_free_production_agents = 0;
        let mut total_quality_managers = 0;
        let mut total_free_quality_managers = 0;
        let mut total_human_resources = 0;
        let mut total_free_human_resources = 0;
        let mut total_office_managers = 0;
        let mut total_free_office_managers = 0;
        let mut total_commercials = 0;
        let mut total_free_commercials = 0;
        let mut total_marketing_managers = 0;
        let mut total_free_marketing_managers = 0;
        for worker in &self.workers {
            match &worker.borrow().job {
                WorkerEnum::ServiceDirector(sd) => {
                    total_service_directors += 1;
                    if std::mem::discriminant(&sd.status) == std::mem::discriminant(&ServiceDirectorStatus::Free) {
                        total_free_service_directors += 1;
                    }
                }
                WorkerEnum::TeamManager(tm) => {
                    total_team_managers += 1;
                    if std::mem::discriminant(&tm.status) == std::mem::discriminant(&TeamManagerStatus::Free) {
                        total_free_team_managers += 1;
                    }
                }
                WorkerEnum::PurchasingManager(pm) => {
                    total_purchasing_managers += 1;
                    if std::mem::discriminant(&pm.status) == std::mem::discriminant(&PurchasingManagerStatus::Free) {
                        total_free_purchasing_managers += 1;
                    }
                }
                WorkerEnum::LogisticsAgent(la) => {
                    total_logistics_agents += 1;
                    if std::mem::discriminant(&la.status) == std::mem::discriminant(&LogisticsAgentStatus::Free) {
                        total_free_logistics_agents += 1;
                    }
                }
                WorkerEnum::ProductionAgent(pa) => {
                    total_production_agents += 1;
                    if std::mem::discriminant(&pa.status) == std::mem::discriminant(&ProductionAgentStatus::Free) {
                        total_free_production_agents += 1;
                    }
                }
                WorkerEnum::QualityManager(qm) => {
                    total_quality_managers += 1;
                    if std::mem::discriminant(&qm.status) == std::mem::discriminant(&QualityManagerStatus::Free) {
                        total_free_quality_managers += 1;
                    }
                }
                WorkerEnum::HumanResources(hr) => {
                    total_human_resources += 1;
                    if std::mem::discriminant(&hr.status) == std::mem::discriminant(&HumanResourcesStatus::Free) {
                        total_free_human_resources += 1;
                    }
                }
                WorkerEnum::OfficeManager(om) => {
                    total_office_managers += 1;
                    if std::mem::discriminant(&om.status) == std::mem::discriminant(&OfficeManagerStatus::Free) {
                        total_free_office_managers += 1;
                    }
                }
                WorkerEnum::Commercial(c) => {
                    total_commercials += 1;
                    if std::mem::discriminant(&c.status) == std::mem::discriminant(&CommercialStatus::Free) {
                        total_free_commercials += 1;
                    }
                }
                WorkerEnum::MarketingManager(mm) => {
                    total_marketing_managers += 1;
                    if std::mem::discriminant(&mm.status) == std::mem::discriminant(&MarketingManagerStatus::Free) {
                        total_free_marketing_managers += 1;
                    }
                }
            };
        }
        println!("{}", format!("{} * ServiceDirector     {} free", total_service_directors, total_free_service_directors).magenta());
        println!("{}", format!("{} * TeamManager         {} free", total_team_managers, total_free_team_managers).magenta());
        println!("{}", format!("{} * PurchasingManager   {} free", total_purchasing_managers, total_free_purchasing_managers).magenta());
        println!("{}", format!("{} * LogisticsAgent      {} free", total_logistics_agents, total_free_logistics_agents).magenta());
        println!("{}", format!("{} * ProductionAgent     {} free", total_production_agents, total_free_production_agents).magenta());
        println!("{}", format!("{} * QualityManager      {} free", total_quality_managers, total_free_quality_managers).magenta());
        println!("{}", format!("{} * HumanResources      {} free", total_human_resources, total_free_human_resources).magenta());
        println!("{}", format!("{} * OfficeManager       {} free", total_office_managers, total_free_office_managers).magenta());
        println!("{}", format!("{} * Commercial          {} free", total_commercials, total_free_commercials).magenta());
        println!("{}", format!("{} * MarketingManager    {} free", total_marketing_managers, total_free_marketing_managers).magenta());
        */

        let mut total_suppliers_free = 0;
        let mut total_components_available = 0;
        for supplier in &*self.suppliers.borrow(){
            if supplier.borrow().quantity_available != 0{
                total_suppliers_free += 1;
                total_components_available += supplier.borrow().quantity_available;
            }
        }
        println!("{}", format!("{} suppliers, {} with components, {} components available to buy", self.suppliers.borrow().len(), total_suppliers_free, total_components_available).b_blue());
        
        // faire une fonction qui renvoie affected+available done
        println!("{}", format!("{} customers :", self.customers.len()).black());
        // faire une fonction qui renvoie affected+available done
        for customer in &self.customers{
            if let Some(order) = customer.order.borrow().clone(){
                println!("{}", format!("    ID : {} / Products wanted : {} / Date of Order : {} / To deliver within {} months / Price : {} / Deadline exceeded {} times", customer.id, order.quantity, order.start_time, order.deadline, order.price, customer.deadline_exceeded_counter.borrow()).black());
            }
            else if customer.order.borrow().clone().is_none(){
                let text = if *customer.is_first_order.borrow() {
                    "First order / "
                } else {
                    ""
                };

                println!("{}", format!("    ID : {} / Customer without Order / {}No order since {} months / Deadline exceeded {} times", customer.id, text, customer.no_order_since.borrow(), customer.deadline_exceeded_counter.borrow()).black());
            }
        }

        println!("{}", format!("{} profiles : ", self.profiles.len()).yellow());
        for profile in &self.profiles{
            if !*profile.hired_in_progress.borrow(){
                println!("    {}", format!("{} (not hired since {} months)", profile.potential_job, profile.not_hired_since_months).yellow());
            }
        }
        


        println!();
        write!(f, "")
    }
}