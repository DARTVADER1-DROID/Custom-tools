use crate::{
    errors::repository_error::RepositoryError,
    models::{
        payment::ConfirmPayment,
        payment_receipt::PaymentReceipt,
    },
};

/// Persistence boundary for operator-verified payment confirmation.
pub trait PaymentRepository {
    /// Atomically records the payment and completes its parking session.
    fn confirm_payment(
        &mut self,
        command: &ConfirmPayment,
    ) -> Result<PaymentReceipt, RepositoryError>;
}
