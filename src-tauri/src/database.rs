use std::time::Duration;

use rusqlite::Connection;

use crate::errors::repository_error::RepositoryError;

/// Configures SQLite and creates the initial ParkWise persistence schema.
///
/// The hourly tariff is deliberately not seeded: an operator must configure
/// it before the first vehicle can be checked in.
pub fn initialize_database(
    connection: &Connection,
) -> Result<(), RepositoryError> {
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(RepositoryError::DatabaseFailure)?;

    connection
        .execute_batch(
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
                is_active INTEGER NOT NULL DEFAULT 1
                    CHECK (is_active IN (0, 1))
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
                grace_period_minutes INTEGER NOT NULL DEFAULT 0
                    CHECK (grace_period_minutes >= 0)
            );

            CREATE TABLE IF NOT EXISTS parking_sessions (
                session_id INTEGER PRIMARY KEY AUTOINCREMENT,
                ticket_number TEXT NOT NULL UNIQUE,
                vehicle_id INTEGER NOT NULL,
                slot_id INTEGER NOT NULL,
                registered_by_user_id INTEGER NOT NULL,
                entry_time INTEGER NOT NULL,
                exit_time INTEGER,
                hourly_rate_snapshot_paise INTEGER NOT NULL
                    CHECK (hourly_rate_snapshot_paise > 0),
                total_amount_paise INTEGER
                    CHECK (total_amount_paise IS NULL OR total_amount_paise >= 0),
                status TEXT NOT NULL
                    CHECK (status IN ('ACTIVE', 'AWAITING_PAYMENT', 'COMPLETED', 'CANCELLED')),
                FOREIGN KEY (vehicle_id) REFERENCES vehicles(vehicle_id)
                    ON UPDATE RESTRICT ON DELETE RESTRICT,
                FOREIGN KEY (slot_id) REFERENCES parking_slots(slot_id)
                    ON UPDATE RESTRICT ON DELETE RESTRICT,
                FOREIGN KEY (registered_by_user_id) REFERENCES users(user_id)
                    ON UPDATE RESTRICT ON DELETE RESTRICT
            );

            CREATE UNIQUE INDEX IF NOT EXISTS unique_active_session_per_slot
                ON parking_sessions(slot_id)
                WHERE status = 'ACTIVE';

            CREATE UNIQUE INDEX IF NOT EXISTS unique_active_session_per_vehicle
                ON parking_sessions(vehicle_id)
                WHERE status = 'ACTIVE';

            CREATE TABLE IF NOT EXISTS payments (
                payment_id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL UNIQUE,
                amount_paise INTEGER NOT NULL CHECK (amount_paise >= 0),
                payment_method TEXT NOT NULL
                    CHECK (payment_method IN ('UPI', 'NO_PAYMENT_REQUIRED')),
                transaction_reference TEXT,
                verified_by_user_id INTEGER NOT NULL,
                verified_at INTEGER NOT NULL,
                FOREIGN KEY (session_id) REFERENCES parking_sessions(session_id)
                    ON UPDATE RESTRICT ON DELETE RESTRICT,
                FOREIGN KEY (verified_by_user_id) REFERENCES users(user_id)
                    ON UPDATE RESTRICT ON DELETE RESTRICT,
                CHECK (
                    (
                        payment_method = 'UPI'
                        AND amount_paise > 0
                        AND transaction_reference IS NOT NULL
                        AND length(trim(transaction_reference)) > 0
                    )
                    OR
                    (
                        payment_method = 'NO_PAYMENT_REQUIRED'
                        AND amount_paise = 0
                        AND transaction_reference IS NULL
                    )
                )
            );

            CREATE UNIQUE INDEX IF NOT EXISTS unique_payment_transaction_reference
                ON payments(transaction_reference)
                WHERE transaction_reference IS NOT NULL;
            ",
        )
        .map_err(RepositoryError::DatabaseFailure)?;

    Ok(())
}
