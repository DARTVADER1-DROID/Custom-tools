use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database operation failed.")]
    DatabaseFailure(#[source] rusqlite::Error),
    #[error("Username already exists.")]
    DuplicateUsername,
    #[error("The vehicle already has an active parking session.")]
    VehicleAlreadyParked,
    #[error("The requested floor does not exist.")]
    FloorNotFound,
    #[error("The requested slot does not exist.")]
    SlotNotFound,
    #[error("A floor with this name already exists.")]
    DuplicateFloorName,
    #[error("A floor with this number already exists.")]
    DuplicateFloorNumber,
    #[error("A floor containing parking slots cannot be deleted.")]
    FloorContainsSlots,
    #[error("That slot number is already used on the selected floor.")]
    DuplicateSlotNumber,
    #[error("An occupied slot cannot be modified or deleted.")]
    SlotOccupied,
    #[error("The requested slot is not available.")]
    SlotUnavailable,
    #[error("A floor containing occupied slots cannot be made unavailable.")]
    FloorHasOccupiedSlots,
    #[error("An occupied slot cannot be made unavailable.")]
    SlotIsOccupied,
    #[error("The requested slot is incompatible with the vehicle.")]
    IncompatibleVehicleType,
    #[error("The vehicle type does not match its existing vehicle record.")]
    VehicleTypeMismatch,
    #[error("The requested slot belongs to an inactive floor.")]
    InactiveFloor,
    #[error("The parking tariff is not configured.")]
    TariffNotConfigured,
    #[error("Parking session does not exist.")]
    SessionNotFound,
    #[error("Parking session is not awaiting payment.")]
    SessionNotAwaitingPayment,
    #[error("Payment has already been recorded.")]
    PaymentAlreadyRecorded,
    #[error("Payment amount does not match the parking fee.")]
    PaymentAmountMismatch,
    #[error("UPI transaction reference has already been used.")]
    DuplicateTransactionReference,
    #[error("Parking session is no longer active.")]
    SessionNotActive,
    #[error("Checkout timestamp is invalid.")]
    InvalidCheckoutTime,
    #[error("The stored checkout tariff is invalid.")]
    InvalidCheckoutTariff,
    #[error("Checkout amount exceeds the supported range.")]
    CheckoutAmountOverflow,
}
