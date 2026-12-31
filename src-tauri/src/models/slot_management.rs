use serde::Serialize;

/// Data required to create a parking slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSlot {
    pub floor_id: i64,
    pub slot_number: String,
    pub vehicle_type: String,
}

/// Editable configuration of an existing parking slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateSlot {
    pub floor_id: i64,
    pub slot_number: String,
    pub vehicle_type: String,
}

/// Persisted slot information. Status is read-only in this service;
/// availability changes belong to FacilityAvailabilityService.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ParkingSlot {
    pub slot_id: i64,
    pub floor_id: i64,
    pub slot_number: String,
    pub vehicle_type: String,
    pub status: String,
}
