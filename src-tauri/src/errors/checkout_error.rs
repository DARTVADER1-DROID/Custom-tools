use thiserror::Error;
use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum CheckoutError {
    #[error("Vehicle registration number is invalid.")]
    InvalidRegistrationNumber,
    #[error("An authenticated operator is required.")]
    UnauthenticatedOperator,
    #[error("No active parking session was found for this vehicle.")]
    SessionNotFound,
    #[error("The stored parking tariff is invalid.")]
    InvalidTariffSnapshot,
    #[error("Exit time is earlier than entry time.")]
    InvalidTimeRange,
    #[error("The calculated parking amount exceeds the supported range.")]
    AmountOverflow,
    #[error("Checkout could not be completed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl CheckoutError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::InvalidRegistrationNumber => "Enter a valid vehicle registration number.",
            Self::UnauthenticatedOperator => "Sign in before checking out a vehicle.",
            Self::SessionNotFound => "No active parking session was found for this vehicle.",
            Self::InvalidTariffSnapshot => "The parking session contains invalid tariff information. Contact support.",
            Self::InvalidTimeRange => "The recorded entry time is invalid. Checkout was not changed.",
            Self::AmountOverflow => "The parking amount is outside the supported range.",
            Self::RepositoryFailure(_) => "Checkout could not be completed. Please try again.",
        }
    }
}
