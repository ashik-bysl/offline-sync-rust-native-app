use crate::domain::entities::user::User;

#[derive(Debug, Clone)]
pub struct ProfileViewModel {
    pub display_name: String,
    pub email: String,
    pub notifications_enabled: bool,
}

impl From<User> for ProfileViewModel {
    fn from(user: User) -> Self {
        Self {
            display_name: user.display_name,
            email: user.email,
            notifications_enabled: user.notifications_enabled,
        }
    }
}
