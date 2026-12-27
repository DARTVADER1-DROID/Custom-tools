use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database operation failed.")]
    DatabaseFailure(#[source] rusqlite::Error),
    #[error("Username already exists.")]
    DuplicateUsername,
    #[error("The vehicle already has an active parking session.")]
    VehicleAlreadyParked,
    #[error("The requested slot does not exist.")]
    SlotNotFound,
    #[error("The requested slot is not available.")]
    SlotUnavailable,
    #[error("The requested slot is incompatible with the vehicle.")]
    IncompatibleVehicleType,
    #[error("The vehicle type does not match its existing vehicle record.")]
    VehicleTypeMismatch,
    #[error("The requested slot belongs to an inactive floor.")]
    InactiveFloor,
    #[error("The parking tariff is not configured.")]
    TariffNotConfigured,
}
