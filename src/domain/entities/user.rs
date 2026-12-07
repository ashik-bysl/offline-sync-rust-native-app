#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: u64,
    pub display_name: String,
    pub email: String,
    pub notifications_enabled: bool,
}
