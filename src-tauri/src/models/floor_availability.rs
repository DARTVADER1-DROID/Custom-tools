use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FloorAvailability {
    pub floor_id: i64,
    pub floor_name: String,
    pub is_available: bool,
    pub total_slots: u32,
    pub available_slots: u32,
    pub occupied_slots: u32,
    pub unavailable_slots: u32,
}
