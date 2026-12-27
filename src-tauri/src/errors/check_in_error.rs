use thiserror::Error;

use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum CheckInError {
    #[error("Registration number cannot be empty or invalid.")]
    InvalidRegistrationNumber,
    #[error("Vehicle type cannot be empty or invalid.")]
    InvalidVehicleType,
    #[error("An authenticated operator is required.")]
    UnauthenticatedOperator,
    #[error("An active parking session already exists for this vehicle.")]
    VehicleAlreadyParked,
    #[error("No compatible parking slots are currently available.")]
    NoAvailableSlots,
    #[error("The selected parking slot does not exist.")]
    SlotNotFound,
    #[error("The selected parking slot is no longer available.")]
    SlotUnavailable,
    #[error("The selected slot does not support this vehicle type.")]
    IncompatibleVehicleType,
    #[error("The vehicle type differs from its existing vehicle record.")]
    VehicleTypeMismatch,
    #[error("The selected slot belongs to an inactive floor.")]
    InactiveFloor,
    #[error("The parking tariff has not been configured.")]
    TariffNotConfigured,
    #[error("The database operation could not be completed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl CheckInError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::InvalidRegistrationNumber => "Enter a valid vehicle registration number.",
            Self::InvalidVehicleType => "Select a valid vehicle type.",
            Self::UnauthenticatedOperator => "Sign in before checking in a vehicle.",
            Self::VehicleAlreadyParked => "This vehicle already has an active parking session.",
            Self::NoAvailableSlots => "No compatible parking slots are currently available.",
            Self::SlotNotFound => "The selected parking slot no longer exists.",
            Self::SlotUnavailable => "The selected parking slot is no longer available. Refresh the slot list.",
            Self::IncompatibleVehicleType => "This slot is not compatible with the vehicle.",
            Self::VehicleTypeMismatch => "The vehicle type does not match its existing vehicle record.",
            Self::InactiveFloor => "The selected slot belongs to an inactive floor.",
            Self::TariffNotConfigured => "The parking tariff has not been configured.",
            Self::RepositoryFailure(_) => "Check-in could not be completed. Please try again.",
        }
    }
}
