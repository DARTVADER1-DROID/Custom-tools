use crate::{
    errors::repository_error::RepositoryError,
    models::floor_management::{Floor, NewFloor, UpdateFloor},
};

pub trait FloorManagementRepository {
    fn create_floor(&mut self, floor: &NewFloor) -> Result<Floor, RepositoryError>;

    fn update_floor(
        &mut self,
        floor_id: i64,
        floor: &UpdateFloor,
    ) -> Result<Floor, RepositoryError>;

    fn delete_floor(&mut self, floor_id: i64) -> Result<(), RepositoryError>;

    fn get_floor(&self, floor_id: i64) -> Result<Floor, RepositoryError>;

    fn list_floors(&self) -> Result<Vec<Floor>, RepositoryError>;
}
