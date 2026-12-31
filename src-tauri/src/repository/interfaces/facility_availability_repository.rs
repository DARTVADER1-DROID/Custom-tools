use crate::{
    errors::repository_error::RepositoryError,
    models::{
        facility_availability_overview::FacilityAvailabilityOverview,
        floor_availability::FloorAvailability,
        slot_availability::SlotAvailability,
    },
};

pub trait FacilityAvailabilityRepository {
    fn set_floor_availability(
        &mut self,
        floor_id: i64,
        is_available: bool,
        operator_id: i64,
        reason: Option<&str>,
    ) -> Result<(), RepositoryError>;

    fn set_slot_availability(
        &mut self,
        slot_id: i64,
        is_available: bool,
        operator_id: i64,
        reason: Option<&str>,
    ) -> Result<(), RepositoryError>;

    fn get_floor_availability(
        &self,
        floor_id: i64,
    ) -> Result<FloorAvailability, RepositoryError>;

    fn get_slot_availability(
        &self,
        slot_id: i64,
    ) -> Result<SlotAvailability, RepositoryError>;

    fn get_facility_availability_overview(
        &self,
    ) -> Result<FacilityAvailabilityOverview, RepositoryError>;
}
