use serde::Serialize;

/// Persisted data needed to prepare checkout. Internal to the service/repository boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutSession {
    pub session_id: i64,
    pub ticket_number: String,
    pub registration_number: String,
    pub floor_name: String,
    pub slot_number: String,
    pub entry_time_unix: i64,
    pub hourly_rate_snapshot_paise: i64,
    pub grace_period_minutes_snapshot: i64,
    pub status: String,
    pub exit_time_unix: Option<i64>,
    pub total_amount_paise: Option<i64>,
}

/// Finalized checkout quote. The amount is persisted before this is returned.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckoutQuote {
    pub session_id: i64,
    pub ticket_number: String,
    pub registration_number: String,
    pub floor_name: String,
    pub slot_number: String,
    pub entry_time_unix: i64,
    pub exit_time_unix: i64,
    pub duration_seconds: i64,
    pub grace_period_minutes: i64,
    pub billable_seconds: i64,
    pub billable_hours: i64,
    pub hourly_rate_paise: i64,
    pub amount_paise: i64,
}
