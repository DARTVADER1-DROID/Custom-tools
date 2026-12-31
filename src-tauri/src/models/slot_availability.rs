use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SlotAvailability {
    pub slot_id: i64,
    pub floor_id: i64,
    pub slot_number: String,
    pub is_available: bool,
    pub is_occupied: bool,
    pub is_floor_available: bool,
}
