use std::{fmt::{self}, mem::discriminant, sync::RwLock};
use crate::structs_enums_api::{
    building::*, commercial::*, customer::*, human_resources::*, logistics_agent::*, marketing_manager::*, office_manager::*, production_agent::*, purchasing_manager::*, quality_manager::*, service_director::*, supplier::*, team_manager::*, worker::*
};
use std::sync::Arc;



//#[derive(Clone)]
pub struct Company {
    pub money: Arc<RwLock<isize>>,
    pub monthly_costs: Arc<RwLock<usize>>,
    pub buildings: Arc<RwLock<Vec<Arc<RwLock<Building>>>>>,
    pub storages: Arc<RwLock<Vec<Arc<RwLock<Storage>>>>>,
    pub profiles: Arc<RwLock<Vec<Arc<RwLock<Profile>>>>>,
    pub workers: Arc<RwLock<Vec<Arc<RwLock<Worker>>>>>,
    pub customers: Arc<RwLock<Vec<Arc<RwLock<Customer>>>>>,
    pub suppliers: RwLock<Vec<Arc<RwLock<Supplier>>>>,
    pub months_passed: usize,
    pub last_sold_quantities: Arc<RwLock<usize>>,
}



// Company CONSTS ------------------------------------------------------
// INITIAL GAME START
pub const MANUAL_GAMEMODE_INITIAL_MONEY: usize = 20000;
pub const AUTOMATIC_GAMEMODE_INITIAL_MONEY: usize = 50000;



// API ------------------------------------------------------
// Catch Worker's API from a WorkerEnum from Company 
impl Company {
    pub fn _search_worker(&self, job: WorkerEnum) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            // cf Jean (thanks)
            if std::mem::discriminant(&job) == std::mem::discriminant(&worker.read().unwrap().job) {
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn buy(&mut self, money: isize) {
        *self.money.write().unwrap() -= money;
    }
    // pub fn pub fn next_month(&mut self)
    // pub fn update_profiles(&mut self) 
    // pub fn update_customers(&mut self)
    // pub fn restock_supplier(&self) 
    pub fn _get_service_director(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::ServiceDirector(sd) = &worker.read().unwrap().job {
                if std::mem::discriminant(&sd.status) != std::mem::discriminant(&ServiceDirectorStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_service_director_by_service(&self, service: JobService) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::ServiceDirector(sd) = &worker.read().unwrap().job {
                if std::mem::discriminant(&sd.service) == std::mem::discriminant(&service) {
                    return Some(worker.clone()); 
                }
            }
        }
        None
    }
    pub fn get_team_manager_by_job(&self, job: Job) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::TeamManager(tm) = &worker.read().unwrap().job {
                if std::mem::discriminant(&tm.job_managed) == std::mem::discriminant(&job) {
                    return Some(worker.clone());
                }
            }
        }
        None
    }
    pub fn _get_team_manager(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::TeamManager(tm) = &worker.read().unwrap().job {
                if std::mem::discriminant(&tm.status) != std::mem::discriminant(&TeamManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_purchasing_manager(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::PurchasingManager(pm) = &worker.read().unwrap().job {
                if std::mem::discriminant(&pm.status) != std::mem::discriminant(&PurchasingManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_logistics_agent(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::LogisticsAgent(la) = &worker.read().unwrap().job {
                if std::mem::discriminant(&la.status) != std::mem::discriminant(&LogisticsAgentStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_production_agent(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::ProductionAgent(pa) = &worker.read().unwrap().job {
                if std::mem::discriminant(&pa.status) != std::mem::discriminant(&ProductionAgentStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn _get_quality_manager(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::QualityManager(qm) = &worker.read().unwrap().job {
                if std::mem::discriminant(&qm.status) != std::mem::discriminant(&QualityManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_office_manager(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::OfficeManager(om) = &worker.read().unwrap().job {
                if std::mem::discriminant(&om.status) != std::mem::discriminant(&OfficeManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_commercial(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::Commercial(c) = &worker.read().unwrap().job {
                if std::mem::discriminant(&c.status) != std::mem::discriminant(&CommercialStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn _get_marketing_manager(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::MarketingManager(mm) = &worker.read().unwrap().job {
                if std::mem::discriminant(&mm.status) != std::mem::discriminant(&MarketingManagerStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_human_resources(&self) -> Option<Arc<RwLock<Worker>>> {
        for worker in self.workers.read().unwrap().iter() {
            if let WorkerEnum::HumanResources(hr) = &worker.read().unwrap().job {
                if std::mem::discriminant(&hr.status) != std::mem::discriminant(&HumanResourcesStatus::Free) {
                    continue;
                }
                return Some(worker.clone());
            }
        }
        None
    }
    pub fn get_unaffected_customer_no_order(&self) -> Result<Arc<RwLock<Customer>>, String> {
        // get a customer with order, 
        for customer in self.customers.write().unwrap().iter() {
            if let None = customer.read().unwrap().get_order_copy() && !customer.read().unwrap().affected {
                return Ok(customer.clone());
            }
        }
        Err("No client found".to_string()) // todo: precise
    }
    pub fn get_unaffected_customer_with_order(&self) -> Result<Arc<RwLock<Customer>>, String> {
        // get a customer with order, 
        for customer in self.customers.write().unwrap().iter() {
            if let Some(_) = customer.read().unwrap().get_order_copy() && !customer.read().unwrap().affected {
                return Ok(customer.clone());
            }
        }
        Err("No client found".to_string()) // todo: precise
    }
    pub fn get_unaffected_customer_no_order_by_id(&self, id: usize) -> Result<Arc<RwLock<Customer>>, String> {
        // get a customer without order, 
        for customer in self.customers.read().unwrap().iter() {
            if let None = customer.read().unwrap().get_order_copy() && customer.read().unwrap().id == id && !customer.read().unwrap().affected {
                return Ok(customer.clone());
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn get_affected_customer_no_order_by_id(&self, id: usize) -> Result<Arc<RwLock<Customer>>, String> {
        // get a customer without order, 
        for customer in self.customers.read().unwrap().iter() {
            if let None = customer.read().unwrap().get_order_copy() && customer.read().unwrap().id == id && customer.read().unwrap().affected {
                return Ok(customer.clone());
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn get_unaffected_customer_with_order_by_id(&self, id: usize) -> Result<Arc<RwLock<Customer>>, String> {
        // get a customer with an awaiting order, 
        for customer in self.customers.read().unwrap().iter() {
            if let Some(_) = customer.read().unwrap().get_order_copy() && customer.read().unwrap().id == id && !customer.read().unwrap().affected {
                return Ok(customer.clone());
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn get_affected_customer_with_order_by_id(&self, id: usize) -> Result<Arc<RwLock<Customer>>, String> {
        // get a customer with an awaiting order, 
        for customer in self.customers.read().unwrap().iter() {
            if let Some(_) = customer.read().unwrap().get_order_copy() && customer.read().unwrap().id == id && customer.read().unwrap().affected {
                return Ok(customer.clone());
            }
        }
        Err("Client ID not found".to_string())
    }
    pub fn _get_free_storage(&self) -> Option<Arc<RwLock<Storage>>> {
        for storage in self.storages.read().unwrap().iter() {
            if storage.read().unwrap().storage_left == 0 {
                continue;
            }
            return Some(storage.clone());
        }
        None
    }
    pub fn get_components(&self, quantity: usize) -> Result<usize, String> {
        for storage in self.storages.read().unwrap().iter() {
            let mut borrow = storage.write().unwrap();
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
        for storage in self.storages.read().unwrap().iter() {
            let mut borrow = storage.write().unwrap();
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
        for storage in self.storages.read().unwrap().iter(){
            let borrow = storage.read().unwrap();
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
        for storage in self.storages.read().unwrap().iter(){
            let borrow = storage.read().unwrap();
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
        for storage in self.storages.read().unwrap().iter() {
            if storage.read().unwrap().components*COMPONENT_SIZE + storage.read().unwrap().products*PRODUCT_SIZE + quantity*COMPONENT_SIZE > STORAGE_MAXIMUM_SPACE {
                continue;
            }
            storage.write().unwrap().components += quantity;
            //storage.borrow_mut().storage_left -= quantity; // obselete because we reserve storage slots when buying Components (ie that operation was already done)
            return Ok(());
        }
        Err("Not enough space in all storages".to_string())
    }
    pub fn store_products(&self, quantity: usize) -> Result<(), String> {
        for storage in self.storages.read().unwrap().iter() {
            if storage.read().unwrap().components*COMPONENT_SIZE + storage.read().unwrap().products*PRODUCT_SIZE + quantity*PRODUCT_SIZE > STORAGE_MAXIMUM_SPACE{
                continue;
            }
            storage.write().unwrap().products += quantity;
            //storage.borrow_mut().storage_left -= quantity; // obselete because we reserve storage slots when buying Products (ie that operation was already done)
            return Ok(());
        }
        Err("Not enough space in all storages".to_string())
    }
    pub fn can_store_components(&self, quantity: usize) -> bool {
        for storage in self.storages.read().unwrap().iter() {
            let st = storage.read().unwrap();
            // if st.storage_left >= COMPONENT_SIZE*quantity && st.storage_left.checked_sub(quantity*COMPONENT_SIZE).is_some() {
            if st.components*COMPONENT_SIZE + st.products*PRODUCT_SIZE + quantity*COMPONENT_SIZE <= STORAGE_MAXIMUM_SPACE {
                return true;
            }
        }
        false
    }
    pub fn can_store_products(&self, quantity: usize) -> bool {
        for storage in self.storages.read().unwrap().iter() {
            let st = storage.read().unwrap();
            // if st.storage_left >= PRODUCT_SIZE*quantity && st.storage_left.checked_sub(quantity*PRODUCT_SIZE).is_some() {
            if st.components*COMPONENT_SIZE + st.products*PRODUCT_SIZE + quantity*PRODUCT_SIZE <= STORAGE_MAXIMUM_SPACE {
                return true;
            }
        }
        false
    }
    pub fn reserve_storage_slots(&self, quantity: usize) -> Result<(), String>{
        if self.can_store_components(quantity){
            for storage in self.storages.read().unwrap().iter(){
                if storage.read().unwrap().storage_left.checked_sub(quantity).is_some() {
                    storage.write().unwrap().storage_left -= quantity;
                    // println!("reserve_storage_slots {}", storage.read().unwrap().storage_left);
                    return Ok(());
                }
            }
        }
        Err("Can't reserve the storage slots needed to store those Components".to_string())
    }
    /// this function is for debug only and forces the storage of Components/Products for debug purposes
    pub fn _debug_store(&self, components: usize, products: usize){
        if let Some(storage) = self.storages.write().unwrap().iter().next() {
            let mut rwl = storage.write().unwrap();
            rwl.components += components;
            rwl.products += products;
            rwl.storage_left -= components + PRODUCT_SIZE*products;
            log::debug!("DEBUG: debug_store({}, {}) used", components, products);
        }
    }
    pub fn get_unaffected_supplier(&self, quantity_wanted: usize) -> Option<Arc<RwLock<Supplier>>> {
        for supplier in &*self.suppliers.read().unwrap() {
            if supplier.read().unwrap().quantity_available >= quantity_wanted && discriminant(&supplier.read().unwrap().status) != discriminant(&SupplierStatus::OutOfStock(0)) && !*supplier.read().unwrap().affected.read().unwrap() {
                return Some(supplier.clone());
            }
        }
        None
    }
    pub fn get_affected_supplier(&self) -> Option<Arc<RwLock<Supplier>>> {
        for supplier in &*self.suppliers.read().unwrap() {
            if discriminant(&supplier.read().unwrap().status) != discriminant(&SupplierStatus::OutOfStock(0)) && *supplier.read().unwrap().affected.read().unwrap() {
                return Some(supplier.clone());
            }
        }
        None
    }
    pub fn get_profile(&self, job: &Job) -> Option<(Arc<RwLock<Profile>>, usize)>{
        for (index, profile) in self.profiles.read().unwrap().iter().enumerate(){
            if std::mem::discriminant(&profile.read().unwrap().potential_job) == std::mem::discriminant(job) && !*profile.read().unwrap().hired_in_progress.read().unwrap() {
                return Some((profile.clone(), index));
            }
        }
        None
    }
    pub fn attribute_worker_to_manager(&self, new_worker: Arc<RwLock<Worker>>) -> Result<(), String> {
        for worker in self.workers.read().unwrap().iter() {
            let mut worker_ref = worker.write().unwrap();
            if let WorkerEnum::TeamManager(tm) = &mut worker_ref.job {
                if tm.job_managed == new_worker.read().unwrap().job && tm.subteam.len() < 4 {
                    tm.add_in_subteam(new_worker);
                    return Ok(());
                }
            }
        }
        Err("All managers subteams are full for this worker, or there is no manager of this Job".to_string())
    }
    pub fn can_attribute_profile_to_manager(&self, job: &Job) -> bool {
        for worker in self.workers.read().unwrap().iter() {
            let mut worker_ref = worker.write().unwrap();
            if let WorkerEnum::TeamManager(tm) = &mut worker_ref.job {
                if tm.job_managed == *job && tm.subteam.len() < 4 {
                    return true;
                }
            }
        }
        false
    }
    pub fn attribute_manager_to_service_director(&self, new_worker: Arc<RwLock<Worker>>) -> Result<(), String> {
        for worker in self.workers.read().unwrap().iter() {
            let mut worker_ref = worker.write().unwrap();
            if let WorkerEnum::ServiceDirector(sd) = &mut worker_ref.job {
                if new_worker.read().unwrap().service == sd.service && sd.managers.len() <= 5 {
                    sd.add_in_subteam(new_worker);
                    return Ok(());
                }
            }
        }
        Err("All ServiceDirectors subteams are full for this manager, or there is no ServiceDirector of this JobService".to_string())
    }
    pub fn can_attribute_manager_to_service_director(&self, service: &JobService) -> bool {
        for worker in self.workers.read().unwrap().iter() {
            let mut worker_ref = worker.write().unwrap();
            if let WorkerEnum::ServiceDirector(sd) = &mut worker_ref.job {
                if sd.service == *service && sd.managers.len() <= 5 {
                    return true;
                }
            }
        }
        false
    }
    pub fn attribute_worker_to_office(&mut self, worker: Arc<RwLock<Worker>>) -> Result<(), String>{
        for building in self.buildings.write().unwrap().iter() {
            let mut building_rwl = building.write().unwrap();
            let worker_rwl = &worker.read().unwrap();
            match worker_rwl.job {
                WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_)
                | WorkerEnum::QualityManager(_) | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) 
                | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => {
                    // Directors and Executives
                    match building_rwl.category {
                        BuildingCategory::Office => {
                            // Ok
                            if !building_rwl.is_furnished {
                                continue;
                            }
                            let mut total_directors_space = 0;
                            let mut total_executive_space = 0;
                            for worker in &building_rwl.workers{
                                let wkr = worker.read().unwrap(); 
                                match wkr.category{
                                    JobCategory::Director => total_directors_space += OFFICE_SPACE_PER_WORKER,
                                    JobCategory::Executive => total_executive_space +=OPENSPACE_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            match worker_rwl.job{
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
                            building_rwl.workers.push(worker.clone());
                            return Ok(());
                        }
                        _ => {
                            // not ok (no adequate office available)
                            continue;
                        }
                    }
                }
                WorkerEnum::ProductionAgent(_) => {
                    match &building_rwl.category {
                        BuildingCategory::Workshop => {
                            // Ok for ProductionAgent
                            if !building_rwl.is_furnished {
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building_rwl.workers {
                                if let JobCategory::Technician = worker.read().unwrap().category {
                                    total += WORKSHOP_SPACE_PER_WORKER;
                                }
                            }
                            if total + WORKSHOP_SPACE_PER_WORKER > 200 {
                                // no space
                                continue;
                            }
                            building_rwl.workers.push(worker.clone());
                            return Ok(());
                        }
                        _ => {
                            // not ok (no adequate workshop available)
                            continue;
                        }
                    }
                }
                WorkerEnum::LogisticsAgent(_) => {
                    match &building_rwl.category {
                        BuildingCategory::Storage(st) => {
                            if !building_rwl.is_furnished {
                                // err
                                continue;
                            }
                            if !building_rwl.workers.is_empty() {
                                // 1 LogisticsAgent per Storage
                                continue;
                            }
                            st.clone().unwrap().write().unwrap().is_assigned = true;
                            building_rwl.workers.push(worker.clone());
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
    pub fn can_attribute_profile_to_office(&self, profile: &Job) -> bool{
        for building in self.buildings.read().unwrap().iter() {
            let building_rwl = building.read().unwrap();
            match &profile {
                Job::ServiceDirector | Job::TeamManager | Job::PurchasingManager
                | Job::QualityManager | Job::HumanResources | Job::OfficeManager 
                | Job::Commercial | Job::MarketingManager => {
                    // directeurs et cadres
                    match building_rwl.category {
                        BuildingCategory::Office => {
                            // Ok
                            if !building_rwl.is_furnished {
                                continue;
                            }
                            let mut total_directors_space = 0;
                            let mut total_executive_space = 0;
                            for worker in &building_rwl.workers{
                                match worker.read().unwrap().category{
                                    JobCategory::Director => total_directors_space += OFFICE_SPACE_PER_WORKER,
                                    JobCategory::Executive => total_executive_space += OPENSPACE_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            match profile{
                                Job::ServiceDirector => {
                                    if total_directors_space+OFFICE_SPACE_PER_WORKER <= 120{
                                        return true;
                                    }
                                }
                                _ => {
                                    if total_executive_space + OPENSPACE_SPACE_PER_WORKER <= 200 {
                                        return true;
                                    }
                                }
                            }
                            continue;
                        }
                        _ => {
                            // not ok (no adequate office available for this loop iteration)
                            continue;
                        }
                    }
                }
                Job::ProductionAgent => {
                    match &building_rwl.category {
                        BuildingCategory::Workshop => {
                            // Ok for ProductionAgent
                            if !building_rwl.is_furnished {
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building_rwl.workers {
                                if let WorkerEnum::ProductionAgent(_) = worker.read().unwrap().job {
                                    total += WORKSHOP_SPACE_PER_WORKER
                                }
                            }
                            if total + WORKSHOP_SPACE_PER_WORKER <= 200 {
                                return true;
                            }
                            continue;
                        }
                        _ => {
                            // not ok (no adequate Workshop available for this loop iteration)
                            continue;
                        }
                    }
                }
                Job::LogisticsAgent => {
                    match &building_rwl.category {
                        BuildingCategory::Storage(_) => {
                            if !building_rwl.is_furnished {
                                // err
                                continue;
                            }
                            if building_rwl.workers.is_empty() {
                                // 1 LogisticsAgent per Storage
                                return true;
                            }
                            continue;
                        }
                        _ => {
                            // not ok (no adequate Storage available)
                            continue;
                        }
                    }
                }
            }
        }
        // at this point, we iterated over all the buildings, but found no one that can host the Profile
        false
    }
    pub fn check_if_office_unfurnished(&self, building: &BuildingCategory) -> Result<Arc<RwLock<Building>>, String>{
        for company_building in self.buildings.read().unwrap().iter() {
            let company_building_rwl = company_building.read().unwrap();
            if std::mem::discriminant(&company_building_rwl.category) == std::mem::discriminant(building) && !company_building_rwl.is_furnished && !*company_building_rwl.affected.read().unwrap(){
                return Ok(company_building.clone());
            }
        }
        Err("All buildings of the type you specified are already furnished".to_string())
    }
    pub fn is_there_an_unfurnished_storage(&self) -> Result<Arc<RwLock<Building>>, String> {
        for building in self.buildings.read().unwrap().iter() {
            if let BuildingCategory::Storage(_) = &building.read().unwrap().category {
                if !building.read().unwrap().is_furnished && !*building.read().unwrap().affected.read().unwrap() {
                    return Ok(building.clone());
                }
            }
        }
        Err("No unfurnished storage".to_string())
    }
    pub fn is_there_an_unfurnished_workshop(&self) -> Result<Arc<RwLock<Building>>, String> {
        for building in self.buildings.read().unwrap().iter() {
            if let BuildingCategory::Workshop = &building.read().unwrap().category {
                if !building.read().unwrap().is_furnished && !*building.read().unwrap().affected.read().unwrap() {
                    return Ok(building.clone());
                }
            }
        }
        Err("No unfurnished workshop".to_string())
    }
}



// Display ------------------------------------------------------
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
        println!("{}", format!("MONEY = {}", self.money.read().unwrap()).green());
        println!("{}", format!("MONTHLY COSTS = {}", self.monthly_costs.read().unwrap()).green());

        let mut total_office = 0;
        let mut total_furnished_office = 0;
        let mut total_workshop = 0;
        let mut total_furnished_workshop = 0;
        let mut total_storage = 0;
        let mut total_furnished_storage = 0;
        let mut total_assigned_storages = 0;
        for building in self.buildings.read().unwrap().iter() {
            let building_rwl = building.read().unwrap();
            match &building_rwl.category {
                BuildingCategory::Office => {
                    total_office+=1;
                    if building_rwl.is_furnished{
                        total_furnished_office += 1;
                    }
                },
                BuildingCategory::Workshop => {
                    total_workshop += 1;
                    if building_rwl.is_furnished{
                        total_furnished_workshop += 1;
                    }
                },
                BuildingCategory::Storage(st) => {
                    total_storage += 1;
                    if building_rwl.is_furnished{
                        total_furnished_storage += 1;
                        if let Some(st) = st && st.read().unwrap().is_assigned{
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
        for storage in self.storages.read().unwrap().iter() {
            if storage.read().unwrap().is_assigned{
                total_components += storage.read().unwrap().components;
                total_products += storage.read().unwrap().products;
                total_storage_left += storage.read().unwrap().storage_left;
            }
        }
        println!("{}", format!("{} storage left :", total_storage_left).cyan());
        println!("{}", format!("    {} components", total_components).cyan());
        println!("{}", format!("    {} products", total_products).cyan());

        let mut sd_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut tm_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut pm_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut la_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut pa_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut qm_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut hr_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut om_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut c_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        let mut mm_workers_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
        for worker in self.workers.read().unwrap().iter(){
            match &worker.read().unwrap().job{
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
        let mut all_workers_ordered_lst: Vec<Arc<RwLock<Worker>>> = Vec::new();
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
            println!("{}", format!("{}", worker.read().unwrap()).magenta());
        }        
        
        let mut total_suppliers_free = 0;
        let mut total_components_available = 0;
        for supplier in &*self.suppliers.read().unwrap() {
            if supplier.read().unwrap().quantity_available != 0{
                total_suppliers_free += 1;
                total_components_available += supplier.write().unwrap().quantity_available;
            }
        }
        println!("{}", format!("{} suppliers, {} with components, {} components available to buy", self.suppliers.read().unwrap().len(), total_suppliers_free, total_components_available).b_blue());
        
        println!("{}", format!("{} customers :", self.customers.read().unwrap().len()).black());
        for customer in self.customers.read().unwrap().iter(){
            if let Some(order) = &*customer.read().unwrap().order.read().unwrap() {
                println!("{}", format!("    ID : {} / Products wanted : {} / Date of Order : {} / To deliver within {} months / Price : {} / Deadline exceeded {} times", customer.read().unwrap().id, order.quantity, order.start_time, order.deadline, order.price, customer.read().unwrap().deadline_exceeded_counter).black());
            }
            else if customer.read().unwrap().order.read().unwrap().is_none(){
                let text = if customer.read().unwrap().is_first_order {
                    "First order / "
                } else {
                    ""
                };

                println!("{}", format!("    ID : {} / Customer without Order / {}No order since {} months / Deadline exceeded {} times", customer.read().unwrap().id, text, customer.read().unwrap().no_order_since, customer.read().unwrap().deadline_exceeded_counter).black());
            }
        }

        println!("{}", format!("{} profiles : ", self.profiles.read().unwrap().len()).yellow());
        for profile in self.profiles.read().unwrap().iter() {
            let prf = profile.read().unwrap();
            if !*prf.hired_in_progress.read().unwrap() {
                println!("    {}", format!("{} (not hired since {} months)", prf.potential_job, prf.not_hired_since_months).yellow());
            }
        }
        


        println!();
        write!(f, "")
    }
}