use thiserror::Error;

use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum SlotManagementError {
    #[error("Floor ID must be positive.")]
    InvalidFloorId,
    #[error("Slot ID must be positive.")]
    InvalidSlotId,
    #[error("Slot number cannot be empty.")]
    EmptySlotNumber,
    #[error("Vehicle type is invalid.")]
    InvalidVehicleType,
    #[error("The requested floor does not exist.")]
    FloorNotFound,
    #[error("The requested slot does not exist.")]
    SlotNotFound,
    #[error("That slot number is already used on the selected floor.")]
    DuplicateSlotNumber,
    #[error("An occupied slot cannot be modified or deleted.")]
    SlotOccupied,
    #[error("Slot management operation could not be completed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl From<RepositoryError> for SlotManagementError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::FloorNotFound => Self::FloorNotFound,
            RepositoryError::SlotNotFound => Self::SlotNotFound,
            RepositoryError::DuplicateSlotNumber => Self::DuplicateSlotNumber,
            RepositoryError::SlotOccupied => Self::SlotOccupied,
            other => Self::RepositoryFailure(other),
        }
    }
}
