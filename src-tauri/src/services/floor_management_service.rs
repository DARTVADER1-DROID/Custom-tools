use crate::{
    domain::rules::floor_management_rules::{
        validate_floor_id, validate_floor_update, validate_new_floor,
    },
    errors::floor_management_error::FloorManagementError,
    models::floor_management::{Floor, NewFloor, UpdateFloor},
    repository::interfaces::floor_management_repository::FloorManagementRepository,
};

pub struct FloorManagementService<R> {
    repository: R,
}

impl<R: FloorManagementRepository> FloorManagementService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn create_floor(
        &mut self,
        request: NewFloor,
    ) -> Result<Floor, FloorManagementError> {
        let request = validate_new_floor(request)?;
        self.repository.create_floor(&request).map_err(Into::into)
    }

    pub fn update_floor(
        &mut self,
        floor_id: i64,
        request: UpdateFloor,
    ) -> Result<Floor, FloorManagementError> {
        validate_floor_id(floor_id)?;
        let request = validate_floor_update(request)?;
        self.repository.update_floor(floor_id, &request).map_err(Into::into)
    }

    pub fn delete_floor(&mut self, floor_id: i64) -> Result<(), FloorManagementError> {
        validate_floor_id(floor_id)?;
        self.repository.delete_floor(floor_id).map_err(Into::into)
    }

    pub fn get_floor(&self, floor_id: i64) -> Result<Floor, FloorManagementError> {
        validate_floor_id(floor_id)?;
        self.repository.get_floor(floor_id).map_err(Into::into)
    }

    pub fn list_floors(&self) -> Result<Vec<Floor>, FloorManagementError> {
        self.repository.list_floors().map_err(Into::into)
    }
}
