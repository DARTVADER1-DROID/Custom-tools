use thiserror::Error;

use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum FloorManagementError {
    #[error("Floor ID must be positive.")]
    InvalidFloorId,
    #[error("Floor name cannot be empty.")]
    EmptyFloorName,
    #[error("Floor number cannot be negative.")]
    InvalidFloorNumber,
    #[error("The requested floor does not exist.")]
    FloorNotFound,
    #[error("A floor with this name already exists.")]
    DuplicateFloorName,
    #[error("A floor with this number already exists.")]
    DuplicateFloorNumber,
    #[error("A floor containing parking slots cannot be deleted.")]
    FloorContainsSlots,
    #[error("Floor management operation could not be completed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl From<RepositoryError> for FloorManagementError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::FloorNotFound => Self::FloorNotFound,
            RepositoryError::DuplicateFloorName => Self::DuplicateFloorName,
            RepositoryError::DuplicateFloorNumber => Self::DuplicateFloorNumber,
            RepositoryError::FloorContainsSlots => Self::FloorContainsSlots,
            other => Self::RepositoryFailure(other),
        }
    }
}
