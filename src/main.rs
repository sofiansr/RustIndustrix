use std::{fmt, rc::Rc, cell::RefCell, mem}; // display, smartPointers, (deprecated)
use rand::Rng; // random number 
mod consts; // game constants
use crate::consts::*; 
mod displays; // impl fmt::Display for Struct

#[derive(Debug, Clone)]
pub struct ServiceDirector{
    is_busy: bool,
    busy_for: usize,
    services: Vec<JobService>,
}

#[derive(Debug, Clone)]
pub struct TeamManager{
    is_busy: bool,
    busy_for: usize,
    services: Vec<JobService>,
    under_team: Vec<WorkerEnum>
}

#[derive(Debug, Clone)]
pub struct PurchasingManager{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct LogisticsAgent{
    is_busy: bool,
    busy_for: usize,
    storage: Option<Rc<RefCell<Storage>>>,
}

#[derive(Debug, Clone)]
pub struct ProductionAgent{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct QualityManager{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct HumanResources{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct OfficeManager{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct Commercial{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct MarketingManager{
    is_busy: bool,
    busy_for: usize,
}

#[derive(Debug, Clone)]
pub struct Worker{
    job: WorkerEnum,
    category: JobCategory,
    id: usize,
    salary: f32,
}

#[derive(Debug, Clone)]
pub enum WorkerEnum{
    ServiceDirector(ServiceDirector),
    TeamManager(TeamManager),
    PurchasingManager(PurchasingManager),
    LogisticsAgent(LogisticsAgent),
    ProductionAgent(ProductionAgent),
    QualityManager(QualityManager),
    HumanResources(HumanResources),
    OfficeManager(OfficeManager),
    Commercial(Commercial),
    MarketingManager(MarketingManager),
}

#[derive(Debug, Clone)]
pub enum JobService{
    Versatile,
    Operations,
    General,
    Commercial,
}

#[derive(Debug, Clone)]
pub enum JobCategory{
    Director,
    Executive,
    Technician,
}

#[derive(Debug, Clone)]
pub struct Profile{
    potential_job: WorkerEnum,
}

#[derive(Debug, Clone)]
pub struct Building{
    category: BuildingCategory,
    //storage: Option<Storage>, // 
    is_furnished: bool,
    workers: Vec<Rc<RefCell<Worker>>>, // smart pointers
    space_per_worker: usize,
    material_per_worker: usize,
    mensual_space_cost: usize, // ?
    mensual_cost: usize,
    one_shot_cost: usize,
}

#[derive(Debug, Clone)]
pub enum BuildingCategory{
    // OpenSpace, an open space is included in a office
    Office,
    Workshop,
    //Storage,
    Storage(Option<Rc<RefCell<Storage>>>),
}

// composants vs produit par rapport à la place
#[derive(Debug, Clone)]
pub struct Storage{
    storage_left: usize,
    // agent: LogisticsAgent,
    products: usize,
    components: usize,
    // total storage = 1*nb_composant+2*nb_products <=100
    is_assigned: bool,
}

#[derive(Debug, Clone)]
pub struct Customer{
    id: usize,
    // orders: Vec<Order>,
    order: Option<Order>,   // a client can have either no order or one order
}

//1 seul type de compo
#[derive(Debug, Clone)]
pub struct Order{
    quantity: usize,
    // components: MaterialType, // components needed for the product XX
    // suppliers: Supplier, // which we buy to the suppliers XX
    start_time: usize,
    deadline: usize,
    price: usize,
    // ref vers client ? et supprimer orders de customer ?
}

// implementation
// macro "!" "todo!()"=pass

#[derive(Debug, Clone)]
pub struct Supplier{
    quantity_available: usize,
    // is_busy: bool
    // or state: state
    // busy_months_left: u32,
    // ça mais pour tous les métiers en fait
    // peut etre mettre aussi l'action en cours en attribut de chaque structure
    // donc bientot plus de structure unitaire
}

/*
enum state{
idle,
working,
..
} */

// API ------------------------------------------------------
impl Worker{
    fn new(id:usize, metier: WorkerEnum) -> Worker{
        /*
        Worker{
            id,
            salary,
            job: metier,
        }*/
        let salalary = match metier{
            WorkerEnum::ServiceDirector(_) => SERVICE_DIRECTOR_SALARY,
            WorkerEnum::TeamManager(_) => TEAM_MANAGER_SALARY,
            WorkerEnum::PurchasingManager(_) => PURCHASING_MANAGER_SALARY,
            WorkerEnum::LogisticsAgent(_) => LOGISTICS_AGENT_SALARY,
            WorkerEnum::ProductionAgent(_) => PRODUCTION_AGENT_SALARY,
            WorkerEnum::QualityManager(_) => QUALITY_MANAGER_SALARY,
            WorkerEnum::HumanResources(_) => HUMAN_RESOURCES_SALARY,
            WorkerEnum::OfficeManager(_) => OFFICE_MANAGER_SALARY,
            WorkerEnum::Commercial(_) => COMMERCIAL_SALARY,
            WorkerEnum::MarketingManager(_) => MARKETING_MANAGER_SALARY,
        };
        let categorry = match metier{
            WorkerEnum::ServiceDirector(_) => JobCategory::Director,
            WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_) | WorkerEnum::QualityManager(_)
            | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => JobCategory::Executive,
            WorkerEnum::LogisticsAgent(_) | WorkerEnum::ProductionAgent(_) => JobCategory::Technician,
        };
        Worker{
            job: metier,
            category: categorry,
            id,
            salary: salalary,         
        }
    }
    fn new_director(id:usize, services:Vec<JobService>) -> Worker{
        let tmp = ServiceDirector{services, is_busy: false, busy_for: 0};
        let tmp2 = WorkerEnum::ServiceDirector(tmp);
        Worker{
            job: tmp2,            
            category: JobCategory::Director,
            id,
            salary: SERVICE_DIRECTOR_SALARY,            
        }
    }
    fn new_manager(id:usize, services:Vec<JobService>, under_team:Vec<WorkerEnum>) -> Worker{
        let tmp = TeamManager{services, under_team, is_busy: false, busy_for: 0};
        let tmp2 = WorkerEnum::TeamManager(tmp);
        Worker{
            job: tmp2,            
            category: JobCategory::Executive,
            id,
            salary: TEAM_MANAGER_SALARY,            
        }
    }
    fn show(self){
        println!("{}", self);
    }
    fn prospecter(&self) -> Customer{ 
        //1
        self.job.prospecter().unwrap()
    }
}

impl WorkerEnum{
    fn prospecter(&self) -> Result<Customer,()>{
        // 2
        match self{
            WorkerEnum::Commercial(c) => Ok(c.prospecter()),
            _ => Err(())
        }
    }
}

/*
impl WorkerEnum{
    fn new(metier: WorkerEnum, id:u32, salary:f32) -> WorkerEnum{

    }
}*/

impl ServiceDirector{
    fn add_service(&mut self, service: JobService){
        self.services.push(service);
    }
    fn show_services(&self){
        for element in &self.services{
            println!("{}", element);
        }
    }
}

impl TeamManager{
    fn add_service(&mut self, service: JobService){
        self.services.push(service);
    }
    fn add_subteam(&mut self, under_team: WorkerEnum){
        self.under_team.push(under_team);
    }
    fn show_services(&self){
        for element in &self.services{
            println!("{}", element);
        }
    }
    fn show_subteam(&self){
        for element in &self.under_team{
            println!("{}", element);
        }
    }
    fn show(&self){
        self.show_services();
        self.show_subteam();
    }
}

impl Order{
    fn new(quantity: usize, start_time: usize, deadline: usize, price: usize) -> Order{
        Order{
            quantity,
            start_time,
            deadline,
            price,
        }
    }
    fn show(&self){
        println!("{}", &self)
    }
}

impl Customer{
    fn new(id:usize) -> Customer{
        Customer{
            id,
            order: None, // could be empty
        }
    }
    fn new_order(&mut self, quantity: usize, start_time: usize, deadline: usize, price: usize){
        self.order = Some(Order{
            quantity,
            start_time,
            deadline,
            price,
        });
    }
    fn show(&self){
        println!("{}", &self);
    }
}


impl Building{
    fn new(category: BuildingCategory, is_furnished: bool, workers : Vec<Rc<RefCell<Worker>>>, space_per_worker: usize, material_per_worker: usize, mensual_space_cost: usize, mensual_cost: usize, one_shot_cost: usize) -> Building{
        match category{
            // if user wants a new storage building
            BuildingCategory::Storage(storage) => {
                Building{
                    /*
                    office: OfficeType::Storage(Some(Storage{
                        storage_left:100,
                        agent: LogisticsAgent,
                        products:Vec::new(),
                        components:Vec::new(),
                    })),
                   */
                    // if an existing storage is provided, use it, otherwise create it
                    category: match storage {
                        Some(storage) => {
                            BuildingCategory::Storage(Some(storage))
                        },
                        None => {
                            BuildingCategory::Storage(Some(Rc::new(RefCell::new(Storage{
                                storage_left:STORAGE_MAXIMUM_SPACE,
                                // agent: LogisticsAgent,
                                products:0,
                                components:0,
                                is_assigned: false,
                            }))))
                        }
                    },
                    is_furnished,
                    workers,
                    space_per_worker,
                    material_per_worker,
                    mensual_space_cost,
                    mensual_cost,
                    one_shot_cost,
                }
            }
            // if he wants a office, etc... :
            _ =>{
                Building{
                    category,
                    //storage: None, //
                    is_furnished,
                    workers,
                    space_per_worker,
                    material_per_worker,
                    mensual_space_cost,
                    mensual_cost,
                    one_shot_cost,
                }
            }
        }        
    }
    fn show(&self){
        println!("{}", &self);
    }
}

impl Supplier{
    fn new(quantity_available: usize) -> Supplier{
        Supplier{
            quantity_available
        }
    }
    fn update_quantity(&mut self, quantity: usize){
        self.quantity_available += quantity;
    }
    fn show(&self){
        println!("{}", &self);
    }
}

impl Commercial{
    fn prospecter(&self)->Customer{
        Customer::new(1)
    }
    fn vendre(&self, customer: &mut Customer, start_time: usize){
        let quantity= rand::thread_rng().gen_range(1..11);
        let deadline = rand::thread_rng().gen_range(6..25);
        let commande = Order{
            quantity: quantity,
            start_time: start_time,
            deadline: deadline,
            price: PRODUCT_PRICE as usize*quantity,
        };
        customer.order = Some(commande);
    }
    fn livrer(&self, customer: &mut Customer, products: usize, time:usize) -> Result<isize,String>{
        // todo!()
        /*
        let order = customer.order;
        let money = order.price // already calculated
        */
        // mem::drop(customer.order)
        // ou mem::drop(customer)
        if let Some(order) = &customer.order{
            if time>time+order.deadline{
                return Err("Deadline exceeded".to_string());
            }
            if products < order.quantity{
                return Err("Not enough products".to_string());
            }
            let money = order.price;
            customer.order = None;  // fix the line under
            //mem::drop(customer);    // useless : "calls to `std::mem::drop` with a reference instead of an owned value does nothing"
            Ok(money as isize)
        }
        else{
            return Err("No order".to_string());
        }
        /*
        if time> time+customer.order.deadline{
            return Err("Deadline exceeded".to_string());
        }
        let money = customer.order.price;
        mem::drop(customer);
        Ok(money)
        */
    }
}

impl LogisticsAgent{
    fn stocker(&self, components: usize, products: usize) -> Result<(), String> {
        let total = components + 2*products;
        println!("total={}", total);
        match &self.storage{
            Some(storage) =>{
                println!("storage_left={}", storage.borrow_mut().storage_left);
                if storage.borrow().storage_left-total == 0 
                 || storage.borrow().components + components > STORAGE_MAXIMUM_SPACE
                 || storage.borrow().products + products > STORAGE_MAXIMUM_SPACE{
                    return Err("Not enough space".to_string());
                }
                storage.borrow_mut().components += components;
                storage.borrow_mut().products += products;
                storage.borrow_mut().storage_left -= total;
                return Ok(());
            }
            None =>{
                return Err("No storage".to_string());
            }
        } 
    }
    fn get_components(&self, quantity:usize) -> Result<usize, String>{
        match &self.storage{
            Some(storage) =>{
                let mut st_borrow = storage.borrow_mut();
                if quantity > st_borrow.components{
                    Err("Not enough components in storage".to_string())
                }
                else{
                    st_borrow.components -= quantity;
                    Ok(quantity)
                }
            }
            None => {
                Err("No storage".to_string())
            }
        }
    }
    fn get_products(&self, quantity:usize) -> Result<usize, String>{
        match &self.storage{
            Some(storage) =>{
                let mut st_borrow = storage.borrow_mut();
                if quantity > st_borrow.products{
                    Err("Not enough products in storage".to_string())
                }
                else{
                    st_borrow.products -= quantity;
                    Ok(quantity)
                }
            }
            None => {
                Err("No storage".to_string())
            }
        }
    }
}

impl ProductionAgent{
    fn produce(components: usize) -> Result<usize, String>{
        //crate anyhow
        // formalise les result et permet de recup un result mais que T
        if components != PRODUCTION_AGENT_COMPONENTS_NEEDED{
            return Err("too much or not enough components".to_string());
        }
        Ok(1)
    }
}

impl PurchasingManager{
    fn prospecter(&self) -> Supplier{
        // Supplier::new(????? quantity_available)
        // max 10 par shot mais infini shots
        // peut donc recevoir 5 composants
        // todo!()
        // en partant du fait qu'un fournisseur spawn avec déja des composants au max :
        Supplier{
            quantity_available: SUPPLIER_MAX_COMPONENT,
        }
    }
    fn buy(&self, quantity_wanted : usize, supplier: &mut Supplier, money: &mut isize) -> usize{ //Component
        //supplier.quantity_available -= 10;
        // buy QUE ce qu'on a besoin (limité a 10)
        // vec![Component{};10]
        let mut quantity = quantity_wanted;
        if quantity_wanted >SUPPLIER_MAX_COMPONENT{
            quantity = SUPPLIER_MAX_COMPONENT;
        }
        supplier.quantity_available = quantity;
        *money -= COMPONENT_PRICE;
        quantity
    }
}

impl HumanResources{
    // fn prospecter(poste)
    // donc pas néant mais un métier
    // pas forcément les même metiers (3 métiers diff)
    fn prospecter(&self, profiles: Vec<WorkerEnum>) -> Result<Vec<Profile>, String>{
        // vec![Profile{}, Profile{}, Profile{}]
        // todo!()
        if profiles.len() > HUMAN_RESOURCES_MAX_PROFILES || profiles.len() == 0{
            return Err("too much or not enough profiles".to_string())
        }
        let mut lst: Vec<Profile> = Vec::new();
        for element in profiles{
              lst.push(Profile{potential_job: element});        
        }
        Ok(lst)
    }
    fn hire(&self, profile: &Profile, buildings: &Vec<Building>) -> Result<Worker, String>{
        for building in buildings{
            match profile.potential_job{
                WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_)
                | WorkerEnum::QualityManager(_) | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) 
                | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => {
                    // directeurs et cadres
                    match building.category{
                        BuildingCategory::Office =>{
                            // Ok
                            if !building.is_furnished{
                                // return Err("Not furnished".to_string());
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
                            match profile.potential_job{
                                WorkerEnum::ServiceDirector(_) =>{
                                    if total_directors_space+OFFICE_SPACE_PER_WORKER > 120{
                                        continue;
                                    }
                                }
                                _ =>{
                                    if total_executive_space+OPENSPACE_SPACE_PER_WORKER >200{
                                        continue;
                                    }
                                }
                            }
                            /*
                            if total >= 320{
                                // pas de place
                                // return Err("Not enough space".to_string());
                                continue;
                            }*/
                            // si tjr pas d'erreur arrivée ici, c'est un bureau adéquat
                            // element.workers.push(Worker::new(456, profile.potential_job));
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ =>{
                            // pas ok (pas de bureau adéquat dispo)
                            // return Err("No adequate Office".to_string());
                            continue;
                        }
                    }
                }
                WorkerEnum::ProductionAgent(_) => {
                    match &building.category{
                        BuildingCategory::Workshop => {
                            // Ok
                            if !building.is_furnished{
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &building.workers{
                                match worker.borrow().category{
                                    JobCategory::Technician => total += WORKSHOP_SPACE_PER_WORKER,
                                    _ => {},
                                }
                            }
                            if total+WORKSHOP_SPACE_PER_WORKER > 200 {
                                // pas de place
                                // err
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ =>{
                            // pas ok (pas d'ateliers adéquat dispo)
                            // return Err("No adequate worksop".to_string());
                            continue;
                        }
                    }
                }
                WorkerEnum::LogisticsAgent(_) =>{
                    match &building.category{
                        BuildingCategory::Storage(_) => {
                            if !building.is_furnished{
                                // err
                                continue;
                            }
                            if building.workers.len() >=1{
                                // 1 agent logistique max par entrepot
                                // return Err("Already a LogisticAgent there".to_string());
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job.clone()));
                        }
                        _ => {
                            // pas ok (pas de Storage adéquat dispo)
                            // return Err("Pas de storage adéquat dispo".to_string());
                            continue;
                        }
                    }
                }
            }
        }
        return Err("Pas de bâiment adéquat dispo".to_string());
    }
}

impl OfficeManager{
    fn rent(&self, office_type : BuildingCategory, money: &mut isize) -> Result<Building, String>{
        match office_type{
            BuildingCategory::Office => {
                if *money< 320+800{
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(office_type, false, Vec::new(), 20*10+4*30, 20*30+4*50, 20*10+4*30, 320, 800))
                // 20 spots*10 spaces (openspace) + 4 spots*30 spaces (closed office)
                // 20 spots*30 material (openspace) + 4 spots*50 material (closed office)
                // mensual_space_cost <=> space_per_worker (obviously)               
            }
            BuildingCategory::Workshop => {
                if *money< 200+800{
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(office_type, false, Vec::new(), 4*50, 4*200, 4*50, 200, 800)) 
            }
            BuildingCategory::Storage(_) => {
                if *money< 200+100{
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(office_type, false, Vec::new(), 200, 100, 200, 200, 100))                 
            }
        }
    }
    fn furnish(&self, building: &mut Building, money: isize) -> Result<(), String>{
        // todo!()
        if money < building.one_shot_cost as isize {
            return Err("Not enough money".to_string());
        }
        building.is_furnished = true;
        Ok(())
    }
}

#[derive(Clone)]
pub struct Company{
    money: isize,
    monthly_costs : usize,
    buildings: Vec<Building>,
    storages: Vec<Rc<RefCell<Storage>>>,
    profiles: Vec<Profile>,     // for HR
    workers: Vec<Rc<RefCell<Worker>>>,
    customers: Vec<Customer>,
    suppliers: Vec<Supplier>,
    months_passed: usize,
}

// api pour attraper un employé d'un type
impl Company{
    fn search_worker(&self, job: WorkerEnum) -> Option<Rc<RefCell<Worker>>>{
        for worker in &self.workers{
            // cf Jean (merci)
            if std::mem::discriminant(&job) == std::mem::discriminant(&worker.borrow().job) {
                return Some(worker.clone())
            }
        }
        None
    }
    fn buy(&mut self, money: isize){
        self.money -= money;
    }
    fn next_month(&mut self){
        self.months_passed +=1;
        self.money -= self.monthly_costs as isize;
    }

    fn get_service_director(&self) -> Option<Rc<RefCell<ServiceDirector>>>{
        for worker in &self.workers{
            if let WorkerEnum::ServiceDirector(sd) = &worker.borrow().job {
                if sd.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(sd.clone())));
            }
        }
        None
    }
    fn get_team_manager(&self) -> Option<Rc<RefCell<TeamManager>>>{
        for worker in &self.workers{
            if let WorkerEnum::TeamManager(tm) = &worker.borrow().job {
                if tm.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(tm.clone())));
            }
        }
        None
    }
    fn get_purchasing_manager(&self) -> Option<Rc<RefCell<PurchasingManager>>>{
        for worker in &self.workers{
            if let WorkerEnum::PurchasingManager(pm) = &worker.borrow().job {
                if pm.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(pm.clone())));
            }
        }
        None
    }
    fn get_logistics_agent(&self) -> Option<Rc<RefCell<LogisticsAgent>>>{
        for worker in &self.workers{
            if let WorkerEnum::LogisticsAgent(la) = &worker.borrow().job {
                if la.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(la.clone())));
            }
        }
        None
    }
    fn get_production_agent(&self) -> Option<Rc<RefCell<ProductionAgent>>>{
        for worker in &self.workers{
            if let WorkerEnum::ProductionAgent(pa) = &worker.borrow().job {
                if pa.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(pa.clone())));
            }
        }
        None
    }
    fn get_quality_manager(&self) -> Option<Rc<RefCell<QualityManager>>>{
        for worker in &self.workers{
            if let WorkerEnum::QualityManager(qm) = &worker.borrow().job {
                if qm.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(qm.clone())));
            }
        }
        None
    }
    fn get_office_manager(&self) -> Option<Rc<RefCell<OfficeManager>>>{
        for worker in &self.workers{
            if let WorkerEnum::OfficeManager(om) = &worker.borrow().job {
                if om.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(om.clone())));
            }
        }
        None
    }
    fn get_commercial(&self) -> Option<Rc<RefCell<Commercial>>>{
        for worker in &self.workers{
            if let WorkerEnum::Commercial(c) = &worker.borrow().job {
                if c.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(c.clone())));
            }
        }
        None
    }
    fn get_marketing_manager(&self) -> Option<Rc<RefCell<MarketingManager>>>{
        for worker in &self.workers{
            if let WorkerEnum::MarketingManager(mm) = &worker.borrow().job {
                if mm.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(mm.clone())));
            }
        }
        None
    }
    fn get_human_resources(&self) -> Option<Rc<RefCell<HumanResources>>>{
        for worker in &self.workers{
            if let WorkerEnum::HumanResources(hr) = &worker.borrow().job {
                if hr.is_busy{
                    continue;
                }
                return Some(Rc::new(RefCell::new(hr.clone())));
            }
        }
        None
    }

    fn get_free_customer(&mut self) -> Option<&mut Customer>{
        for customer in &mut self.customers{
            match &customer.order{
                Some(_) => continue,
                None => {
                    let mut oui = customer;
                    return Some(oui);
                },
            }
        }
        None
    }
    fn get_customer(&mut self) -> Option<&mut Customer>{
        // get a customer with an awaiting order
        for customer in &mut self.customers{
            match &customer.order{
                Some(_) => {
                    let mut oui = customer;
                    return Some(oui);
                }
                None => {
                    continue;
                },
            }
        }
        None
    }
    fn get_free_storage(&self) -> Option<Rc<RefCell<Storage>>>{
        for storage in &self.storages{
            if storage.borrow().storage_left == 0{
                continue;
            }
            return Some(storage.clone());
        }
        None
    }
    fn get_components(&self, quantity:usize) -> Result<usize, String>{
        for storage in &self.storages{
            let mut borrow = storage.borrow_mut();
            if quantity > borrow.components {
                return Err("Not enough components in storage".to_string());
            }
            else{
                borrow.components -= quantity;
                return Ok(quantity);
            }
        }
        Err("No components in any storage".to_string())
    }
    fn get_products(&self, quantity:usize) -> Result<usize, String>{
        for storage in &self.storages{
            let mut borrow = storage.borrow_mut();
            if quantity > borrow.products {
                return Err("Not enough products in storage".to_string());
            }
            else{
                borrow.products -= quantity;
                return Ok(quantity);
            }
        }
        Err("No products in any storage".to_string())
    }
    fn store_components(&self, quantity:usize) -> Result<(), String>{
        for worker in &self.workers{
            let worker_borrow = worker.borrow_mut();
            match &worker_borrow.job{
                WorkerEnum::LogisticsAgent(la) =>{
                    match la.stocker(quantity, 0){
                        Ok(_) => return Ok(()),
                        Err(err) => return Err(err),
                    }
                    /*
                    match &la.storage{
                        Some(storage) =>{
                            if storage.borrow().components + quantity > STORAGE_MAXIMUM_SPACE{
                                continue;
                            }
                            storage.borrow_mut().components += quantity;
                            storage.borrow_mut().storage_left -= quantity;
                            return Ok(());
                        }
                        None => continue
                    }
                    */
                }
                _ => continue
            }
        }
        Err("Not enough space in storages".to_string())
    }
    fn store_products(&self, quantity:usize) -> Result<(), String>{
        for worker in &self.workers{
            let worker_borrow = worker.borrow_mut();
            match &worker_borrow.job{
                WorkerEnum::LogisticsAgent(la) =>{
                    match la.stocker(0, quantity){
                        Ok(_) => return Ok(()),
                        Err(err) => return Err(err),
                    }
                }
                _ => continue
            }
        }
        Err("Not enough space in storages".to_string())
    }
}

fn main(){
    /*
    /*
    let office = BuildingCategory::OpenSpace;
    let mut entrepot = Building::new(office, vec![], 1, 2, 3, 4, 7);

    let office = BuildingCategory::Storage(None);

    let mut entrepot = Building::new(office, vec![], 1, 2, 3, 4, 7);
    println!("aaa");*/

    // test office API/display
    let worker0 = Worker::new(1, WorkerEnum::LogisticsAgent(LogisticsAgent));
    let mut patate = Building::new(BuildingCategory::Storage(None), false, vec![worker0],12,12,12,12,12);
    // println!("{:?}", patate);
    // println!("{}", patate);

    let worker1 = Worker::new(1, WorkerEnum::LogisticsAgent(LogisticsAgent));

    let director1 = Worker::new_director(2, vec![JobService::General]);
    let manager1 = Worker::new_manager(1, vec![JobService::Operations], vec![WorkerEnum::Commercial(Commercial)]);
    //println!("{:?}", director1);
    //println!("{:?}", manager1);
    println!("{}", director1);
    println!("{}", manager1);

    // ----------------------------------
    let commercial1: Commercial = Commercial {}; // hardcodé en fait
    let commercial2 = Worker::new(5, WorkerEnum::Commercial((Commercial)));
    {
        // en vrai ça marche mais faut écrire un pavé dans impl Worker
        // donc soit ça soit if let
        let araar = commercial2.prospecter();
        println!();
        println!("{}", commercial2);
        println!("{}", araar);
        println!();
    }
    if let WorkerEnum::Commercial(commercial) = commercial2.job {
        let ttt = commercial.prospecter();
    } // bonne facon de faire 
    // ------
    let commercial3 = Worker::new(5, WorkerEnum::Commercial(Commercial));
    if let WorkerEnum::Commercial(commercial) = &commercial3.job {
        let yyy = commercial.prospecter();
    } // bonne facon de faire avec ref
    /*
    let client1 = match commercial1{
        WorkerEnum::Commercial(commercial1) => Commercial::prospecter(),
        _ => Customer::new(0, Vec::new()),
    };*/
    let mut client1 = commercial1.prospecter();
    println!("{:?}", client1);
    commercial1.vendre(&mut client1, 0);
    println!("{}", client1);
    let a = commercial1.livrer(&mut client1, Vec::new(), 50);
    println!("{}", client1);
    println!("{:?}", a);

    // test stockage ---------------------------------------
    let ouvrier = Worker::new(5, WorkerEnum::LogisticsAgent((LogisticsAgent)));
    let mut entrepot = Building::new(BuildingCategory::Storage((None)), false, vec![ouvrier], 6,6,6,6,6);
    /*
    // attention changement de type de warehouse, cette ligne va peut etre crash quand tu decommente :
    if let WorkerEnum::LogisticsAgent(ref logistic_agent) = ouvrier.job{
        if let BuildingCategory::Storage(Some(ref mut storage)) = entrepot.category{
            println!("{:?}", storage);
        }
        // let verif = logistic_agent.stocker(vec![Component{}], vec![Product{}], entrepot.category);
        // println!("{:?}", entrepot);
        // println!("{:?}", verif);
    }
    */
    if let BuildingCategory::Storage(Some(ref mut storage)) = entrepot.category {
        storage.products.push(Product);
        storage.products.push(Product);
        storage.components.push(Component);
        storage.components.push(Component);
        storage.components.push(Component);
        println!("Products: {:?}", storage.products);
        println!("Components: {:?}", storage.components);
        println!("{}", storage);
    }

    // test HR -------------------------------
    let mut hr = Worker::new(456, WorkerEnum::HumanResources(HumanResources));
    let mut hr_wanted = vec![WorkerEnum::QualityManager(QualityManager)];
    if let WorkerEnum::HumanResources(hum) = &hr.job {
        match hum.prospecter(hr_wanted) {
            Ok(profils) => {
                /*
                // profil_ref est une référence vers le Profile dans le Vec, pas de move
                let profil_ref = &profils[0];
                // pour lire le WorkerEnum à l'intérieur sans le déplacer :
                println!("Premier profil: {:?}", &profil_ref.potential_job);
                // ...utiliser profil_ref en lecture uniquement...
                let marchepas = Profile{potential_job:WorkerEnum::QualityManager(QualityManager)};
                match hum.hire(profil_ref, vec![Building::new(BuildingCategory::Office, true, Vec::new(), 78, 78, 78, 78, 78)]){
                    Ok(rrr) => {
                        println!("{}", rrr);
                    }
                    Err(str) =>{
                        println!("{}", str);
                    }
                }
                */
                for profil in profils{
                    match hum.hire(profil, &vec![Building::new(BuildingCategory::Office, true, Vec::new(), 78, 78, 78, 78, 78)]){
                        Ok(rrr) => {
                            println!("{}", rrr);
                        }
                        Err(str) =>{
                            println!("{}", str);
                        }
                    }
                }
            }
            Err(e) => {
                println!("Erreur lors du recrutement: {}", e);
            }
        }
    }
    */

    // --------------------------------------------------------------------------------------- 
    // GAME START CONDITIONS
    let mut exail = Company{
        money: INITIAL_MONEY,
        monthly_costs: (OFFICE_MENSUAL_COST+WORKSHOP_MENSUAL_COST+STORAGE_MENSUAL_COST) as usize,
        buildings: {
            vec![
                // Office::new(office, is_furnished, workers, space_per_worker, material_per_worker, mensual_space_cost, mensual_cost, one_shot_cost)
                Building::new(BuildingCategory::Office, true, Vec::new(), 10+30, 50+30, 1, 320, 800),
                Building::new(BuildingCategory::Workshop, true, Vec::new(), 50, 200, 1, 200, 800),
                Building::new(BuildingCategory::Storage(None), true, Vec::new(), 200, 100, 1, 200, 800)                
            ]},
        profiles: Vec::new(),
        workers:{
            vec![
                Rc::new(RefCell::new(Worker::new(1, WorkerEnum::PurchasingManager(PurchasingManager{is_busy: false, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(2, WorkerEnum::LogisticsAgent(LogisticsAgent{is_busy: false, busy_for:0, storage: None})))),
                Rc::new(RefCell::new(Worker::new(3, WorkerEnum::ProductionAgent(ProductionAgent{is_busy: false, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(4, WorkerEnum::HumanResources(HumanResources{is_busy: false, busy_for: 0})))),
                Rc::new(RefCell::new(Worker::new(5, WorkerEnum::Commercial(Commercial{is_busy: false, busy_for: 0}))))
            ]},
        storages:Vec::new(),
        customers: Vec::new(),
        suppliers: Vec::new(),
        months_passed: 0            
    };
    exail.buildings[0].workers.push(exail.workers[0].clone());
    exail.buildings[2].workers.push(exail.workers[1].clone());
    exail.buildings[1].workers.push(exail.workers[2].clone());
    exail.buildings[0].workers.push(exail.workers[3].clone());
    exail.buildings[0].workers.push(exail.workers[4].clone());
    //--
    // on relie le (meme) storage a la liste des batiments, a la liste des storage, et a l'agent logistique :
    let storage = Rc::new(RefCell::new(Storage{storage_left: STORAGE_MAXIMUM_SPACE, products: 0, components: 0, is_assigned: false}));
    let bc = BuildingCategory::Storage(Some(storage.clone()));
    let al = LogisticsAgent{is_busy: false, busy_for:0, storage: Some(storage.clone())};
    let worker_al = Rc::new(RefCell::new(Worker::new(465, WorkerEnum::LogisticsAgent(al))));
    exail.buildings[2].workers.push(worker_al.clone());
    exail.buildings[2].category = bc;
    exail.storages.push(storage);
    println!("{}", exail.buildings[2]);
    exail.workers[1] = worker_al;



    let commercial = exail.search_worker(WorkerEnum::Commercial(Commercial{is_busy: false, busy_for: 0}));
    println!("{:?}", commercial);
    match &commercial{
        Some(aaa) => println!("commercial found"),
        None => println!("commercial not found")
    }
    if let WorkerEnum::Commercial(c) = &commercial.unwrap().borrow().job {
        // you are a Commercial in this scope
        let mut client = c.prospecter();
        //println!("oiu");
        println!("{:?}", client);
        // println!("{}", exail.customers[0]);
        c.vendre(&mut client, exail.months_passed);
        exail.customers.push(client); // obligé de vendre puis push parce que push prend la pleine pro de client
        println!("{:?}", exail.customers[0]);
    }

    // new way
    if let Some(hr) = exail.get_human_resources(){
        let lst_profiles_wanted = vec![WorkerEnum::OfficeManager(OfficeManager{is_busy: false, busy_for: 0}), WorkerEnum::MarketingManager(MarketingManager{is_busy: false, busy_for: 0})];
        let profiles_wanted = hr.borrow().prospecter(lst_profiles_wanted);
        let mut lst: Vec<Rc<RefCell<Worker>>> = Vec::new();
        let mut lst2: Vec<Profile> = Vec::new();
        for profile in profiles_wanted.unwrap(){
            let tmp = hr.borrow().hire(&profile, &exail.buildings).unwrap();
            lst2.push(profile);
            lst.push(Rc::new(RefCell::new(tmp)));
        }
        exail.workers.extend( lst); // or append(&mut lst)
        exail.profiles.extend(lst2);
        // crash if try to use hr after this line        
    }

    
    /* Lionel :
    let human = exail.search_worker(WorkerEnum::HumanResources(HumanResources));
    println!("{:?}", human);
    let mut new_workers = if let Some(worker) = human { // 3
        let new_workers = if let WorkerEnum::HumanResources(ref hr) = worker.job { // 2
            // you are a HR in this scope
            let lst_profiles_wanted = vec![WorkerEnum::OfficeManager(OfficeManager), WorkerEnum::MarketingManager(MarketingManager)];
            let new_workers = if let Ok(profiles_wanted) = hr.prospecter(lst_profiles_wanted) { // 1
                let mut new_workers = Vec::new();
                for profile in &profiles_wanted {
                    if let Ok(hired_worker) = hr.hire(profile, &exail.buildings) {
                        new_workers.push(Rc::new(hired_worker));
                    }
                    // exail.profiles.push(profile);                    
                }
                new_workers
            } else { // 1
                Vec::new()
            };
            new_workers
        } else { // 2
            Vec::new()
        };
        new_workers
    } else { // 3
        Vec::new()
    };
    exail.workers.append(&mut new_workers);
    */

    if let Some(om) = exail.get_office_manager(){
        let new_build = om.borrow().rent(BuildingCategory::Office, &mut exail.money);
        let test = new_build.unwrap();
        println!("{}", test);
        exail.buildings.push(test);
    }
    if let Some(om) = exail.get_office_manager(){
        for office in &mut exail.buildings{
            if office.is_furnished == false{
                om.borrow().furnish(office, exail.money);
            }
        }
    }

    println!();
    println!();
    println!();
    // to be deleted
    for storage in &exail.storages{
        println!("@@@@@@@ {}", storage.borrow());
    }

    if let Some(la) = exail.get_logistics_agent(){
        println!("546{:?}", la.borrow());
        la.borrow().stocker(0, 6);
        println!("--- {:?}", la.borrow().storage.clone().unwrap());
    }
    if let BuildingCategory::Storage(storage) = &exail.buildings[2].category{
        println!("---/ {}", storage.as_ref().unwrap().borrow());
    }
    for storage in &exail.storages{
        println!("@@@@@@@ {}", storage.borrow());
    }
    println!("---- {}", exail.get_free_storage().unwrap().borrow());
    let quantity = {
        let client = exail.get_customer().unwrap();
        client.order.as_ref().unwrap().quantity
    };
    println!("client asking for {} but we have 6", quantity);
    let products = exail.get_products(quantity).unwrap();       // random (deliberate) panic
    if let Some(c) = exail.get_commercial(){
        let money = c.borrow().livrer(exail.get_customer().unwrap(), products, 546).unwrap();
        exail.money += money as isize;
    }

    exail.store_components(4);
    for storage in &exail.storages{
        println!("@@@@@@@ {}", storage.borrow());
    }

    print!("\x1B[2J\x1B[1;1H"); // "clear" screen
    println!("{}", exail);
    println!("{:?}", exail.profiles);



    /* Me: 
    let exail_clone = exail.clone();    // read
    let human: Option<&Worker> = exail_clone.search_worker(WorkerEnum::HumanResources(HumanResources));
    println!("{:?}", human);
    match human{
        Some(aaa) => println!("lets gooo"),
        None => println!("pas lets goooo")
    }
    if let WorkerEnum::HumanResources(hr) = &human.unwrap().job {
        // you are a HR in this scope
        let lst_profiles_wanted = vec![WorkerEnum::OfficeManager(OfficeManager), WorkerEnum::MarketingManager(MarketingManager)];
        let profiles_wanted = hr.prospecter(lst_profiles_wanted);
        for profile in profiles_wanted.unwrap(){
            let tmp = hr.hire(&profile, &exail.buildings).unwrap();
            exail.profiles.push(profile);
            exail.workers.push(tmp.into());
        }
    }

    let pmanager = exail_clone.search_worker(WorkerEnum::PurchasingManager(PurchasingManager));
    println!("{:?}", pmanager);
    if let WorkerEnum::PurchasingManager(pm) = &pmanager.unwrap().job {
        // you are a PurchasingManager in this scope
        let supplier = pm.prospecter();
        exail.suppliers.push(supplier);
        let component = pm.buy(6, &mut exail.suppliers[0], &mut exail.money);
        println!("{:?}", exail.money);

        let agent = exail_clone.search_worker(WorkerEnum::LogisticsAgent(LogisticsAgent));
        println!("{:?}", agent);
        if let WorkerEnum::LogisticsAgent(la) = &agent.unwrap().job{
            let test = la.stocker(component, Vec::new(), &mut exail.buildings[2]);
            match test{
                Ok(aa) => println!("oiu"),
                Err(err) => println!("{}", err),
            }
            if let BuildingCategory::Storage(storage) = &exail.buildings[2].category{ // ah bon
                println!("{}", storage.clone().unwrap());
            }
        }
    }
    */
    


}