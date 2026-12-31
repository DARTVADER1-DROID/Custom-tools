use crate::{
    errors::payment_error::PaymentError,
    models::payment::{ConfirmPaymentRequest, PaymentMethod},
};

/// Validates payment details without claiming that a transfer actually occurred.
/// The operator remains responsible for checking the UPI app or bank account.
pub fn validate_payment_request(
    request: &ConfirmPaymentRequest,
) -> Result<Option<String>, PaymentError> {
    if request.session_id <= 0 {
        return Err(PaymentError::InvalidSessionId);
    }

    if request.amount_paise < 0 {
        return Err(PaymentError::InvalidAmount);
    }

    match &request.payment_method {
        PaymentMethod::Upi => {
            if request.amount_paise == 0 {
                return Err(PaymentError::InvalidPaymentDetails);
            }

            let reference = request
                .transaction_reference
                .as_deref()
                .ok_or(PaymentError::InvalidTransactionReference)?;

            let normalized = reference.trim();

            if normalized.is_empty()
                || normalized.len() > 100
                || normalized.chars().any(char::is_control)
            {
                return Err(PaymentError::InvalidTransactionReference);
            }

            Ok(Some(normalized.to_string()))
        }
        PaymentMethod::NoPaymentRequired => {
            if request.amount_paise != 0
                || request.transaction_reference.is_some()
            {
                return Err(PaymentError::InvalidPaymentDetails);
            }

            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(
        amount_paise: i64,
        payment_method: PaymentMethod,
        transaction_reference: Option<&str>,
    ) -> ConfirmPaymentRequest {
        ConfirmPaymentRequest {
            session_id: 1,
            amount_paise,
            payment_method,
            transaction_reference: transaction_reference.map(str::to_string),
        }
    }

    #[test]
    fn accepts_valid_upi_reference_and_trims_whitespace() {
        let value = request(2500, PaymentMethod::Upi, Some("  UPI12345  "));
        assert_eq!(
            validate_payment_request(&value).unwrap(),
            Some("UPI12345".to_string())
        );
    }

    #[test]
    fn rejects_non_positive_session_id() {
        let mut value = request(2500, PaymentMethod::Upi, Some("UPI12345"));
        value.session_id = 0;
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidSessionId)
        ));
    }

    #[test]
    fn rejects_negative_amount() {
        let value = request(-1, PaymentMethod::Upi, Some("UPI12345"));
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidAmount)
        ));
    }

    #[test]
    fn rejects_upi_without_reference() {
        let value = request(2500, PaymentMethod::Upi, None);
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidTransactionReference)
        ));
    }

    #[test]
    fn rejects_blank_upi_reference() {
        let value = request(2500, PaymentMethod::Upi, Some("   "));
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidTransactionReference)
        ));
    }

    #[test]
    fn rejects_oversized_upi_reference() {
        let reference = "x".repeat(101);
        let value = request(2500, PaymentMethod::Upi, Some(&reference));
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidTransactionReference)
        ));
    }

    #[test]
    fn rejects_control_characters_in_reference() {
        let value = request(2500, PaymentMethod::Upi, Some("UPI\n123"));
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidTransactionReference)
        ));
    }

    #[test]
    fn accepts_zero_amount_without_payment() {
        let value = request(0, PaymentMethod::NoPaymentRequired, None);
        assert_eq!(validate_payment_request(&value).unwrap(), None);
    }

    #[test]
    fn rejects_zero_amount_as_upi_payment() {
        let value = request(0, PaymentMethod::Upi, Some("UPI12345"));
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidPaymentDetails)
        ));
    }

    #[test]
    fn rejects_positive_amount_without_payment() {
        let value = request(1, PaymentMethod::NoPaymentRequired, None);
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidPaymentDetails)
        ));
    }

    #[test]
    fn rejects_reference_for_no_payment_required() {
        let value = request(0, PaymentMethod::NoPaymentRequired, Some("UPI12345"));
        assert!(matches!(
            validate_payment_request(&value),
            Err(PaymentError::InvalidPaymentDetails)
        ));
    }
}
