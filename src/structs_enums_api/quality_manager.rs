#[derive(Debug, Clone)]
pub struct QualityManager {
    pub status: QualityManagerStatus,
    pub busy_for: usize,
}

#[derive(Debug, Clone)]
pub enum QualityManagerStatus{
    Free,
    // ...
}