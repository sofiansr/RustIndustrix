#[derive(Debug, Clone)]
pub struct ProductionAgent {
    pub status: ProductionAgentStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProductionAgentStatus{
    Free,
    ProduceProduct
}



// ProductionAgent CONSTS ------------------------------------------------------
pub const PRODUCTION_AGENT_COMPONENTS_NEEDED: usize = 6;



// API ------------------------------------------------------
impl ProductionAgent {
    pub fn produce(&self, components: usize) -> Result<usize, String> {
        if components != PRODUCTION_AGENT_COMPONENTS_NEEDED {
            return Err("Too much or not enough components".to_string());
        }
        Ok(1)
    }
}