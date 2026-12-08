use crate::domain::entities::domain_error::DomainError;

/// Demo check only: no credentials are verified against any account store.
pub fn validate_sign_in(identifier: &str, password: &str) -> Result<(), DomainError> {
    if identifier.trim().is_empty() {
        return Err(DomainError::BlankIdentifier);
    }
    // Not trimmed: spaces are valid password characters.
    if password.is_empty() {
        return Err(DomainError::MissingPassword);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_sign_in;
    use crate::domain::entities::domain_error::DomainError;

    #[test]
    fn rejects_blank_identifier() {
        let result = validate_sign_in("  ", "secret");
        assert_eq!(result, Err(DomainError::BlankIdentifier));
    }

    #[test]
    fn rejects_empty_password() {
        let result = validate_sign_in("ada", "");
        assert_eq!(result, Err(DomainError::MissingPassword));
    }

    #[test]
    fn accepts_filled_fields() {
        assert_eq!(validate_sign_in("ada", "secret"), Ok(()));
    }
}
