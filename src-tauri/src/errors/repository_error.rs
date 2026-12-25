use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database operation failed.")]
    DatabaseFailure(#[source] rusqlite::Error),
    #[error("Username already exists.")]
    DuplicateUsername,
}
