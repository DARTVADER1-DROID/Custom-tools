use crate::{
    errors::floor_management_error::FloorManagementError,
    models::floor_management::{NewFloor, UpdateFloor},
};

fn normalize_floor_name(value: &str) -> Result<String, FloorManagementError> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err(FloorManagementError::EmptyFloorName);
    }
    Ok(normalized.to_string())
}

pub fn validate_new_floor(mut floor: NewFloor) -> Result<NewFloor, FloorManagementError> {
    if floor.floor_number < 0 {
        return Err(FloorManagementError::InvalidFloorNumber);
    }
    floor.floor_name = normalize_floor_name(&floor.floor_name)?;
    Ok(floor)
}

pub fn validate_floor_update(
    mut floor: UpdateFloor,
) -> Result<UpdateFloor, FloorManagementError> {
    if floor.floor_number < 0 {
        return Err(FloorManagementError::InvalidFloorNumber);
    }
    floor.floor_name = normalize_floor_name(&floor.floor_name)?;
    Ok(floor)
}

pub fn validate_floor_id(floor_id: i64) -> Result<(), FloorManagementError> {
    if floor_id <= 0 {
        return Err(FloorManagementError::InvalidFloorId);
    }
    Ok(())
}
