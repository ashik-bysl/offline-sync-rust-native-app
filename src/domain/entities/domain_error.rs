use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    EmptyDisplayName,
}

impl Display for DomainError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyDisplayName => formatter.write_str("Display name cannot be empty"),
        }
    }
}

impl std::error::Error for DomainError {}
