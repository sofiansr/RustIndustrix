use crate::structs_enums_api::building::*;



#[derive(Debug, Clone)]
pub struct OfficeManager {
    pub status: OfficeManagerStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub enum OfficeManagerStatus{
    Free,
    RentOffice(BuildingCategory),
    FurnishOffice(BuildingCategory),
}



// API ------------------------------------------------------
impl OfficeManager{
    pub fn rent(&self, office_type : BuildingCategory, money: &mut isize) -> Result<Building, String>{
        match office_type{
            BuildingCategory::Office => {
                if *money < OFFICE_MENSUAL_COST as isize {
                    return Err("Not enough money".to_string());
                }
                *money -= OFFICE_MENSUAL_COST as isize;
                Ok(Building::new(
                    BuildingCategory::Office,
                    false,
                    Vec::new(),
                    20 * OPENSPACE_SPACE_PER_WORKER + 4 * OFFICE_SPACE_PER_WORKER,
                    20 * OPENSPACE_MATERIAL_PER_WORKER + 4 * OFFICE_MATERIAL_PER_WORKER,
                    20 * 10 + 4 * 30,
                    OFFICE_MENSUAL_COST,
                    OFFICE_ONESHOT_COST,
                ))
                // 20 spots*10 spaces (openspace) + 4 spots*30 spaces (closed office)
                // 20 spots*30 material (openspace) + 4 spots*50 material (closed office)
                // mensual_space_cost <=> space_per_worker (obviously)
            }
            BuildingCategory::Workshop => {
                if *money < WORKSHOP_MENSUAL_COST as isize {
                    return Err("Not enough money".to_string());
                }
                *money -= WORKSHOP_MENSUAL_COST as isize;
                Ok(Building::new(
                    BuildingCategory::Workshop,
                    false,
                    Vec::new(),
                    4 * WORKSHOP_SPACE_PER_WORKER,
                    4 * WORKSHOP_MATERIAL_PER_WORKER,
                    4 * 50,
                    WORKSHOP_MENSUAL_COST,
                    WORKSHOP_ONESHOT_COST,
                ))
            }
            BuildingCategory::Storage(_) => {
                if *money < STORAGE_MENSUAL_COST as isize {
                    return Err("Not enough money".to_string());
                }
                *money -= STORAGE_MENSUAL_COST as isize;
                Ok(Building::new(
                    BuildingCategory::Storage(None),
                    false,
                    Vec::new(),
                    200,
                    100,
                    200,
                    STORAGE_MENSUAL_COST,
                    STORAGE_ONESHOT_COST,
                ))
            }
        }
    }
    pub fn furnish(&self, building: &mut Building, money: &mut isize) -> Result<(), String> {
        // todo!()
        if *money < building.one_shot_cost as isize {
            return Err("Not enough money".to_string());
        }
        building.is_furnished = true;
        *money -= building.one_shot_cost as isize;
        Ok(())
    }
}