use thiserror::Error;

use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum FacilityAvailabilityError {
    #[error("The requested floor does not exist.")]
    FloorNotFound,
    #[error("The requested slot does not exist.")]
    SlotNotFound,
    #[error("A floor containing occupied slots cannot be made unavailable.")]
    FloorHasOccupiedSlots,
    #[error("An occupied slot cannot be made unavailable.")]
    SlotIsOccupied,
    #[error("An authenticated operator is required.")]
    InvalidOperator,
    #[error("The facility availability operation could not be completed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl From<RepositoryError> for FacilityAvailabilityError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::FloorNotFound => Self::FloorNotFound,
            RepositoryError::SlotNotFound => Self::SlotNotFound,
            RepositoryError::FloorHasOccupiedSlots => Self::FloorHasOccupiedSlots,
            RepositoryError::SlotIsOccupied => Self::SlotIsOccupied,
            other => Self::RepositoryFailure(other),
        }
    }
}
