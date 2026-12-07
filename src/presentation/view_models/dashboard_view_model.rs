#[derive(Debug, Clone, Copy)]
pub struct DashboardViewModel {
    pub active_projects: i32,
    pub pending_tasks: i32,
    pub completed_tasks: i32,
}

impl Default for DashboardViewModel {
    fn default() -> Self {
        Self {
            active_projects: 12,
            pending_tasks: 5,
            completed_tasks: 38,
        }
    }
}
