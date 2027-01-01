use thiserror::Error;

#[derive(Debug, Error)]
pub enum PasswordError {
    #[error("Argon2 configuration is invalid: {0}")]
    ConfigurationFailure(argon2::Error),

    #[error("Password hashing operation failed: {0}")]
    HashingFailure(password_hash::Error),

    #[error("Password verification operation failed: {0}")]
    VerificationFailure(password_hash::Error),
}
