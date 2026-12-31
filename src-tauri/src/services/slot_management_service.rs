use crate::{
    domain::rules::slot_management_rules::{
        validate_new_slot, validate_slot_id, validate_slot_update,
    },
    errors::slot_management_error::SlotManagementError,
    models::slot_management::{NewSlot, ParkingSlot, UpdateSlot},
    repository::interfaces::slot_management_repository::SlotManagementRepository,
};

pub struct SlotManagementService<R> {
    repository: R,
}

impl<R: SlotManagementRepository> SlotManagementService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn create_slot(
        &mut self,
        request: NewSlot,
    ) -> Result<ParkingSlot, SlotManagementError> {
        let request = validate_new_slot(request)?;
        self.repository.create_slot(&request).map_err(Into::into)
    }

    pub fn update_slot(
        &mut self,
        slot_id: i64,
        request: UpdateSlot,
    ) -> Result<ParkingSlot, SlotManagementError> {
        validate_slot_id(slot_id)?;
        let request = validate_slot_update(slot_id, request)?;
        self.repository.update_slot(slot_id, &request).map_err(Into::into)
    }

    pub fn delete_slot(&mut self, slot_id: i64) -> Result<(), SlotManagementError> {
        validate_slot_id(slot_id)?;
        self.repository.delete_slot(slot_id).map_err(Into::into)
    }

    pub fn get_slot(&self, slot_id: i64) -> Result<ParkingSlot, SlotManagementError> {
        validate_slot_id(slot_id)?;
        self.repository.get_slot(slot_id).map_err(Into::into)
    }

    pub fn list_slots(
        &self,
        floor_id: Option<i64>,
    ) -> Result<Vec<ParkingSlot>, SlotManagementError> {
        if let Some(id) = floor_id {
            if id <= 0 {
                return Err(SlotManagementError::InvalidFloorId);
            }
        }
        self.repository.list_slots(floor_id).map_err(Into::into)
    }
}
