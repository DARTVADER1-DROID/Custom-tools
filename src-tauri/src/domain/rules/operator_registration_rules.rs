use crate::errors::registration_error::RegistrationError;

/// Trims and normalizes an ASCII username to lowercase.
pub fn normalize_username(
    username: &str,
) -> Result<String, RegistrationError> {
    let username = username.trim();

    if username.is_empty() {
        return Err(RegistrationError::EmptyUsername);
    }

    let length = username.chars().count();
    if !(3..=30).contains(&length) {
        return Err(RegistrationError::InvalidUsernameLength);
    }

    if !username.chars().all(|character| {
        character.is_ascii_alphanumeric()
            || character == '_'
            || character == '-'
    }) {
        return Err(RegistrationError::InvalidUsernameCharacters);
    }

    Ok(username.to_ascii_lowercase())
}

/// Applies the initial password length policy.
pub fn validate_password(
    password: &str,
) -> Result<(), RegistrationError> {
    if password.is_empty() {
        return Err(RegistrationError::EmptyPassword);
    }

    let length = password.chars().count();
    if length < 12 {
        return Err(RegistrationError::WeakPassword);
    }

    if length > 128 {
        return Err(RegistrationError::PasswordTooLong);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_username() {
        assert_eq!(normalize_username("  Balaji_01 ").unwrap(), "balaji_01");
    }

    #[test]
    fn rejects_empty_username() {
        assert!(matches!(
            normalize_username("   "),
            Err(RegistrationError::EmptyUsername)
        ));
    }

    #[test]
    fn rejects_username_outside_length_range() {
        assert!(matches!(
            normalize_username("ab"),
            Err(RegistrationError::InvalidUsernameLength)
        ));
    }

    #[test]
    fn rejects_unsupported_username_characters() {
        assert!(matches!(
            normalize_username("user@123"),
            Err(RegistrationError::InvalidUsernameCharacters)
        ));
    }

    #[test]
    fn accepts_valid_password() {
        assert!(validate_password("MyStrongPassword123").is_ok());
    }

    #[test]
    fn rejects_short_password() {
        assert!(matches!(
            validate_password("short"),
            Err(RegistrationError::WeakPassword)
        ));
    }

    #[test]
    fn rejects_password_over_limit() {
        let password = "a".repeat(129);
        assert!(matches!(
            validate_password(&password),
            Err(RegistrationError::PasswordTooLong)
        ));
    }
}
