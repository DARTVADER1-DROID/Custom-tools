use thiserror::Error;
use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum ParkingSettingsError {
    #[error("Hourly rate must be greater than zero.")]
    InvalidHourlyRate,
    #[error("Grace period cannot be negative.")]
    InvalidGracePeriod,
    #[error("Parking settings could not be saved or loaded.")]
    RepositoryFailure(#[source] RepositoryError),
}
