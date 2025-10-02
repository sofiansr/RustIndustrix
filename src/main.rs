use rand::Rng;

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

#[derive(Debug)]
struct Office{
    office: OfficeType,
    //storage: Option<Storage>, // 
    workers: Vec<Worker>,
    space_per_worker: u32,
    material_per_worker: u32,
    mensual_space_cost: u32, // ?
    mensual_cost: u32,
    one_shot_cost: u32,
}

#[derive(Debug)]
enum OfficeType{
    OpenSpace,
    Office,
    Workshop,
    //Storage,
    Storage(Option<Storage>),
}

#[derive(Debug)]
struct Product;

#[derive(Debug)]
struct Component;

// composants vs produit par rapport à la place
#[derive(Debug)]
struct Storage{
    storage_left: u32,
    agent: LogisticsAgent,
    products: Vec<Product>,
    components: Vec<Component>,
    // total storage = 1*nb_composant+2*nb_products <=100
}

#[derive(Debug)]
struct Customer{
    id: u32,
    orders: Vec<Order>,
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
}

// API ------------------------------------------------------
impl Worker{
    fn new(id:u32, salary:f32, metier: WorkerEnum) -> Worker{
        Worker{
            id,
            salary,
            job: metier,
        }
    }
    fn new_director(id:u32, salary:f32, services:Vec<JobService>) -> Worker{
        let tmp = ServiceDirector{services};
        let tmp2 = WorkerEnum::ServiceDirector(tmp);
        Worker{
            id,
            salary,
            job: tmp2,
        }
    }
    fn new_manager(id:u32, salary:f32, services:Vec<JobService>, under_team:Vec<WorkerEnum>) -> Worker{
        let tmp = TeamManager{services, under_team};
        let tmp2 = WorkerEnum::TeamManager(tmp);
        Worker{
            id,
            salary,
            job: tmp2,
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
}

impl TeamManager{
    fn add_service(&mut self, service: JobService){
        self.services.push(service);
    }
    fn add_subteam(&mut self, under_team: WorkerEnum){
        self.under_team.push(under_team);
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
}

impl Customer{
    fn new(id:u32, orders: Vec<Order>) -> Customer{
        Customer{
            id,
            orders, // could be empty
        }
    }
    fn new_order(&mut self, quantity: u32, start_time: u32, deadline: u32, price: u32){
        self.orders.push(Order{
            quantity,
            start_time,
            deadline,
            price,
        });
    }
}

impl Office{
    fn new(office: OfficeType, workers : Vec<Worker>, space_per_worker: u32, material_per_worker: u32, mensual_space_cost: u32, mensual_cost: u32, one_shot_cost: u32) -> Office{
        match office{
            // if user wants a new storage building
            OfficeType::Storage(storage) => {
                Office{
                    /*
                    office: OfficeType::Storage(Some(Storage{
                        storage_left:100,
                        agent: LogisticsAgent,
                        products:Vec::new(),
                        components:Vec::new(),
                    })),
                   */
                    // if an existing storage is provided, use it, otherwise create it
                    office: match storage {
                        Some(storage) => {
                            OfficeType::Storage(Some(storage))
                        },
                        None => {
                            OfficeType::Storage(Some(Storage{
                                storage_left:100,
                                agent: LogisticsAgent,
                                products:Vec::new(),
                                components:Vec::new(),
                            }))
                        }
                    },
                    workers,
                    space_per_worker,
                    material_per_worker,
                    mensual_space_cost,
                    mensual_cost,
                    one_shot_cost,
                }
            }
            // if he wants a openspace, etc... :
            _ =>{
                Office{
                    office,
                    //storage: None, //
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
}

impl Commercial{
    fn prospecter(&self)->Customer{
        Customer::new(1, Vec::new())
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
        customer.orders.push(commande);
    }
}

impl LogisticsAgent{
    fn stocker(&self, components: Vec<Component>, products: Vec<Product>, warehouse: &mut Storage) -> Result<(), String> {
        let total = components.len() + 2*products.len();
        if total > 100{
            return Err(String::from("pas assez de place"));
            // je sais pas pourquoi le return est obligé
        }
        warehouse.storage_left -= total;
        warehouse.products.extend(products);
        warehouse.components.extend(components);
        Ok(())
    }
}

fn main(){
    /*
    let office = OfficeType::OpenSpace;
    let mut entrepot = Office::new(office, vec![], 1, 2, 3, 4, 7);

    let office = OfficeType::Storage(None);

    let mut entrepot = Office::new(office, vec![], 1, 2, 3, 4, 7);
    println!("aaa");*/

    let mut patate = Office::new(OfficeType::Storage(None), Vec::new(),12,12,12,12,12);
    // println!("{:?}", patate);

    let worker1 = Worker::new(1, 35000.0, WorkerEnum::LogisticsAgent(LogisticsAgent));

    let director1 = Worker::new_director(2,2000.0, vec![JobService::General]);
    let manager1 = Worker::new_manager(1, 2.0, vec![JobService::Operations], vec![WorkerEnum::Commercial(Commercial)]);
    //println!("{:?}", director1);
    //println!("{:?}", manager1);

    // ----------------------------------
    let commercial1: Commercial = Commercial {}; // hardcodé en fait
    let commercial2 = Worker::new(5, 154.0, WorkerEnum::Commercial((Commercial)));
    if let WorkerEnum::Commercial(commercial) = commercial2.job {
        let ttt = commercial.prospecter();
    } // bonne facon de faire 
    // ------
    let commercial3 = Worker::new(5, 154.0, WorkerEnum::Commercial(Commercial));
    if let WorkerEnum::Commercial(commercial) = &commercial3.job {
        let yyy = commercial.prospecter();
    } // bonne facon de faire avec ref
    /*
    let client1 = match commercial1{
        WorkerEnum::Commercial(commercial1) => Commercial::prospecter(),
        _ => Customer::new(0, Vec::new()),
    };*/
    // test stockage ---------------------------------------
    let ouvrier = Worker::new(5,5.0,WorkerEnum::LogisticsAgent((LogisticsAgent)));
    let mut entrepot = Office::new(OfficeType::Storage((None)), vec![ouvrier], 6,6,6,6,6);
    /*
    if let WorkerEnum::LogisticsAgent(ref logistic_agent) = ouvrier.job{
        if let OfficeType::Storage(Some(ref mut storage)) = entrepot.office{
            println!("{:?}", storage);
        }
        // let verif = logistic_agent.stocker(vec![Component{}], vec![Product{}], entrepot.office);
        // println!("{:?}", entrepot);
        // println!("{:?}", verif);
    }
    */
    if let OfficeType::Storage(Some(ref mut storage)) = entrepot.office {
        storage.products.push(Product);
        storage.products.push(Product);
        storage.components.push(Component);
        storage.components.push(Component);
        storage.components.push(Component);
        println!("Products: {:?}", storage.products);
        println!("Components: {:?}", storage.components);
    }
}