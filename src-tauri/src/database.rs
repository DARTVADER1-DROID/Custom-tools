use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::Connection;

use crate::errors::repository_error::RepositoryError;

/// Shared database connection for the single local ParkWise application process.
/// The mutex serializes access because rusqlite::Connection is Send but not Sync.
pub struct DatabaseState {
    pub connection: Mutex<Connection>,
}

impl DatabaseState {
    pub fn new(connection: Connection) -> Self {
        Self { connection: Mutex::new(connection) }
    }
}

/// Opens the persistent database at the supplied application-data path and
/// applies the idempotent schema initialization before returning the connection.
pub fn open_database(path: impl AsRef<Path>) -> Result<Connection, RepositoryError> {
    let connection = Connection::open(path).map_err(RepositoryError::DatabaseFailure)?;
    initialize_database(&connection)?;
    Ok(connection)
}

/// Configures SQLite and creates the initial ParkWise persistence schema.
/// The hourly tariff is deliberately not seeded.
pub fn initialize_database(connection: &Connection) -> Result<(), RepositoryError> {
    connection.busy_timeout(Duration::from_secs(5))
        .map_err(RepositoryError::DatabaseFailure)?;

    connection.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;

        CREATE TABLE IF NOT EXISTS users (
            user_id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL COLLATE NOCASE UNIQUE,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS parking_floors (
            floor_id INTEGER PRIMARY KEY AUTOINCREMENT,
            floor_name TEXT NOT NULL UNIQUE,
            floor_number INTEGER NOT NULL UNIQUE,
            is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1))
        );

        CREATE TABLE IF NOT EXISTS parking_slots (
            slot_id INTEGER PRIMARY KEY AUTOINCREMENT,
            floor_id INTEGER NOT NULL,
            slot_number TEXT NOT NULL,
            vehicle_type TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'AVAILABLE'
                CHECK (status IN ('AVAILABLE', 'UNAVAILABLE')),
            FOREIGN KEY (floor_id) REFERENCES parking_floors(floor_id)
                ON UPDATE RESTRICT ON DELETE RESTRICT,
            UNIQUE (floor_id, slot_number)
        );

        CREATE TABLE IF NOT EXISTS vehicles (
            vehicle_id INTEGER PRIMARY KEY AUTOINCREMENT,
            registration_number TEXT NOT NULL UNIQUE,
            vehicle_type TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS parking_settings (
            setting_id INTEGER PRIMARY KEY CHECK (setting_id = 1),
            hourly_rate_paise INTEGER NOT NULL CHECK (hourly_rate_paise > 0),
            grace_period_minutes INTEGER NOT NULL DEFAULT 0 CHECK (grace_period_minutes >= 0)
        );

        CREATE TABLE IF NOT EXISTS parking_sessions (
            session_id INTEGER PRIMARY KEY AUTOINCREMENT,
            ticket_number TEXT NOT NULL UNIQUE,
            vehicle_id INTEGER NOT NULL,
            slot_id INTEGER NOT NULL,
            registered_by_user_id INTEGER NOT NULL,
            entry_time INTEGER NOT NULL,
            exit_time INTEGER,
            hourly_rate_snapshot_paise INTEGER NOT NULL CHECK (hourly_rate_snapshot_paise > 0),
            grace_period_minutes_snapshot INTEGER NOT NULL DEFAULT 0 CHECK (grace_period_minutes_snapshot >= 0),
            total_amount_paise INTEGER CHECK (total_amount_paise IS NULL OR total_amount_paise >= 0),
            status TEXT NOT NULL
                CHECK (status IN ('ACTIVE', 'AWAITING_PAYMENT', 'COMPLETED', 'CANCELLED')),
            FOREIGN KEY (vehicle_id) REFERENCES vehicles(vehicle_id) ON UPDATE RESTRICT ON DELETE RESTRICT,
            FOREIGN KEY (slot_id) REFERENCES parking_slots(slot_id) ON UPDATE RESTRICT ON DELETE RESTRICT,
            FOREIGN KEY (registered_by_user_id) REFERENCES users(user_id) ON UPDATE RESTRICT ON DELETE RESTRICT
        );

        -- Recreate these indexes so existing installations are upgraded from
        -- ACTIVE-only occupancy to ACTIVE + AWAITING_PAYMENT occupancy.
        DROP INDEX IF EXISTS unique_active_session_per_slot;
        DROP INDEX IF EXISTS unique_active_session_per_vehicle;
        CREATE UNIQUE INDEX unique_active_session_per_slot
            ON parking_sessions(slot_id)
            WHERE status IN ('ACTIVE', 'AWAITING_PAYMENT');
        CREATE UNIQUE INDEX unique_active_session_per_vehicle
            ON parking_sessions(vehicle_id)
            WHERE status IN ('ACTIVE', 'AWAITING_PAYMENT');

        CREATE TABLE IF NOT EXISTS payments (
            payment_id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL UNIQUE,
            amount_paise INTEGER NOT NULL CHECK (amount_paise >= 0),
            payment_method TEXT NOT NULL CHECK (payment_method IN ('UPI', 'NO_PAYMENT_REQUIRED')),
            transaction_reference TEXT,
            verified_by_user_id INTEGER NOT NULL,
            verified_at INTEGER NOT NULL,
            FOREIGN KEY (session_id) REFERENCES parking_sessions(session_id) ON UPDATE RESTRICT ON DELETE RESTRICT,
            FOREIGN KEY (verified_by_user_id) REFERENCES users(user_id) ON UPDATE RESTRICT ON DELETE RESTRICT,
            CHECK (
                (payment_method = 'UPI' AND amount_paise > 0
                 AND transaction_reference IS NOT NULL AND length(trim(transaction_reference)) > 0)
                OR
                (payment_method = 'NO_PAYMENT_REQUIRED' AND amount_paise = 0
                 AND transaction_reference IS NULL)
            )
        );

        CREATE UNIQUE INDEX IF NOT EXISTS unique_payment_transaction_reference
            ON payments(transaction_reference) WHERE transaction_reference IS NOT NULL;

        CREATE TABLE IF NOT EXISTS facility_availability_audit (
            audit_id INTEGER PRIMARY KEY AUTOINCREMENT,
            target_type TEXT NOT NULL CHECK (target_type IN ('FLOOR', 'SLOT')),
            target_id INTEGER NOT NULL,
            previous_available INTEGER NOT NULL CHECK (previous_available IN (0, 1)),
            new_available INTEGER NOT NULL CHECK (new_available IN (0, 1)),
            operator_id INTEGER NOT NULL,
            reason TEXT,
            changed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (operator_id) REFERENCES users(user_id)
                ON UPDATE RESTRICT ON DELETE RESTRICT
        );
        ",
    ).map_err(RepositoryError::DatabaseFailure)?;

    let has_grace_snapshot: i64 = connection.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('parking_sessions') WHERE name = 'grace_period_minutes_snapshot'",
        [],
        |row| row.get(0),
    ).map_err(RepositoryError::DatabaseFailure)?;
    if has_grace_snapshot == 0 {
        connection.execute_batch(
            "ALTER TABLE parking_sessions ADD COLUMN grace_period_minutes_snapshot INTEGER NOT NULL DEFAULT 0 CHECK (grace_period_minutes_snapshot >= 0);"
        ).map_err(RepositoryError::DatabaseFailure)?;
    }

    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_is_idempotent_and_keeps_existing_records() {
        let connection = Connection::open_in_memory().unwrap();

        initialize_database(&connection).unwrap();
        connection.execute(
            "INSERT INTO users (username, password_hash) VALUES ('operator', 'test-hash')",
            [],
        ).unwrap();

        initialize_database(&connection).unwrap();

        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM users WHERE username = 'operator'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn active_and_awaiting_payment_sessions_share_slot_uniqueness_constraint() {
        let connection = Connection::open_in_memory().unwrap();
        initialize_database(&connection).unwrap();

        // The schema's partial unique index must cover both occupied statuses.
        let index_sql: String = connection.query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'unique_active_session_per_slot'",
            [],
            |row| row.get(0),
        ).unwrap();

        assert!(index_sql.contains("'ACTIVE'"));
        assert!(index_sql.contains("'AWAITING_PAYMENT'"));
    }
}
