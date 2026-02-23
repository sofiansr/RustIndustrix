use std::{cell::RefCell, fmt, rc::Rc, sync::RwLock};
use crate::structs_enums_api::worker::*;
use std::sync::Arc;



//#[derive(Debug, Clone)]
#[derive(Debug)]
pub struct Building {
    pub category: BuildingCategory,
    pub is_furnished: bool,
    pub workers: Vec<Arc<RwLock<Worker>>>, // smart pointers
    pub space_per_worker: usize,
    pub material_per_worker: usize,
    pub mensual_space_cost: usize, // ?
    pub mensual_cost: usize,
    pub one_shot_cost: usize,
    pub affected: RwLock<bool>
}

#[derive(Debug, Clone)]
pub enum BuildingCategory {
    // OpenSpace, an open space is included in a office
    Office,
    Workshop,
    Storage(Option<Arc<RwLock<Storage>>>),
}

#[derive(Debug, Clone)]
pub struct Storage{
    pub storage_left: usize,    // total storage = 1*nb_composant+2*nb_products <=100
    pub products: usize,
    pub components: usize,
    pub is_assigned: bool,
}



// Building CONSTS ------------------------------------------------------
// MAXIMUM WORKERS/SPACE (per Building)
pub const _WORKSHOP_MAXIMUM_WORKERS: usize = 4;
pub const _OFFICE_MAXIMUM_WORKERS: usize = 4;
pub const _OPENSPACE_MAXIMUM_WORKERS: usize = 20;
pub const STORAGE_MAXIMUM_SPACE: usize = 100;
pub const OFFICE_SPACE_PER_WORKER: usize = 30;
pub const OPENSPACE_SPACE_PER_WORKER: usize = 10;
pub const WORKSHOP_SPACE_PER_WORKER: usize = 50;
pub const OFFICE_MATERIAL_PER_WORKER: usize = 50;
pub const OPENSPACE_MATERIAL_PER_WORKER: usize = 30;
pub const WORKSHOP_MATERIAL_PER_WORKER: usize = 200;

// MENSUAL COST (Building)
pub const WORKSHOP_MENSUAL_COST: usize = 200;
pub const OFFICE_MENSUAL_COST: usize = 320;
pub const STORAGE_MENSUAL_COST: usize = 200;

// ONE SHOT COST (Building)
pub const WORKSHOP_ONESHOT_COST: usize = 800;
pub const OFFICE_ONESHOT_COST: usize = 800;
pub const STORAGE_ONESHOT_COST: usize = 100;



// API ------------------------------------------------------
impl Building{
    pub fn new(category: BuildingCategory, is_furnished: bool, workers : Vec<Arc<RwLock<Worker>>>, space_per_worker: usize, material_per_worker: usize, mensual_space_cost: usize, mensual_cost: usize, one_shot_cost: usize) -> Building{
        match category{
            // if user wants a new storage building
            BuildingCategory::Storage(storage) => {
                Building {
                    // if an existing storage is provided, use it, otherwise create it :
                    category: match storage {
                        Some(storage) => {
                            BuildingCategory::Storage(Some(storage))
                        },
                        None => {
                            BuildingCategory::Storage(Some(Arc::new(RwLock::new(Storage{
                                storage_left:STORAGE_MAXIMUM_SPACE,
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
                    affected: RwLock::new(false)
                }
            }
            // if he wants a office, etc... :
            _ =>{
                Building{
                    category,
                    is_furnished,
                    workers,
                    space_per_worker,
                    material_per_worker,
                    mensual_space_cost,
                    mensual_cost,
                    one_shot_cost,
                    affected: RwLock::new(false)
                }
            }
        }
    }
    fn _show(&self) {
        println!("{}", &self);
    }
}



// Display ------------------------------------------------------
impl fmt::Display for Building {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = writeln!(f, "This building is a {}, with the following employees inside:", self.category);
        for element in &self.workers{
            let _ = write!(f, "{}, ", element.read().unwrap());
        }
        write!(f, "\nFurnished:{}, {} space per employee, {} materials per employee, costs {} spaces per month, costs {} euros per month, 
            and cost {} euros when furnished",
            self.is_furnished, self.space_per_worker, self.material_per_worker, self.mensual_space_cost, self.mensual_cost, self.one_shot_cost)
    }
}

impl fmt::Display for BuildingCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildingCategory::Office => write!(f, "Office"),
            BuildingCategory::Workshop => write!(f, "Workshop"),
            BuildingCategory::Storage(_) => write!(f, "Storage"),
        }
    }
}

impl fmt::Display for Storage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Remaining space: {}, number of components: {}, number of products: {}", self.storage_left, self.components, self.products)
    }
}