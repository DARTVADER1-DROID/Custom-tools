use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FacilityAvailabilityOverview {
    pub total_floors: u32,
    pub active_floors: u32,
    pub inactive_floors: u32,
    pub total_slots: u32,
    pub usable_slots: u32,
    pub occupied_slots: u32,
    pub unavailable_slots: u32,
}
