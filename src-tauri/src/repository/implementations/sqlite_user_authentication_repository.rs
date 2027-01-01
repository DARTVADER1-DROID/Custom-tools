use rusqlite::{Connection, OptionalExtension, params};

use crate::{
    errors::repository_error::RepositoryError,
    models::stored_user_credentials::StoredUserCredentials,
    repository::interfaces::user_authentication_repository::UserAuthenticationRepository,
};

/// SQLite implementation backed by the existing ParkWise users table.
pub struct SqliteUserAuthenticationRepository<'a> {
    connection: &'a Connection,
}

impl<'a> SqliteUserAuthenticationRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }
}

impl UserAuthenticationRepository for SqliteUserAuthenticationRepository<'_> {
    fn find_by_username(
        &self,
        username: &str,
    ) -> Result<Option<StoredUserCredentials>, RepositoryError> {
        self.connection
            .query_row(
                "SELECT user_id, username, password_hash
                 FROM users
                 WHERE username = ?1
                 LIMIT 1",
                params![username],
                |row| {
                    Ok(StoredUserCredentials {
                        user_id: row.get(0)?,
                        username: row.get(1)?,
                        password_hash: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(RepositoryError::DatabaseFailure)
    }
}
