use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use crate::{
    errors::repository_error::RepositoryError,
    models::slot_management::{NewSlot, ParkingSlot, UpdateSlot},
    repository::interfaces::slot_management_repository::SlotManagementRepository,
};

pub struct SqliteSlotManagementRepository<'a> {
    connection: &'a mut Connection,
}

impl<'a> SqliteSlotManagementRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self {
        Self { connection }
    }
}

impl SlotManagementRepository for SqliteSlotManagementRepository<'_> {
    fn create_slot(&mut self, slot: &NewSlot) -> Result<ParkingSlot, RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let floor_exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_floors WHERE floor_id = ?1)",
            params![slot.floor_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;

        if !floor_exists {
            return Err(RepositoryError::FloorNotFound);
        }

        let result = transaction.execute(
            "INSERT INTO parking_slots (floor_id, slot_number, vehicle_type, status)
             VALUES (?1, ?2, ?3, 'AVAILABLE')",
            params![slot.floor_id, slot.slot_number, slot.vehicle_type],
        );

        if let Err(error) = result {
            return Err(map_write_error(error));
        }

        let slot_id = transaction.last_insert_rowid();
        let created = read_slot(&transaction, slot_id)?;
        transaction.commit().map_err(RepositoryError::DatabaseFailure)?;
        Ok(created)
    }

    fn update_slot(
        &mut self,
        slot_id: i64,
        slot: &UpdateSlot,
    ) -> Result<ParkingSlot, RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_slots WHERE slot_id = ?1)",
            params![slot_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;
        if !exists {
            return Err(RepositoryError::SlotNotFound);
        }

        let floor_exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_floors WHERE floor_id = ?1)",
            params![slot.floor_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;
        if !floor_exists {
            return Err(RepositoryError::FloorNotFound);
        }

        let occupied: bool = transaction.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM parking_sessions
                WHERE slot_id = ?1 AND status IN ('ACTIVE', 'AWAITING_PAYMENT')
            )",
            params![slot_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;
        if occupied {
            return Err(RepositoryError::SlotOccupied);
        }

        let result = transaction.execute(
            "UPDATE parking_slots
             SET floor_id = ?1, slot_number = ?2, vehicle_type = ?3
             WHERE slot_id = ?4",
            params![slot.floor_id, slot.slot_number, slot.vehicle_type, slot_id],
        );
        if let Err(error) = result {
            return Err(map_write_error(error));
        }

        let updated = read_slot(&transaction, slot_id)?;
        transaction.commit().map_err(RepositoryError::DatabaseFailure)?;
        Ok(updated)
    }

    fn delete_slot(&mut self, slot_id: i64) -> Result<(), RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let occupied: bool = transaction.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM parking_sessions
                WHERE slot_id = ?1 AND status IN ('ACTIVE', 'AWAITING_PAYMENT')
            )",
            params![slot_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;

        let exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_slots WHERE slot_id = ?1)",
            params![slot_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;

        if !exists {
            return Err(RepositoryError::SlotNotFound);
        }
        if occupied {
            return Err(RepositoryError::SlotOccupied);
        }

        transaction.execute(
            "DELETE FROM parking_slots WHERE slot_id = ?1",
            params![slot_id],
        ).map_err(RepositoryError::DatabaseFailure)?;

        transaction.commit().map_err(RepositoryError::DatabaseFailure)
    }

    fn get_slot(&self, slot_id: i64) -> Result<ParkingSlot, RepositoryError> {
        read_slot(self.connection, slot_id)
    }

    fn list_slots(&self, floor_id: Option<i64>) -> Result<Vec<ParkingSlot>, RepositoryError> {
        if let Some(id) = floor_id {
            let floor_exists: bool = self.connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM parking_floors WHERE floor_id = ?1)",
                params![id],
                |row| row.get(0),
            ).map_err(RepositoryError::DatabaseFailure)?;
            if !floor_exists {
                return Err(RepositoryError::FloorNotFound);
            }
        }

        let mut statement = self.connection.prepare(
            "SELECT slot_id, floor_id, slot_number, vehicle_type, status
             FROM parking_slots
             WHERE (?1 IS NULL OR floor_id = ?1)
             ORDER BY floor_id ASC, slot_number COLLATE NOCASE ASC, slot_id ASC",
        ).map_err(RepositoryError::DatabaseFailure)?;

        let rows = statement.query_map(params![floor_id], |row| {
            Ok(ParkingSlot {
                slot_id: row.get(0)?,
                floor_id: row.get(1)?,
                slot_number: row.get(2)?,
                vehicle_type: row.get(3)?,
                status: row.get(4)?,
            })
        }).map_err(RepositoryError::DatabaseFailure)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(RepositoryError::DatabaseFailure)
    }
}

fn read_slot(
    connection: &Connection,
    slot_id: i64,
) -> Result<ParkingSlot, RepositoryError> {
    connection.query_row(
        "SELECT slot_id, floor_id, slot_number, vehicle_type, status
         FROM parking_slots WHERE slot_id = ?1",
        params![slot_id],
        |row| Ok(ParkingSlot {
            slot_id: row.get(0)?,
            floor_id: row.get(1)?,
            slot_number: row.get(2)?,
            vehicle_type: row.get(3)?,
            status: row.get(4)?,
        }),
    ).optional().map_err(RepositoryError::DatabaseFailure)?
     .ok_or(RepositoryError::SlotNotFound)
}

fn map_write_error(error: rusqlite::Error) -> RepositoryError {
    match &error {
        rusqlite::Error::SqliteFailure(code, _)
            if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            RepositoryError::DuplicateSlotNumber
        }
        _ => RepositoryError::DatabaseFailure(error),
    }
}
