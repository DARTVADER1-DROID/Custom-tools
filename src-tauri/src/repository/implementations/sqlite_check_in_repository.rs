use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use crate::{
    errors::repository_error::RepositoryError,
    models::{
        available_slot::AvailableSlot,
        check_in::NewCheckIn,
        parking_ticket::ParkingTicket,
    },
    repository::interfaces::check_in_repository::CheckInRepository,
};

pub struct SqliteCheckInRepository<'a> {
    connection: &'a mut Connection,
}

impl<'a> SqliteCheckInRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self {
        Self { connection }
    }
}

impl CheckInRepository for SqliteCheckInRepository<'_> {
    fn list_available_slots(
        &self,
        vehicle_type: &str,
    ) -> Result<Vec<AvailableSlot>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT s.slot_id, f.floor_name, f.floor_number, s.slot_number, s.vehicle_type
             FROM parking_slots AS s
             INNER JOIN parking_floors AS f ON f.floor_id = s.floor_id
             WHERE s.status = 'AVAILABLE'
               AND f.is_active = 1
               AND s.vehicle_type = ?1
               AND NOT EXISTS (
                   SELECT 1
                   FROM parking_sessions AS ps
                   WHERE ps.slot_id = s.slot_id
                     AND ps.status = 'ACTIVE'
               )
             ORDER BY f.floor_number ASC, s.slot_number COLLATE NOCASE ASC",
        ).map_err(RepositoryError::DatabaseFailure)?;

        let rows = statement.query_map(params![vehicle_type], |row| {
            Ok(AvailableSlot {
                slot_id: row.get(0)?,
                floor_name: row.get(1)?,
                floor_number: row.get(2)?,
                slot_number: row.get(3)?,
                vehicle_type: row.get(4)?,
            })
        }).map_err(RepositoryError::DatabaseFailure)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(RepositoryError::DatabaseFailure)
    }

    fn create_check_in(
        &mut self,
        command: &NewCheckIn,
    ) -> Result<ParkingTicket, RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let slot: Option<(String, String, String, i64)> = transaction.query_row(
            "SELECT f.floor_name, s.slot_number, s.vehicle_type, f.is_active
             FROM parking_slots AS s
             INNER JOIN parking_floors AS f ON f.floor_id = s.floor_id
             WHERE s.slot_id = ?1",
            params![command.slot_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        ).optional().map_err(RepositoryError::DatabaseFailure)?;

        let (floor_name, slot_number, slot_vehicle_type, floor_active) =
            slot.ok_or(RepositoryError::SlotNotFound)?;

        if floor_active != 1 {
            return Err(RepositoryError::InactiveFloor);
        }

        if slot_vehicle_type != command.vehicle_type {
            return Err(RepositoryError::IncompatibleVehicleType);
        }

        let slot_is_available: bool = transaction.query_row(
            "SELECT status = 'AVAILABLE'
                    AND NOT EXISTS (
                        SELECT 1 FROM parking_sessions
                        WHERE slot_id = ?1 AND status = 'ACTIVE'
                    )
             FROM parking_slots
             WHERE slot_id = ?1",
            params![command.slot_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;

        if !slot_is_available {
            return Err(RepositoryError::SlotUnavailable);
        }

        let existing_vehicle: Option<(i64, String)> = transaction.query_row(
            "SELECT vehicle_id, vehicle_type
             FROM vehicles
             WHERE registration_number = ?1",
            params![command.registration_number],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional().map_err(RepositoryError::DatabaseFailure)?;

        if let Some((vehicle_id, stored_vehicle_type)) = &existing_vehicle {
            if stored_vehicle_type != &command.vehicle_type {
                return Err(RepositoryError::VehicleTypeMismatch);
            }

            let already_parked: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM parking_sessions
                    WHERE vehicle_id = ?1 AND status = 'ACTIVE'
                )",
                params![vehicle_id],
                |row| row.get(0),
            ).map_err(RepositoryError::DatabaseFailure)?;

            if already_parked {
                return Err(RepositoryError::VehicleAlreadyParked);
            }
        }

        let hourly_rate_paise: i64 = transaction.query_row(
            "SELECT hourly_rate_paise
             FROM parking_settings
             WHERE setting_id = 1",
            [],
            |row| row.get(0),
        ).optional().map_err(RepositoryError::DatabaseFailure)?
            .filter(|rate| *rate > 0)
            .ok_or(RepositoryError::TariffNotConfigured)?;

        let vehicle_id = match existing_vehicle {
            Some((vehicle_id, _)) => vehicle_id,
            None => {
                transaction.execute(
                    "INSERT INTO vehicles (registration_number, vehicle_type)
                     VALUES (?1, ?2)",
                    params![command.registration_number, command.vehicle_type],
                ).map_err(RepositoryError::DatabaseFailure)?;
                transaction.last_insert_rowid()
            }
        };

        transaction.execute(
            "INSERT INTO parking_sessions (
                ticket_number,
                vehicle_id,
                slot_id,
                registered_by_user_id,
                entry_time,
                hourly_rate_snapshot_paise,
                status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'ACTIVE')",
            params![
                command.ticket_number,
                vehicle_id,
                command.slot_id,
                command.operator_id,
                command.entry_time_unix,
                hourly_rate_paise
            ],
        ).map_err(RepositoryError::DatabaseFailure)?;

        let session_id = transaction.last_insert_rowid();
        transaction.commit().map_err(RepositoryError::DatabaseFailure)?;

        Ok(ParkingTicket {
            session_id,
            ticket_number: command.ticket_number.clone(),
            registration_number: command.registration_number.clone(),
            floor_name,
            slot_number,
            entry_time: command.entry_time_unix.to_string(),
            hourly_rate_paise,
        })
    }
}

/// Creates a collision-resistant ticket suffix without adding a new crate.
pub fn generate_ticket_number() -> String {
    let mut random = [0_u8; 8];
    OsRng.fill_bytes(&mut random);
    let suffix = random.iter().map(|byte| format!("{byte:02X}")).collect::<String>();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    format!("PW-{timestamp}-{suffix}")
}
