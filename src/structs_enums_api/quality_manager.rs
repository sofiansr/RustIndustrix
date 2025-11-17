#[derive(Debug, Clone)]
pub struct QualityManager {
    pub is_busy: bool,
    pub busy_for: usize,
}