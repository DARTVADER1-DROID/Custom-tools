use thiserror::Error;
use crate::errors::{
    password_error::PasswordError,
    repository_error::RepositoryError,
};

#[derive(Debug, Error)]
pub enum RegistrationError {
    #[error("Username cannot be empty.")]
    EmptyUsername,
    #[error("Username must contain between 3 and 30 characters.")]
    InvalidUsernameLength,
    #[error("Username may contain only letters, numbers, underscores and hyphens.")]
    InvalidUsernameCharacters,
    #[error("Password cannot be empty.")]
    EmptyPassword,
    #[error("Password must contain at least 12 characters.")]
    WeakPassword,
    #[error("Password must not exceed 128 characters.")]
    PasswordTooLong,
    #[error("This username is already registered.")]
    UsernameAlreadyExists,
    #[error("Password hashing failed.")]
    PasswordHashFailure(#[source] PasswordError),
    #[error("Registration could not be completed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl RegistrationError {
    /// Safe message intended for the presentation layer.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::EmptyUsername => "Username cannot be empty.",
            Self::InvalidUsernameLength =>
                "Username must contain between 3 and 30 characters.",
            Self::InvalidUsernameCharacters =>
                "Username contains unsupported characters.",
            Self::EmptyPassword => "Password cannot be empty.",
            Self::WeakPassword =>
                "Password must contain at least 12 characters.",
            Self::PasswordTooLong =>
                "Password must not exceed 128 characters.",
            Self::UsernameAlreadyExists =>
                "This username is already registered.",
            Self::PasswordHashFailure(_) | Self::RepositoryFailure(_) =>
                "Registration could not be completed. Please try again.",
        }
    }
}
