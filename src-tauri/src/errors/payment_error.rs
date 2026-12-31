use thiserror::Error;

use crate::errors::repository_error::RepositoryError;

#[derive(Debug, Error)]
pub enum PaymentError {
    #[error("Invalid parking session ID.")]
    InvalidSessionId,
    #[error("Invalid payment amount.")]
    InvalidAmount,
    #[error("Invalid transaction reference.")]
    InvalidTransactionReference,
    #[error("Invalid payment details.")]
    InvalidPaymentDetails,
    #[error("An authenticated operator is required.")]
    UnauthenticatedOperator,
    #[error("Parking session does not exist.")]
    SessionNotFound,
    #[error("Parking session is not awaiting payment.")]
    SessionNotAwaitingPayment,
    #[error("Payment has already been recorded.")]
    PaymentAlreadyRecorded,
    #[error("Payment amount does not match the parking fee.")]
    PaymentAmountMismatch,
    #[error("This UPI transaction reference has already been used.")]
    DuplicateTransactionReference,
    #[error("System time could not be obtained.")]
    ClockFailure,
    #[error("Payment confirmation failed.")]
    RepositoryFailure(#[source] RepositoryError),
}

impl PaymentError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::InvalidSessionId => "Invalid parking session.",
            Self::InvalidAmount => "Invalid payment amount.",
            Self::InvalidTransactionReference =>
                "Enter a valid UPI transaction reference.",
            Self::InvalidPaymentDetails =>
                "The payment details are inconsistent.",
            Self::UnauthenticatedOperator =>
                "Sign in before confirming payment.",
            Self::SessionNotFound =>
                "Parking session could not be found.",
            Self::SessionNotAwaitingPayment =>
                "This parking session is not awaiting payment.",
            Self::PaymentAlreadyRecorded =>
                "Payment has already been confirmed.",
            Self::PaymentAmountMismatch =>
                "The entered amount does not match the parking fee.",
            Self::DuplicateTransactionReference =>
                "This transaction reference has already been used.",
            Self::ClockFailure =>
                "Unable to record the payment verification time.",
            Self::RepositoryFailure(_) =>
                "Payment confirmation failed. Please try again.",
        }
    }
}
