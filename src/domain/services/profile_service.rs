use std::rc::Rc;

use crate::domain::{
    entities::{domain_error::DomainError, user::User},
    repositories::user_repository::UserRepository,
};

#[derive(Clone)]
pub struct ProfileService {
    users: Rc<dyn UserRepository>,
}

impl ProfileService {
    pub fn new(users: Rc<dyn UserRepository>) -> Self {
        Self { users }
    }

    pub fn current_profile(&self) -> Option<User> {
        self.users.current_user()
    }

    pub fn update_profile(
        &self,
        display_name: &str,
        notifications_enabled: bool,
    ) -> Result<User, DomainError> {
        let display_name = display_name.trim();
        if display_name.is_empty() {
            return Err(DomainError::EmptyDisplayName);
        }

        self.users.update_current_user(display_name.to_owned(), notifications_enabled)
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::ProfileService;
    use crate::{
        domain::{
            entities::{domain_error::DomainError, user::User},
            repositories::user_repository::UserRepository,
        },
        infrastructure::persistence::in_memory_user_repository::InMemoryUserRepository,
    };

    fn service() -> ProfileService {
        let user = User {
            id: 7,
            display_name: "Ada Lovelace".to_owned(),
            email: "ada@example.test".to_owned(),
            notifications_enabled: true,
        };
        let repository = Rc::new(InMemoryUserRepository::new(user));
        ProfileService::new(repository)
    }

    #[test]
    fn rejects_blank_display_name() {
        let result = service().update_profile("  ", true);
        assert_eq!(result, Err(DomainError::EmptyDisplayName));
    }

    #[test]
    fn updates_profile_and_trims_name() {
        let service = service();
        let updated = service.update_profile("  Ada  ", false).expect("update should succeed");

        assert_eq!(updated.display_name, "Ada");
        assert!(!updated.notifications_enabled);
        assert_eq!(service.current_profile().expect("user exists").display_name, "Ada");
    }

    // Compile-time contract check: the in-memory adapter implements the domain port.
    #[test]
    fn repository_contract_is_implemented() {
        let repository = InMemoryUserRepository::new(User {
            id: 1,
            display_name: "Test".to_owned(),
            email: "test@example.test".to_owned(),
            notifications_enabled: false,
        });
        let _: &dyn UserRepository = &repository;
    }
}
