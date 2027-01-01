use crate::errors::password_error::PasswordError;

/// Abstraction for a password hashing implementation.
pub trait PasswordHasher {
    fn hash(
        &self,
        password: &str,
    ) -> Result<String, PasswordError>;
}
