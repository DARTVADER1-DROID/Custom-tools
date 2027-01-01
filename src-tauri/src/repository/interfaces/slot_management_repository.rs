use crate::{
    errors::repository_error::RepositoryError,
    models::slot_management::{NewSlot, ParkingSlot, UpdateSlot},
};

pub trait SlotManagementRepository {
    fn create_slot(&mut self, slot: &NewSlot) -> Result<ParkingSlot, RepositoryError>;

    fn update_slot(
        &mut self,
        slot_id: i64,
        slot: &UpdateSlot,
    ) -> Result<ParkingSlot, RepositoryError>;

    fn delete_slot(&mut self, slot_id: i64) -> Result<(), RepositoryError>;

    fn get_slot(&self, slot_id: i64) -> Result<ParkingSlot, RepositoryError>;

    fn list_slots(&self, floor_id: Option<i64>) -> Result<Vec<ParkingSlot>, RepositoryError>;
}
