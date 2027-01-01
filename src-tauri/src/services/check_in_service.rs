use std::time::{SystemTime, UNIX_EPOCH};

use rand_core::{OsRng, RngCore};

use crate::{
    domain::rules::{
        check_in_rules::validate_request,
        slot_allocation_rules::select_first_available,
    },
    errors::{
        check_in_error::CheckInError,
        repository_error::RepositoryError,
    },
    models::{
        available_slot::AvailableSlot,
        check_in::{CheckInRequest, NewCheckIn, SlotSelection},
        operator::Operator,
        parking_ticket::ParkingTicket,
    },
    repository::interfaces::check_in_repository::CheckInRepository,
};

pub struct CheckInService<R> {
    repository: R,
}

impl<R: CheckInRepository> CheckInService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// Returns every currently eligible slot for the requested vehicle type.
    pub fn get_available_slots(
        &self,
        vehicle_type: &str,
    ) -> Result<Vec<AvailableSlot>, CheckInError> {
        let normalized = crate::domain::rules::check_in_rules::normalize_vehicle_type(vehicle_type)?;
        self.repository
            .list_available_slots(&normalized)
            .map_err(CheckInError::RepositoryFailure)
    }

    /// Executes automatic or manual slot selection through one persistence
    /// path. The SQLite repository revalidates the selected slot atomically.
    pub fn check_in(
        &mut self,
        request: CheckInRequest,
        operator: &Operator,
    ) -> Result<ParkingTicket, CheckInError> {
        let (registration_number, vehicle_type) = validate_request(&request)?;

        if operator.user_id <= 0 {
            return Err(CheckInError::UnauthenticatedOperator);
        }

        let slot_id = match request.slot_selection {
            SlotSelection::Automatic => {
                let slots = self.repository
                    .list_available_slots(&vehicle_type)
                    .map_err(CheckInError::RepositoryFailure)?;

                select_first_available(&slots)
                    .map(|slot| slot.slot_id)
                    .ok_or(CheckInError::NoAvailableSlots)?
            }
            SlotSelection::Manual { slot_id } if slot_id > 0 => slot_id,
            SlotSelection::Manual { .. } => return Err(CheckInError::SlotNotFound),
        };

        let entry_time_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| CheckInError::RepositoryFailure(
                RepositoryError::DatabaseFailure(rusqlite::Error::InvalidQuery),
            ))?
            .as_secs() as i64;

        let command = NewCheckIn {
            registration_number,
            vehicle_type,
            slot_id,
            operator_id: operator.user_id,
            ticket_number: generate_ticket_number(),
            entry_time_unix,
        };

        self.repository
            .create_check_in(&command)
            .map_err(map_repository_error)
    }
}

fn map_repository_error(error: RepositoryError) -> CheckInError {
    match error {
        RepositoryError::VehicleAlreadyParked => CheckInError::VehicleAlreadyParked,
        RepositoryError::SlotNotFound => CheckInError::SlotNotFound,
        RepositoryError::SlotUnavailable => CheckInError::SlotUnavailable,
        RepositoryError::IncompatibleVehicleType => CheckInError::IncompatibleVehicleType,
        RepositoryError::VehicleTypeMismatch => CheckInError::VehicleTypeMismatch,
        RepositoryError::InactiveFloor => CheckInError::InactiveFloor,
        RepositoryError::TariffNotConfigured => CheckInError::TariffNotConfigured,
        other => CheckInError::RepositoryFailure(other),
    }
}

fn generate_ticket_number() -> String {
    let mut random = [0_u8; 8];
    OsRng.fill_bytes(&mut random);
    let suffix = random.iter().map(|byte| format!("{byte:02X}")).collect::<String>();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    format!("PW-{timestamp}-{suffix}")
}
