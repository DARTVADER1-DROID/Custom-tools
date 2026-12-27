use thiserror::Error;

use crate::errors::{
    password_error::PasswordError,
    repository_error::RepositoryError,
};

#[derive(Debug, Error)]
pub enum LoginError {
    #[error("Invalid username or password.")]
    InvalidCredentials,

    #[error("Login repository operation failed.")]
    RepositoryFailure(#[source] RepositoryError),

    #[error("Password verification could not be completed.")]
    PasswordVerificationFailure(#[source] PasswordError),
}

impl LoginError {
    /// Safe message intended for the presentation layer.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::InvalidCredentials =>
                "Invalid username or password.",
            Self::RepositoryFailure(_)
            | Self::PasswordVerificationFailure(_) =>
                "Login could not be completed. Please try again.",
        }
    }
}
