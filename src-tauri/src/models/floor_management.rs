use serde::Serialize;

/// Data required to create a parking floor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFloor {
    pub floor_name: String,
    pub floor_number: i64,
}

/// Editable configuration of an existing floor.
/// Availability is intentionally excluded and belongs to FacilityAvailabilityService.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateFloor {
    pub floor_name: String,
    pub floor_number: i64,
}

/// Persisted floor information, including read-only availability.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Floor {
    pub floor_id: i64,
    pub floor_name: String,
    pub floor_number: i64,
    pub is_active: bool,
}
