use std::{fmt, rc::Rc, cell::RefCell};
use crate::structs_enums_api::worker::*;



#[derive(Debug, Clone)]
pub struct Building{
    pub category: BuildingCategory,
    //storage: Option<Storage>, // 
    pub is_furnished: bool,
    pub workers: Vec<Rc<RefCell<Worker>>>, // smart pointers
    pub space_per_worker: usize,
    pub material_per_worker: usize,
    pub mensual_space_cost: usize, // ?
    pub mensual_cost: usize,
    pub one_shot_cost: usize,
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
    pub storage_left: usize,
    // agent: LogisticsAgent,
    pub products: usize,
    pub components: usize,
    // total storage = 1*nb_composant+2*nb_products <=100
    pub is_assigned: bool,
}



// Building CONSTS ------------------------------------------------------
// MAXIMUM WORKERS/SPACE (per Building)
pub const WORKSHOP_MAXIMUM_WORKERS: usize = 4;
pub const OFFICE_MAXIMUM_WORKERS: usize = 4;
pub const OPENSPACE_MAXIMUM_WORKERS: usize = 20;
pub const STORAGE_MAXIMUM_SPACE: usize = 100;
pub const OFFICE_SPACE_PER_WORKER: usize = 30;
pub const OPENSPACE_SPACE_PER_WORKER: usize = 10;
pub const WORKSHOP_SPACE_PER_WORKER: usize = 50;
pub const OFFICE_MATERIAL_PER_WORKER: usize = 50;
pub const OPENSPACE_MATERIAL_PER_WORKER: usize = 30;
pub const WORKSHOP_MATERIAL_PER_WORKER: usize = 200;

// MENSUAL COST (Building)
pub const WORKSHOP_MENSUAL_COST: isize = 200;
pub const OFFICE_MENSUAL_COST: isize = 320;
pub const STORAGE_MENSUAL_COST: isize = 200;

// ONE SHOT COST (Building)
pub const WORKSHOP_ONESHOT_COST: isize = 800;
pub const OFFICE_ONESHOT_COST: isize = 800;
pub const STORAGE_ONESHOT_COST: isize = 100;



// API ------------------------------------------------------
impl Building{
    pub fn new(category: BuildingCategory, is_furnished: bool, workers : Vec<Rc<RefCell<Worker>>>, space_per_worker: usize, material_per_worker: usize, mensual_space_cost: usize, mensual_cost: usize, one_shot_cost: usize) -> Building{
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



// Display ------------------------------------------------------
impl fmt::Display for Building{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let type_office = match self.category{
            // OfficeType::OpenSpace => "OpenSpace",
            BuildingCategory::Office => "Office",
            BuildingCategory::Workshop => "Workshop",
            BuildingCategory::Storage(_) => "Storage",
        };
        let _ = write!(f, "Ce bâtiment est un {}, avec les employés suivant dedans :\n", type_office);
        for element in &self.workers{
            let _ = write!(f, "{}, ", element.borrow());
        }
        write!(f, "\nAménagé:{}, {} place par employé, {} matériaux par employé, coûte mensuellement {} espaces, coûte mensuellement {} euros, 
            et à couté {} euros lors de son aménagement",
            self.is_furnished, self.space_per_worker, self.material_per_worker, self.mensual_space_cost, self.mensual_cost, self.one_shot_cost)
    }
}

impl fmt::Display for Storage{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Place restantes : {},  nombre de composants : {}, nombre de produits : {}", self.storage_left, self.components, self.products)
    }
}