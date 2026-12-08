use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    EmptyDisplayName,
    BlankIdentifier,
    MissingPassword,
}

impl Display for DomainError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyDisplayName => formatter.write_str("Display name cannot be empty"),
            Self::BlankIdentifier => formatter.write_str("Username or email cannot be empty"),
            Self::MissingPassword => formatter.write_str("Password cannot be empty"),
        }
    }
}

impl std::error::Error for DomainError {}
