use crate::{
    domain::rules::facility_availability_rules::validate_operator_id,
    errors::facility_availability_error::FacilityAvailabilityError,
    models::{
        facility_availability_overview::FacilityAvailabilityOverview,
        floor_availability::FloorAvailability,
        operator::Operator,
        slot_availability::SlotAvailability,
    },
    repository::interfaces::facility_availability_repository::FacilityAvailabilityRepository,
};

pub struct FacilityAvailabilityService<R> {
    repository: R,
}

impl<R: FacilityAvailabilityRepository> FacilityAvailabilityService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn set_floor_availability(
        &mut self,
        floor_id: i64,
        is_available: bool,
        operator: &Operator,
        reason: Option<&str>,
    ) -> Result<(), FacilityAvailabilityError> {
        if !validate_operator_id(operator.user_id) {
            return Err(FacilityAvailabilityError::InvalidOperator);
        }
        self.repository
            .set_floor_availability(floor_id, is_available, operator.user_id, reason)
            .map_err(Into::into)
    }

    pub fn set_slot_availability(
        &mut self,
        slot_id: i64,
        is_available: bool,
        operator: &Operator,
        reason: Option<&str>,
    ) -> Result<(), FacilityAvailabilityError> {
        if !validate_operator_id(operator.user_id) {
            return Err(FacilityAvailabilityError::InvalidOperator);
        }
        self.repository
            .set_slot_availability(slot_id, is_available, operator.user_id, reason)
            .map_err(Into::into)
    }

    pub fn get_floor_availability(
        &self,
        floor_id: i64,
    ) -> Result<FloorAvailability, FacilityAvailabilityError> {
        self.repository.get_floor_availability(floor_id).map_err(Into::into)
    }

    pub fn get_slot_availability(
        &self,
        slot_id: i64,
    ) -> Result<SlotAvailability, FacilityAvailabilityError> {
        self.repository.get_slot_availability(slot_id).map_err(Into::into)
    }

    pub fn get_facility_availability_overview(
        &self,
    ) -> Result<FacilityAvailabilityOverview, FacilityAvailabilityError> {
        self.repository.get_facility_availability_overview().map_err(Into::into)
    }
}
