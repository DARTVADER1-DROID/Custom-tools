use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionError {
    #[error("An operator is already authenticated.")]
    AlreadyAuthenticated,
    #[error("No operator is currently authenticated.")]
    NotAuthenticated,
    #[error("The application session state could not be accessed.")]
    LockFailure,
}
