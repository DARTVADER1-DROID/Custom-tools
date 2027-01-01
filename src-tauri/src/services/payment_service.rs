use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    domain::rules::payment_rules::validate_payment_request,
    errors::{
        payment_error::PaymentError,
        repository_error::RepositoryError,
    },
    models::{
        operator::Operator,
        payment::{ConfirmPayment, ConfirmPaymentRequest},
        payment_receipt::PaymentReceipt,
    },
    repository::interfaces::payment_repository::PaymentRepository,
};

pub struct PaymentService<R> {
    repository: R,
}

impl<R: PaymentRepository> PaymentService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// Confirms an operator-verified payment and completes the parking session.
    ///
    /// This method records the operator's assertion; it does not independently
    /// verify a UPI transfer with a bank or payment provider.
    pub fn confirm_payment(
        &mut self,
        request: ConfirmPaymentRequest,
        operator: &Operator,
    ) -> Result<PaymentReceipt, PaymentError> {
        let transaction_reference = validate_payment_request(&request)?;

        if operator.user_id <= 0 {
            return Err(PaymentError::UnauthenticatedOperator);
        }

        let verified_at_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| PaymentError::ClockFailure)?
            .as_secs();

        let verified_at_unix = i64::try_from(verified_at_unix)
            .map_err(|_| PaymentError::ClockFailure)?;

        let command = ConfirmPayment {
            session_id: request.session_id,
            amount_paise: request.amount_paise,
            payment_method: request.payment_method,
            transaction_reference,
            operator_id: operator.user_id,
            verified_at_unix,
        };

        self.repository
            .confirm_payment(&command)
            .map_err(map_repository_error)
    }
}

fn map_repository_error(error: RepositoryError) -> PaymentError {
    match error {
        RepositoryError::SessionNotFound => PaymentError::SessionNotFound,
        RepositoryError::SessionNotAwaitingPayment =>
            PaymentError::SessionNotAwaitingPayment,
        RepositoryError::PaymentAlreadyRecorded =>
            PaymentError::PaymentAlreadyRecorded,
        RepositoryError::PaymentAmountMismatch =>
            PaymentError::PaymentAmountMismatch,
        RepositoryError::DuplicateTransactionReference =>
            PaymentError::DuplicateTransactionReference,
        other => PaymentError::RepositoryFailure(other),
    }
}
