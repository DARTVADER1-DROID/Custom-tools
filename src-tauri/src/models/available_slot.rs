use serde::Serialize;

/// A slot that is eligible for a vehicle at the time it is queried.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AvailableSlot {
    pub slot_id: i64,
    pub floor_name: String,
    pub floor_number: i32,
    pub slot_number: String,
    pub vehicle_type: String,
}
