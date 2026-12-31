use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use crate::{
    errors::repository_error::RepositoryError,
    models::floor_management::{Floor, NewFloor, UpdateFloor},
    repository::interfaces::floor_management_repository::FloorManagementRepository,
};

pub struct SqliteFloorManagementRepository<'a> {
    connection: &'a mut Connection,
}

impl<'a> SqliteFloorManagementRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self {
        Self { connection }
    }
}

impl FloorManagementRepository for SqliteFloorManagementRepository<'_> {
    fn create_floor(&mut self, floor: &NewFloor) -> Result<Floor, RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let result = transaction.execute(
            "INSERT INTO parking_floors (floor_name, floor_number)
             VALUES (?1, ?2)",
            params![floor.floor_name, floor.floor_number],
        );
        if let Err(error) = result {
            return Err(map_write_error(error));
        }

        let floor_id = transaction.last_insert_rowid();
        let created = read_floor(&transaction, floor_id)?;
        transaction.commit().map_err(RepositoryError::DatabaseFailure)?;
        Ok(created)
    }

    fn update_floor(
        &mut self,
        floor_id: i64,
        floor: &UpdateFloor,
    ) -> Result<Floor, RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_floors WHERE floor_id = ?1)",
            params![floor_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;
        if !exists {
            return Err(RepositoryError::FloorNotFound);
        }

        let result = transaction.execute(
            "UPDATE parking_floors
             SET floor_name = ?1, floor_number = ?2
             WHERE floor_id = ?3",
            params![floor.floor_name, floor.floor_number, floor_id],
        );
        if let Err(error) = result {
            return Err(map_write_error(error));
        }

        let updated = read_floor(&transaction, floor_id)?;
        transaction.commit().map_err(RepositoryError::DatabaseFailure)?;
        Ok(updated)
    }

    fn delete_floor(&mut self, floor_id: i64) -> Result<(), RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_floors WHERE floor_id = ?1)",
            params![floor_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;
        if !exists {
            return Err(RepositoryError::FloorNotFound);
        }

        let contains_slots: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM parking_slots WHERE floor_id = ?1)",
            params![floor_id],
            |row| row.get(0),
        ).map_err(RepositoryError::DatabaseFailure)?;
        if contains_slots {
            return Err(RepositoryError::FloorContainsSlots);
        }

        transaction.execute(
            "DELETE FROM parking_floors WHERE floor_id = ?1",
            params![floor_id],
        ).map_err(RepositoryError::DatabaseFailure)?;
        transaction.commit().map_err(RepositoryError::DatabaseFailure)
    }

    fn get_floor(&self, floor_id: i64) -> Result<Floor, RepositoryError> {
        read_floor(self.connection, floor_id)
    }

    fn list_floors(&self) -> Result<Vec<Floor>, RepositoryError> {
        let mut statement = self.connection.prepare(
            "SELECT floor_id, floor_name, floor_number, is_active
             FROM parking_floors
             ORDER BY floor_number ASC, floor_id ASC",
        ).map_err(RepositoryError::DatabaseFailure)?;

        let rows = statement.query_map([], |row| {
            Ok(Floor {
                floor_id: row.get(0)?,
                floor_name: row.get(1)?,
                floor_number: row.get(2)?,
                is_active: row.get::<_, i64>(3)? != 0,
            })
        }).map_err(RepositoryError::DatabaseFailure)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(RepositoryError::DatabaseFailure)
    }
}

fn read_floor(connection: &Connection, floor_id: i64) -> Result<Floor, RepositoryError> {
    connection.query_row(
        "SELECT floor_id, floor_name, floor_number, is_active
         FROM parking_floors WHERE floor_id = ?1",
        params![floor_id],
        |row| Ok(Floor {
            floor_id: row.get(0)?,
            floor_name: row.get(1)?,
            floor_number: row.get(2)?,
            is_active: row.get::<_, i64>(3)? != 0,
        }),
    ).optional().map_err(RepositoryError::DatabaseFailure)?
     .ok_or(RepositoryError::FloorNotFound)
}

fn map_write_error(error: rusqlite::Error) -> RepositoryError {
    match &error {
        rusqlite::Error::SqliteFailure(code, message)
            if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            let detail = message.as_deref().unwrap_or_default();
            if detail.contains("parking_floors.floor_name") {
                RepositoryError::DuplicateFloorName
            } else if detail.contains("parking_floors.floor_number") {
                RepositoryError::DuplicateFloorNumber
            } else {
                RepositoryError::DatabaseFailure(error)
            }
        }
        _ => RepositoryError::DatabaseFailure(error),
    }
}
