use crate::structs_enums_api::building::*;
use crate::structs_enums_api::company::AffectableResource;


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
    pub fn rent(&self, office_type : BuildingCategory, money: &mut AffectableResource<usize>) -> Result<Building, String>{
        match office_type{
            BuildingCategory::Office => {
                if !money.affect(OFFICE_MENSUAL_COST) {
                    return Err("Not enough money".to_string());
                }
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
                if !money.affect(WORKSHOP_MENSUAL_COST) {
                    return Err("Not enough money".to_string());
                }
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
                if !money.affect(STORAGE_MENSUAL_COST) {
                    return Err("Not enough money".to_string());
                }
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

    pub fn furnish(&self, building: &mut Building, money: &mut AffectableResource<usize>) -> Result<(), String> {
        if !money.affect(building.one_shot_cost) {
            return Err("Not enough money".to_string());
        }
        building.is_furnished = true;
        Ok(())
    }
}