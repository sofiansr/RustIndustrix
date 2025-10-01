struct ServiceDirector{
    services: Vec<JobService>,
}
struct TeamManager{
    services: Vec<JobService>,
    under_team: Vec<WorkerEnum>
}
struct PurchasingManager;
struct LogisticsAgent;
struct ProductionAgent;
struct QualityManager;
struct HumanResources;
struct OfficeManager;
struct Commercial;
struct MarketingManager;

struct Worker{
    job: WorkerEnum,
    id: u32,
    salary: f32,
}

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

enum OfficeType{
    OpenSpace,
    Office,
    Workshop,
    //Storage,
    Storage(Option<Storage>),
}

struct Product;
struct Component;

// composants vs produit par rapport à la place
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

struct Supplier{
    quantity_available: u32,
}

impl Worker{
    fn new(id:u32, salary:f32, metier: WorkerEnum) -> Worker{
        Worker{
            id,
            salary,
            job: metier,
        }
    }
}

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
            OfficeType::Storage(_) => {
                Office{
                    office: OfficeType::Storage(Some(Storage{
                        storage_left:100,
                        agent: LogisticsAgent,
                        products:Vec::new(),
                        components:Vec::new(),
                    })),
                    workers,
                    space_per_worker,
                    material_per_worker,
                    mensual_space_cost,
                    mensual_cost,
                    one_shot_cost,
                }
            }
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

fn main(){
    /*
    let office = OfficeType::OpenSpace;
    let mut entrepot = Office::new(office, vec![], 1, 2, 3, 4, 7);

    let office = OfficeType::Storage(None);

    let mut entrepot = Office::new(office, vec![], 1, 2, 3, 4, 7);
    println!("aaa");*/

    let mut patate = Office::new(OfficeType::Storage(None), Vec::new(),12,12,12,12,12);
    
}