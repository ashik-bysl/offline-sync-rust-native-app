use crate::domain::entities::{
    domain_error::DomainError,
    user::User,
};

/// Domain-owned persistence contract. Infrastructure supplies the implementation.
pub trait UserRepository {
    fn current_user(&self) -> Option<User>;

    fn update_current_user(
        &self,
        display_name: String,
        notifications_enabled: bool,
    ) -> Result<User, DomainError>;
}
