use rusqlite::{params, Connection};
use crate::{
    errors::repository_error::RepositoryError,
    models::operator::NewOperator,
    repository::interfaces::operator_repository::OperatorRepository,
};

pub struct SqliteOperatorRepository<'a> {
    connection: &'a Connection,
}

impl<'a> SqliteOperatorRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }
}

impl OperatorRepository for SqliteOperatorRepository<'_> {
    fn create(
        &self,
        operator: &NewOperator,
    ) -> Result<i64, RepositoryError> {
        match self.connection.execute(
            "INSERT INTO users (username, password_hash)
             VALUES (?1, ?2)",
            params![operator.username, operator.password_hash],
        ) {
            Ok(_) => Ok(self.connection.last_insert_rowid()),
            Err(rusqlite::Error::SqliteFailure(error, _))
                if error.extended_code
                    == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
            {
                Err(RepositoryError::DuplicateUsername)
            }
            Err(error) => Err(RepositoryError::DatabaseFailure(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "
            CREATE TABLE users (
                user_id INTEGER PRIMARY KEY AUTOINCREMENT,
                username TEXT NOT NULL COLLATE NOCASE UNIQUE,
                password_hash TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            ",
        ).unwrap();
        connection
    }

    #[test]
    fn creates_operator_successfully() {
        let connection = setup_connection();
        let repository = SqliteOperatorRepository::new(&connection);
        let operator = NewOperator {
            username: "balaji".to_string(),
            password_hash: "test-hash".to_string(),
        };

        assert_eq!(repository.create(&operator).unwrap(), 1);
    }

    #[test]
    fn rejects_duplicate_username_case_insensitively() {
        let connection = setup_connection();
        let repository = SqliteOperatorRepository::new(&connection);
        let first = NewOperator {
            username: "balaji".to_string(),
            password_hash: "hash-one".to_string(),
        };
        let second = NewOperator {
            username: "BALAJI".to_string(),
            password_hash: "hash-two".to_string(),
        };

        assert!(repository.create(&first).is_ok());
        assert!(matches!(
            repository.create(&second),
            Err(RepositoryError::DuplicateUsername)
        ));
    }
}
