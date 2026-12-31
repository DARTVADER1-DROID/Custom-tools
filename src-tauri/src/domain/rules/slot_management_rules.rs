use crate::{
    errors::slot_management_error::SlotManagementError,
    models::slot_management::{NewSlot, UpdateSlot},
};

fn normalize_slot_number(value: &str) -> Result<String, SlotManagementError> {
    let normalized = value.trim();
    if normalized.is_empty() {
        return Err(SlotManagementError::EmptySlotNumber);
    }
    Ok(normalized.to_string())
}

fn normalize_vehicle_type(value: &str) -> Result<String, SlotManagementError> {
    let normalized = value.trim().to_ascii_uppercase();
    if normalized.is_empty()
        || !normalized.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
    {
        return Err(SlotManagementError::InvalidVehicleType);
    }
    Ok(normalized)
}

pub fn validate_new_slot(mut slot: NewSlot) -> Result<NewSlot, SlotManagementError> {
    if slot.floor_id <= 0 {
        return Err(SlotManagementError::InvalidFloorId);
    }
    slot.slot_number = normalize_slot_number(&slot.slot_number)?;
    slot.vehicle_type = normalize_vehicle_type(&slot.vehicle_type)?;
    Ok(slot)
}

pub fn validate_slot_update(
    floor_id: i64,
    mut slot: UpdateSlot,
) -> Result<UpdateSlot, SlotManagementError> {
    if floor_id <= 0 || slot.floor_id <= 0 {
        return Err(SlotManagementError::InvalidFloorId);
    }
    slot.slot_number = normalize_slot_number(&slot.slot_number)?;
    slot.vehicle_type = normalize_vehicle_type(&slot.vehicle_type)?;
    Ok(slot)
}

pub fn validate_slot_id(slot_id: i64) -> Result<(), SlotManagementError> {
    if slot_id <= 0 {
        return Err(SlotManagementError::InvalidSlotId);
    }
    Ok(())
}
