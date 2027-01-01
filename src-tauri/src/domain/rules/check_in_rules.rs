use crate::{
    errors::check_in_error::CheckInError,
    models::check_in::CheckInRequest,
};

pub fn normalize_registration_number(value: &str) -> Result<String, CheckInError> {
    let normalized: String = value
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .map(|character| character.to_ascii_uppercase())
        .collect();

    if normalized.is_empty()
        || !normalized
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return Err(CheckInError::InvalidRegistrationNumber);
    }

    Ok(normalized)
}

pub fn normalize_vehicle_type(value: &str) -> Result<String, CheckInError> {
    let normalized = value.trim().to_ascii_uppercase();

    if normalized.is_empty()
        || !normalized.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
    {
        return Err(CheckInError::InvalidVehicleType);
    }

    Ok(normalized)
}

pub fn validate_request(request: &CheckInRequest) -> Result<(String, String), CheckInError> {
    Ok((
        normalize_registration_number(&request.registration_number)?,
        normalize_vehicle_type(&request.vehicle_type)?,
    ))
}
