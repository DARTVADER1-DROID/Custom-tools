use serde::Serialize;

/// Safe receipt returned only after payment and session completion commit.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PaymentReceipt {
    pub payment_id: i64,
    pub session_id: i64,
    pub ticket_number: String,
    pub registration_number: String,
    pub amount_paise: i64,
    pub payment_method: String,
    pub transaction_reference: Option<String>,
    pub verified_by_user_id: i64,
    pub verified_at: i64,
}
