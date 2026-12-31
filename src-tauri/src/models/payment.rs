#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentMethod {
    Upi,
    NoPaymentRequired,
}

impl PaymentMethod {
    pub fn as_db_value(&self) -> &'static str {
        match self {
            Self::Upi => "UPI",
            Self::NoPaymentRequired => "NO_PAYMENT_REQUIRED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmPaymentRequest {
    pub session_id: i64,
    pub amount_paise: i64,
    pub payment_method: PaymentMethod,
    pub transaction_reference: Option<String>,
}

/// Internal command passed to the transaction-owning repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmPayment {
    pub session_id: i64,
    pub amount_paise: i64,
    pub payment_method: PaymentMethod,
    pub transaction_reference: Option<String>,
    pub operator_id: i64,
    pub verified_at_unix: i64,
}
