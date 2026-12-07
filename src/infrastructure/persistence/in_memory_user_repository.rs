use std::cell::RefCell;

use crate::domain::{
    entities::{domain_error::DomainError, user::User},
    repositories::user_repository::UserRepository,
};

/// Demo adapter. Replace this with a SQLite/PostgreSQL implementation in production.
pub struct InMemoryUserRepository {
    current_user: RefCell<User>,
}

impl InMemoryUserRepository {
    pub fn new(user: User) -> Self {
        Self {
            current_user: RefCell::new(user),
        }
    }
}

impl UserRepository for InMemoryUserRepository {
    fn current_user(&self) -> Option<User> {
        Some(self.current_user.borrow().clone())
    }

    fn update_current_user(
        &self,
        display_name: String,
        notifications_enabled: bool,
    ) -> Result<User, DomainError> {
        let mut user = self.current_user.borrow_mut();
        user.display_name = display_name;
        user.notifications_enabled = notifications_enabled;
        Ok(user.clone())
    }
}
