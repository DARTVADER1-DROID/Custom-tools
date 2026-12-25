use thiserror::Error;

#[derive(Debug, Error)]
pub enum PasswordError {
    #[error("Argon2 configuration is invalid.")]
    ConfigurationFailure(#[source] argon2::Error),
    #[error("Password hashing operation failed.")]
    HashingFailure(#[source] password_hash::Error),
}
