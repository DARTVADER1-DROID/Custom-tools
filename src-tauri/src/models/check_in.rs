#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotSelection {
    Automatic,
    Manual { slot_id: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckInRequest {
    pub registration_number: String,
    pub vehicle_type: String,
    pub slot_selection: SlotSelection,
}

/// Internal command passed to the transaction-owning repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCheckIn {
    pub registration_number: String,
    pub vehicle_type: String,
    pub slot_id: i64,
    pub operator_id: i64,
    pub ticket_number: String,
    pub entry_time_unix: i64,
}
