use std::time::Duration;
use rusqlite::Connection;
use crate::errors::repository_error::RepositoryError;

/// Configure the SQLite connection and initialize the operator account table.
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
            ",
        )
        .map_err(RepositoryError::DatabaseFailure)?;

    Ok(())
}
