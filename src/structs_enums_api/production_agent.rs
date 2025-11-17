#[derive(Debug, Clone)]
pub struct ProductionAgent {
    pub is_busy: bool,
    pub busy_for: usize,
}



// ProductionAgent CONSTS ------------------------------------------------------
pub const PRODUCTION_AGENT_COMPONENTS_NEEDED: usize = 6;



// API ------------------------------------------------------
impl ProductionAgent {
    pub fn produce(&self, components: usize) -> Result<usize, String> {
        if components != PRODUCTION_AGENT_COMPONENTS_NEEDED {
            return Err("too much or not enough components".to_string());
        }
        Ok(1)
    }
}