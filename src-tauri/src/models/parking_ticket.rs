use serde::Serialize;

/// Safe entry receipt returned after the check-in transaction commits.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ParkingTicket {
    pub session_id: i64,
    pub ticket_number: String,
    pub registration_number: String,
    pub floor_name: String,
    pub slot_number: String,
    pub entry_time: String,
    /// Hourly tariff snapshot in the smallest currency unit (paise).
    pub hourly_rate_paise: i64,
}
