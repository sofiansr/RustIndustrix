#[derive(Debug, Clone)]
pub struct MarketingManager{
    pub status: MarketingManagerStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub enum MarketingManagerStatus{
    Free,
    // ...
}