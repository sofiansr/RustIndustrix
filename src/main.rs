#[derive(Debug)]
struct Worker{
    job: Job,
    id: u32,
    salary: f32, 
    // office
}

#[derive(Debug)]
struct Job{
    job_type: JobType,
    job_service: JobService,
    job_category: JobCategory,
}

// 1 directeur de service pour 1 service = 3
// 1 manager par jobtype

#[derive(Debug)]
enum JobType{
    ServiceDirector(Vec<JobService>), // liste des services du directeur
    TeamManager(Vec<JobType>, Vec<JobService>),        // liste des jobs managé et services du manager
    PurchasingManager,
    LogisticsAgent,
    ProductionAgent,
    QualityManager,
    HumanResources,
    OfficeManager,
    SalesMan,
    MarketingManager,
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

// constantes

struct Office{
    office: OfficeType,
    workers: u32,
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
    Storage(Storage),
}

/*
enum MaterialType{ // ? éléments abstrait
    Product,
    Component,
}*/


struct Product;
struct Component;


// ils necessitent tous le meme composant pour etre fabriqué
// meme prix pour tout le monde

// composants vs produit par rapport à la place
struct Storage{
    storage_left: u32,
    agent: Worker,      // &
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

struct Resources{
    money: u64,
    monthly_costs : i64,
    offices: Vec<Office>,
    // materials: MaterialType, // ?
    //storage: Vec<Storage>,
    profiles: Vec<JobType>,     // for HR
    workers: Vec<Worker>,
    customers: Vec<Customer>,
    // orders: Vec<Order>
    suppliers: Vec<Supplier>,
    months_passed: u32,
}
// supplier -> order -> customer ->
// smart pointer


// API ------------------------
impl Worker{
    fn new(id:u32, salary:f32, metier: JobType, service: JobService, categorie: JobCategory) -> Worker{
        Worker{
            id,
            salary,
            job: Job {
                job_type: metier,
                job_service: service,
                job_category: categorie,
            }
        }
    }
    // directors and managers can lead many services/jobs
    // add_service : directeurs uniquement
    fn add_service(&mut self, service: JobService){
        match &mut self.job.job_type {
            JobType::ServiceDirector(vec) => {
                vec.push(service);
            }
            JobType::TeamManager(vec1, vec2, ) => {
                vec2.push(service);
            }
            _ => {
                //self.job.job_type = JobType::ServiceDirector(vec![service]);
                // on créé la liste
            }
        }
        /*
        let empty = match &self.job.job_type{
            JobType::ServiceDirector(vec) => vec.is_empty(),
            JobType::TeamManager(vec) => vec.is_empty(),
            _ => false,
        };
        match empty{
            true => 
        }
        */
        /*
        match &mut self.job.job_type {
            JobType::ServiceDirector(vec) => vec.push(service),
            _ => {},
        }
        */
        /*
        if empty{
            self.job.job_type.JobType::ServiceDirector::Vec::new();
        }
        self.job.JobService.push(service);
        */
        /*
        if self.job.job_service.is_empty();{

        }
        */
        // self.job.job_type::JobService::Vec::new();
        // self.job.JobService.push(service);
    }
    // add_jobs : managers uniquement
    fn add_jobs(&mut self, metier: JobType){
        match &mut self.job.job_type {
            JobType::TeamManager(vec1, vec2) => {
                vec1.push(metier);
            }
            _ => {
                //self.job.job_type = JobType::TeamManager(vec![metier], ???);
            }
        }
        /*
        self.job.job_type = Vec::new();
        self.job.job_type.push(metier);
        */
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
    // useless
    fn new_customer_and_order(id:u32, quantity: u32, start_time: u32, deadline: u32, price: u32) -> Customer{
        let mut orders = Vec::new();
        orders.push(Order{
                quantity,
                start_time,
                deadline,
                price,
        });
        Customer{
            id,
            orders,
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

struct Commercial {
    
}
enum Oui{
    Commercials(Vec<JobType>),
}

fn main() {

    let a: Worker = Worker{
        job: Job {
            job_type: JobType::PurchasingManager,
            job_service: JobService::Commercial,
            job_category: JobCategory::Director,
        },
        id: 53,
        salary: 200.0,
    };
    println!("{:?}", a.job.job_service);
    
    // test création employé
    let mut tmp:Vec<JobService> = Vec::new();
    tmp.push(JobService::Versatile);
    tmp.push(JobService::Operations);
    tmp.push(JobService::General);
    let b = Worker::new(1, 156.0, JobType::ServiceDirector(tmp), JobService::Operations, JobCategory::Technician);
    println!("{:?}", b);
    let mut employe1 = Worker::new(1,1200.0,JobType::ProductionAgent, JobService::Operations, JobCategory::Technician);
    println!("{:?}", employe1);

    println!("---------------------");
    // test ajout d'un service/équipe par fonction pour directeur/manager
    let mut c = Worker::new(666, 156.0, JobType::ServiceDirector(Vec::new()), JobService::Operations, JobCategory::Director);
    c.add_service(JobService::General);
    println!("{:?}", c);
    let mut d = Worker::new(999, 156.0, JobType::TeamManager(Vec::new(), Vec::new()), JobService::Operations, JobCategory::Executive);
    println!("{:?}", d);
    d.add_jobs(JobType::QualityManager);
    d.add_service(JobService::Commercial);
    println!("{:?}", d);


    println!("---------------------");
    // test création client et/ou commande, nouvelle commande d'un client existant
    let mut client1 = Customer::new(1, Vec::new());
    println!("{}", client1.id);
    let mut client2 = Customer::new_customer_and_order(5, 34, 0, 50, 9999);
    println!("{:?}", client2.orders);
    client2.new_order(123, 456, 789, 0);
    println!("{:?}", client2.orders);
    
}