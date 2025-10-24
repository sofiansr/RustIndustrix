use std::{fmt, mem, path::Components}; // display  // todo: check error for "fn produce" : path::Components
use rand::Rng; // random number 

#[derive(Debug)]
struct ServiceDirector{
    services: Vec<JobService>,
}

#[derive(Debug)]
struct TeamManager{
    services: Vec<JobService>,
    under_team: Vec<WorkerEnum>
}

#[derive(Debug)]
struct PurchasingManager;

#[derive(Debug)]
struct LogisticsAgent;

#[derive(Debug)]
struct ProductionAgent;

#[derive(Debug)]
struct QualityManager;

#[derive(Debug)]
struct HumanResources;

#[derive(Debug)]
struct OfficeManager;

#[derive(Debug)]
struct Commercial;

#[derive(Debug)]
struct MarketingManager;

#[derive(Debug)]
struct Worker{
    job: WorkerEnum,
    category: JobCategory,
    id: u32,
    salary: f32,
}

#[derive(Debug)]
enum WorkerEnum{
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

#[derive(Debug)]
enum JobService{
    Versatile,
    Operations,
    General,
    Commercial,
}

#[derive(Debug)]
enum JobCategory{
    Director,
    Executive,
    Technician,
}

struct Profile{
    potential_job: WorkerEnum,
}

#[derive(Debug)]
pub struct Building{
    category: BuildingCategory,
    //storage: Option<Storage>, // 
    is_furnished: bool,
    workers: Vec<Worker>,
    space_per_worker: u32,
    material_per_worker: u32,
    mensual_space_cost: u32, // ?
    mensual_cost: u32,
    one_shot_cost: u32,
}

#[derive(Debug)]
pub enum BuildingCategory{
    // OpenSpace, an open space is included in a office
    Office,
    Workshop,
    //Storage,
    Storage(Option<Storage>),
}

#[derive(Debug)]
struct Product;

#[derive(Debug, Clone)]
struct Component;

// composants vs produit par rapport à la place
#[derive(Debug)]
struct Storage{
    storage_left: usize,
    // agent: LogisticsAgent,
    products: Vec<Product>,
    components: Vec<Component>,
    // total storage = 1*nb_composant+2*nb_products <=100
}

#[derive(Debug)]
struct Customer{
    id: u32,
    // orders: Vec<Order>,
    order: Option<Order>,   // a client can have either no order or one order
}

//1 seul type de compo
#[derive(Debug)]
struct Order{
    quantity: u32,
    // components: MaterialType, // components needed for the product XX
    // suppliers: Supplier, // which we buy to the suppliers XX
    start_time: u32,
    deadline: u32,
    price: u32,
    // ref vers client ? et supprimer orders de customer ?
}

// implementation
// macro "!" "todo!()"=pass

#[derive(Debug)]
struct Supplier{
    quantity_available: u32,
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
    fn new(id:u32, metier: WorkerEnum) -> Worker{
        /*
        Worker{
            id,
            salary,
            job: metier,
        }*/
        let salalary = match metier{
            WorkerEnum::ServiceDirector(_) => 300.0,
            WorkerEnum::TeamManager(_) => 200.0,
            WorkerEnum::PurchasingManager(_) => 200.0,
            WorkerEnum::LogisticsAgent(_) => 100.0,
            WorkerEnum::ProductionAgent(_) => 100.0,
            WorkerEnum::QualityManager(_) => 200.0,
            WorkerEnum::HumanResources(_) => 200.0,
            WorkerEnum::OfficeManager(_) => 200.0,
            WorkerEnum::Commercial(_) => 200.0,
            WorkerEnum::MarketingManager(_) => 200.0,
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
            salary: salalary,       // todo: remove salary from parameters            
        }
    }
    fn new_director(id:u32, services:Vec<JobService>) -> Worker{
        let tmp = ServiceDirector{services};
        let tmp2 = WorkerEnum::ServiceDirector(tmp);
        Worker{
            job: tmp2,            
            category: JobCategory::Director,
            id,
            salary: 300.0,            
        }
    }
    fn new_manager(id:u32, services:Vec<JobService>, under_team:Vec<WorkerEnum>) -> Worker{
        let tmp = TeamManager{services, under_team};
        let tmp2 = WorkerEnum::TeamManager(tmp);
        Worker{
            job: tmp2,            
            category: JobCategory::Executive,
            id,
            salary: 200.0,            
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

impl fmt::Display for JobService{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            JobService::Versatile => write!(f, "Versatile"),
            JobService::Operations => write!(f, "Operations"),
            JobService::General => write!(f, "General"),
            JobService::Commercial => write!(f, "Commercial"),
            _ => write!(f, "error")
        }
    }
}

impl fmt::Display for JobCategory{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            JobCategory::Director => write!(f, "Director"),
            JobCategory::Executive => write!(f, "Executive"),
            JobCategory::Technician => write!(f, "Technician"),            
            _ => write!(f, "error")
        }
    }
}

impl fmt::Display for WorkerEnum{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            WorkerEnum::ServiceDirector(_) => write!(f, "ServiceDirector"),
            WorkerEnum::TeamManager(_) => write!(f, "TeamManager"),
            WorkerEnum::PurchasingManager(_) => write!(f, "PurchasingManager"),
            WorkerEnum::LogisticsAgent(_) => write!(f, "LogisticsAgent"),
            WorkerEnum::ProductionAgent(_) => write!(f, "ProductionAgent"),
            WorkerEnum::QualityManager(_) => write!(f, "QualityManager"),
            WorkerEnum::HumanResources(_) => write!(f, "HumanResources"),
            WorkerEnum::OfficeManager(_) => write!(f, "OfficeManager"),
            WorkerEnum::Commercial(_) => write!(f, "Commercial"),
            WorkerEnum::MarketingManager(_) => write!(f, "MarketingManager"),
            _ => write!(f, "error")
        }
    }
}

impl fmt::Display for Worker{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.job {
            WorkerEnum::ServiceDirector(sd) => {
                write!(f, "Cet employé {} est un {} n°{} et gagne {} euros\n", self.category, self.job, self.id, self.salary);
                write!(f, "Ce directeur dirige les services suivant : ");
                for element in &sd.services{
                    write!(f, "{}, ", element);
                }
                write!(f, "\nFin de la liste\n");
            }
            WorkerEnum::TeamManager(tm) => {
                write!(f, "Cet employé {} est un {} n°{} et gagne {} euros\n", self.category, self.job, self.id, self.salary);
                write!(f, "Ce manager dirige les services suivant : ");
                for element in &tm.services{
                    write!(f, "{}, ", element);
                }
                write!(f, "\nCe manager manage les métiers suivant : ");
                for element in &tm.under_team{
                    write!(f, "{}, ", element);
                }
                write!(f, "\nFin de la liste\n");                
            }
            _ => {}
        }
        // -
        write!(f, "Cet employé {} est un {} n°{} et gagne {} euros", self.category, self.job, self.id, self.salary)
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
    fn new(quantity: u32, start_time: u32, deadline: u32, price: u32) -> Order{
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
    fn new(id:u32) -> Customer{
        Customer{
            id,
            order: None, // could be empty
        }
    }
    fn new_order(&mut self, quantity: u32, start_time: u32, deadline: u32, price: u32){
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

impl fmt::Display for Order{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cette commande contient {} produits, démarrée le {} mois, à rendre dans {} mois, et coûte {} euros", self.quantity, self.start_time, self.deadline, self.price)
    }
}

impl fmt::Display for Customer{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /*
        write!(f, "Client n°{}, liste de commandes :", self.id);
        for element in &self.orders{
            write!(f, "\n{}", element);
        }
        write!(f, "\nListe de commande terminée")
        */
        //write!(f, "test {}", self.id)
        write!(f, "Client n°{}, commande actuelle: \n", self.id);
        match &self.order{
            Some(a) => write!(f, "Quantité:{}, date de début:{}, deadline:{}, prix:{}", a.quantity, a.start_time, a.deadline, a.price),
            None => write!(f, "Pas de commande")
        }
        // write!(f, "Quantité:{}, date de début:{}, deadline:{}, prix:{}", self.order.as_ref().unwrap().quantity, self.order.as_ref().unwrap().start_time, self.order.as_ref().unwrap().deadline, self.order.as_ref().unwrap().price)
    }
}

impl Building{
    fn new(category: BuildingCategory, is_furnished: bool, workers : Vec<Worker>, space_per_worker: u32, material_per_worker: u32, mensual_space_cost: u32, mensual_cost: u32, one_shot_cost: u32) -> Building{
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
                            BuildingCategory::Storage(Some(Storage{
                                storage_left:100,
                                // agent: LogisticsAgent,
                                products:Vec::new(),
                                components:Vec::new(),
                            }))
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

impl fmt::Display for Building{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let type_office = match self.category{
            // OfficeType::OpenSpace => "OpenSpace",
            BuildingCategory::Office => "Office",
            BuildingCategory::Workshop => "Workshop",
            BuildingCategory::Storage(_) => "Storage",
        };
        write!(f, "Ce bâtiment est un {}, avec les employés suivant dedans :\n", type_office);
        for element in &self.workers{
            write!(f, "{}, ", element);
        }
        write!(f, "\nAménagé:{}, {} place par employé, {} matériaux par employé, coûte mensuellement {} espaces, coûte mensuellement {} euros, 
            et à couté {} euros lors de son aménagement",
            self.is_furnished, self.space_per_worker, self.material_per_worker, self.mensual_space_cost, self.mensual_cost, self.one_shot_cost)
    }
}

impl fmt::Display for Storage{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Place restantes : {},  nombre de composants : {}, nombre de produits : {}", self.storage_left, self.products.len(), self.components.len())
    }
}

impl Supplier{
    fn new(quantity_available: u32) -> Supplier{
        Supplier{
            quantity_available
        }
    }
    fn update_quantity(&mut self, quantity: u32){
        self.quantity_available += quantity;
    }
    fn show(&self){
        println!("{}", &self);
    }
}

impl fmt::Display for Supplier{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ce fournisseur possède {} composant(s)", self.quantity_available)
    }
}

impl Commercial{
    fn prospecter(&self)->Customer{
        Customer::new(1)
    }
    fn vendre(&self, customer: &mut Customer, start_time: u32){
        let quantity= rand::thread_rng().gen_range(1..11);
        let deadline = rand::thread_rng().gen_range(6..25);
        let commande = Order{
            quantity: quantity,
            start_time: start_time,
            deadline: deadline,
            price: 4000*quantity,
        };
        customer.order = Some(commande);
    }
    fn livrer(&self, customer: &mut Customer, products: Vec<Product>, time:u32) -> Result<u32,String>{
        // todo!()
        /*
        let order = customer.order;
        let money = order.price // already calculated
        */
        // mem::drop(customer.order)
        // ou mem::drop(customer)
        if let Some(aaa) = &customer.order{
            if time>time+aaa.deadline{
                return Err("Deadline exceeded".to_string());
            }
            let money = aaa.price;
            customer.order = None;  // fix the line under
            mem::drop(customer);    // useless : "calls to `std::mem::drop` with a reference instead of an owned value does nothing"
            Ok(money)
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
    fn stocker(&self, components: Vec<Component>, products: Vec<Product>, warehouse: &mut Building) -> Result<(), String> {
        let total = components.len() + 2*products.len();
        if total > 100{
            return Err(String::from("pas assez de place"));
            // je sais pas pourquoi le return est obligé
        }
        if let BuildingCategory::Storage(Some(ref mut storage)) = warehouse.category{
            storage.storage_left -= total;
            storage.products.extend(products);
            storage.components.extend(components);
        }
        /*
        warehouse.storage_left -= total;
        warehouse.products.extend(products);
        warehouse.components.extend(components);
        */
        Ok(())
    }
}

impl ProductionAgent{
    fn produce(components: Vec<Components>) -> Result<Product, String>{
        //crate anyhow
        // formalise les result et permet de recup un result mais que T
        if components.len() != 6{
            return Err("too much or not enough components".to_string());
        }
        Ok(Product{})
    }
}

impl PurchasingManager{
    fn prospecter() -> Supplier{
        // Supplier::new(????? quantity_available)
        // max 10 par shot mais infini shots
        // peut donc recevoir 5 composants
        // todo!()
        // en partant du fait qu'un fournisseur spawn avec déja des composants au max :
        Supplier{
            quantity_available: 10,
        }
    }
    fn buy(quantity_wanted : u32, supplier: &mut Supplier, money: u32) -> Vec<Component>{
        //supplier.quantity_available -= 10;
        // buy QUE ce qu'on a besoin (limité a 10)
        // vec![Component{};10]
        let mut quantity = quantity_wanted;
        if quantity_wanted >10{
            quantity = 10;
        }
        supplier.quantity_available = quantity;
        vec![Component{};quantity.try_into().unwrap()]
    }
}

impl HumanResources{
    // fn prospecter(poste)
    // donc pas néant mais un métier
    // pas forcément les même metiers (3 métiers diff)
    fn prospecter(&self, profiles: Vec<WorkerEnum>) -> Result<Vec<Profile>, String>{
        // vec![Profile{}, Profile{}, Profile{}]
        // todo!()
        if profiles.len() > 3 || profiles.len() == 0{
            return Err("too much or not enough profiles".to_string())
        }
        let mut lst: Vec<Profile> = Vec::new();
        for element in profiles{
              lst.push(Profile{potential_job: element});        
        }
        Ok(lst)
    }
    fn hire(&self, profile: Profile, buildings: &Vec<Building>) -> Result<Worker, String>{
        for element in buildings{
            match profile.potential_job{
                WorkerEnum::ServiceDirector(_) | WorkerEnum::TeamManager(_) | WorkerEnum::PurchasingManager(_)
                | WorkerEnum::QualityManager(_) | WorkerEnum::HumanResources(_) | WorkerEnum::OfficeManager(_) 
                | WorkerEnum::Commercial(_) | WorkerEnum::MarketingManager(_) => {
                    // directeurs et cadres
                    match element.category{
                        BuildingCategory::Office =>{
                            // Ok
                            if !element.is_furnished{
                                // return Err("Not furnished".to_string());
                                continue;
                            }
                            let mut total = 0;
                            for worker in &element.workers{
                                match worker.category{
                                    JobCategory::Director => total += 30,
                                    JobCategory::Executive => total +=10,
                                    _ => {},
                                }
                            }
                            match profile.potential_job{
                                WorkerEnum::ServiceDirector(_) =>{
                                    if total+30 > 320{
                                        continue;
                                    }
                                }
                                _ =>{
                                    if total+10 >320{
                                        continue;
                                    }
                                }
                            }
                            if(total >= 320){
                                // pas de place
                                // return Err("Not enough space".to_string());
                                continue;
                            }
                            // si tjr pas d'erreur arrivée ici, c'est un bureau adéquat
                            // element.workers.push(Worker::new(456, profile.potential_job));
                            return Ok(Worker::new(999, profile.potential_job));
                        }
                        _ =>{
                            // pas ok (pas de bureau adéquat dispo)
                            // return Err("No adequate Office".to_string());
                            continue;
                        }
                    }
                }
                WorkerEnum::LogisticsAgent(_) | WorkerEnum::ProductionAgent(_) => {
                    // techniciens
                    match &element.category{
                        BuildingCategory::Workshop => {
                            // Ok
                            if !element.is_furnished{
                                // err
                                continue;
                            }
                            let mut total = 0;
                            for worker in &element.workers{
                                match worker.category{
                                    JobCategory::Technician => total += 50,
                                    _ => {},
                                }
                            }
                            if(total >= 200){
                                // pas de place
                                // err
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job));
                        }
                        BuildingCategory::Storage(oui ) => {
                            if !element.is_furnished{
                                // err
                                continue;
                            }
                            if element.workers.len() >=1{
                                // 1 technicien max par entrepot
                                // return Err("Already a technician there".to_string());
                                continue;
                            }
                            return Ok(Worker::new(999, profile.potential_job));
                        }
                        _ => {
                            // pas ok (pas de bureau adéquat dispo)
                            // return Err("Pas de bureau adéquat dispo".to_string());
                            continue;
                        }
                    }
                }
            }
        }
        // Ok(Worker::new(999, profile.potential_job))
        return Err("Pas de bureau adéquat dispo".to_string());
    }
}

impl OfficeManager{
    fn rent(office_type : BuildingCategory, money: u64) -> Result<Building, String>{
        match office_type{
            BuildingCategory::Office => {
                if money< 320+800{
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(office_type, false, Vec::new(), 20*10+4*30, 20*30+4*50, 20*10+4*30, 320, 800))
                // 20 spots*10 spaces (openspace) + 4 spots*30 spaces (closed office)
                // 20 spots*30 material (openspace) + 4 spots*50 material (closed office)
                // mensual_space_cost <=> space_per_worker (obviously)               
            }
            BuildingCategory::Workshop => {
                if money< 200+800{
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(office_type, false, Vec::new(), 4*50, 4*200, 4*50, 200, 800)) 
            }
            BuildingCategory::Storage(_) => {
                if money< 200+100{
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(office_type, false, Vec::new(), 200, 100, 200, 200, 100))                 
            }
        }
    }
    fn furnish(building: &mut Building, money: u64, ) -> Result<(), String>{
        // todo!()
        if(money < building.one_shot_cost.into()){
            return Err("Not enough money".to_string());
        }
        building.is_furnished = true;
        Ok(())
    }
}

struct Company{
    money: u64,
    monthly_costs : i64,
    buildings: Vec<Building>,
    profiles: Vec<Profile>,     // for HR
    workers: Vec<Worker>,
    customers: Vec<Customer>,
    suppliers: Vec<Supplier>,
    months_passed: u32,
}

// api pour attraper un employé d'un type

fn main(){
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
}