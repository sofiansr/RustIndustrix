use crate::structs_enums_api::building::*;



#[derive(Debug, Clone)]
pub struct OfficeManager {
    pub is_busy: bool,
    pub busy_for: usize,
}



// API ------------------------------------------------------
impl OfficeManager{
    pub fn rent(&self, office_type : BuildingCategory, money: &mut isize) -> Result<Building, String>{
        match office_type{
            BuildingCategory::Office => {
                if *money < 320 + 800 {
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(
                    office_type,
                    false,
                    Vec::new(),
                    20 * 10 + 4 * 30,
                    20 * 30 + 4 * 50,
                    20 * 10 + 4 * 30,
                    320,
                    800,
                ))
                // 20 spots*10 spaces (openspace) + 4 spots*30 spaces (closed office)
                // 20 spots*30 material (openspace) + 4 spots*50 material (closed office)
                // mensual_space_cost <=> space_per_worker (obviously)
            }
            BuildingCategory::Workshop => {
                if *money < 200 + 800 {
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(
                    office_type,
                    false,
                    Vec::new(),
                    4 * 50,
                    4 * 200,
                    4 * 50,
                    200,
                    800,
                ))
            }
            BuildingCategory::Storage(_) => {
                if *money < 200 + 100 {
                    return Err("Not enough money".to_string());
                }
                Ok(Building::new(
                    office_type,
                    false,
                    Vec::new(),
                    200,
                    100,
                    200,
                    200,
                    100,
                ))
            }
        }
    }
    pub fn furnish(&self, building: &mut Building, money: isize) -> Result<(), String> {
        // todo!()
        if money < building.one_shot_cost as isize {
            return Err("Not enough money".to_string());
        }
        building.is_furnished = true;
        Ok(())
    }
}