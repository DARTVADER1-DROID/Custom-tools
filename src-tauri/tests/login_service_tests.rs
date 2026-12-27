//! Integration tests for operator login.
//!
//! Run with: cargo test --manifest-path src-tauri/Cargo.toml --test login_service_tests

use std::sync::atomic::{AtomicUsize, Ordering};

use parkwise_lib::{
    errors::{
        login_error::LoginError,
        password_error::PasswordError,
        repository_error::RepositoryError,
    },
    models::stored_user_credentials::StoredUserCredentials,
    repository::{
        implementations::sqlite_user_authentication_repository::SqliteUserAuthenticationRepository,
        interfaces::user_authentication_repository::UserAuthenticationRepository,
    },
    security::{
        implementations::{
            argon2_password_hasher::Argon2PasswordHasher,
            argon2_password_verifier::Argon2PasswordVerifier,
        },
        interfaces::{
            password_hasher::PasswordHasher,
            password_verifier::PasswordVerifier,
        },
    },
    services::login_service::LoginService,
};
use rusqlite::Connection;

const PASSWORD: &str = "CorrectHorseBatteryStaple123!";

struct FakeRepository {
    record: Option<StoredUserCredentials>,
    fail: bool,
    calls: AtomicUsize,
}

impl FakeRepository {
    fn with_record(record: Option<StoredUserCredentials>) -> Self {
        Self { record, fail: false, calls: AtomicUsize::new(0) }
    }

    fn failing() -> Self {
        Self { record: None, fail: true, calls: AtomicUsize::new(0) }
    }
}

impl UserAuthenticationRepository for &FakeRepository {
    fn find_by_username(
        &self,
        _username: &str,
    ) -> Result<Option<StoredUserCredentials>, RepositoryError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail {
            return Err(RepositoryError::DatabaseFailure(
                rusqlite::Error::InvalidQuery,
            ));
        }
        Ok(self.record.clone())
    }
}

struct FakeVerifier {
    expected_password: String,
    fail: bool,
}

impl PasswordVerifier for &FakeVerifier {
    fn verify(
        &self,
        password: &str,
        _password_hash: &str,
    ) -> Result<bool, PasswordError> {
        if self.fail {
            let error = password_hash::PasswordHash::new("malformed")
                .expect_err("test hash must be malformed");
            return Err(PasswordError::VerificationFailure(error));
        }
        Ok(password == self.expected_password)
    }
}

fn credentials() -> StoredUserCredentials {
    StoredUserCredentials {
        user_id: 73,
        username: "parkwise_operator".to_string(),
        password_hash: "encoded-test-hash".to_string(),
    }
}

#[test]
fn valid_credentials_return_safe_operator_identity() {
    let repository = FakeRepository::with_record(Some(credentials()));
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    let operator = service.login(" PARKWISE_OPERATOR ", PASSWORD).unwrap();

    assert_eq!(operator.user_id, 73);
    assert_eq!(operator.username, "parkwise_operator");
    assert!(!format!("{operator:?}").contains("encoded-test-hash"));
    assert!(!format!("{operator:?}").contains(PASSWORD));
}

#[test]
fn incorrect_password_returns_invalid_credentials() {
    let repository = FakeRepository::with_record(Some(credentials()));
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    assert!(matches!(
        service.login("parkwise_operator", "WrongPassword123!"),
        Err(LoginError::InvalidCredentials)
    ));
}

#[test]
fn nonexistent_username_returns_invalid_credentials() {
    let repository = FakeRepository::with_record(None);
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    assert!(matches!(
        service.login("unknown_operator", PASSWORD),
        Err(LoginError::InvalidCredentials)
    ));
}

#[test]
fn invalid_username_is_rejected_before_repository_access() {
    let repository = FakeRepository::with_record(Some(credentials()));
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    assert!(matches!(
        service.login("x", PASSWORD),
        Err(LoginError::InvalidCredentials)
    ));
    assert_eq!(repository.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn empty_password_is_rejected_before_repository_access() {
    let repository = FakeRepository::with_record(Some(credentials()));
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    assert!(matches!(
        service.login("parkwise_operator", ""),
        Err(LoginError::InvalidCredentials)
    ));
    assert_eq!(repository.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn password_is_not_trimmed_or_normalized() {
    let repository = FakeRepository::with_record(Some(credentials()));
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    assert!(matches!(
        service.login("parkwise_operator", &format!(" {PASSWORD} ")),
        Err(LoginError::InvalidCredentials)
    ));
}

#[test]
fn repository_failure_is_mapped_to_internal_login_error() {
    let repository = FakeRepository::failing();
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: false };
    let service = LoginService::new(&repository, &verifier);

    let error = service.login("parkwise_operator", PASSWORD).unwrap_err();

    assert!(matches!(error, LoginError::RepositoryFailure(_)));
    assert_eq!(
        error.user_message(),
        "Login could not be completed. Please try again."
    );
}

#[test]
fn malformed_stored_hash_is_reported_as_verification_failure() {
    let repository = FakeRepository::with_record(Some(credentials()));
    let verifier = FakeVerifier { expected_password: PASSWORD.to_string(), fail: true };
    let service = LoginService::new(&repository, &verifier);

    let error = service.login("parkwise_operator", PASSWORD).unwrap_err();

    assert!(matches!(error, LoginError::PasswordVerificationFailure(_)));
    assert_eq!(
        error.user_message(),
        "Login could not be completed. Please try again."
    );
}

#[test]
fn sqlite_repository_retrieves_credentials_case_insensitively() {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(
        "CREATE TABLE users (
            user_id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL COLLATE NOCASE UNIQUE,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        INSERT INTO users (username, password_hash)
        VALUES ('parkwise_operator', 'encoded-hash');"
    ).unwrap();

    let repository = SqliteUserAuthenticationRepository::new(&connection);
    let found = repository.find_by_username("PARKWISE_OPERATOR").unwrap().unwrap();

    assert_eq!(found.user_id, 1);
    assert_eq!(found.username, "parkwise_operator");
    assert_eq!(found.password_hash, "encoded-hash");
}

#[test]
fn sqlite_repository_returns_none_for_unknown_username() {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(
        "CREATE TABLE users (
            user_id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL COLLATE NOCASE UNIQUE,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );"
    ).unwrap();

    let repository = SqliteUserAuthenticationRepository::new(&connection);
    assert!(repository.find_by_username("missing_user").unwrap().is_none());
}

#[test]
fn sqlite_repository_maps_missing_table_to_database_failure() {
    let connection = Connection::open_in_memory().unwrap();
    let repository = SqliteUserAuthenticationRepository::new(&connection);

    assert!(matches!(
        repository.find_by_username("parkwise_operator"),
        Err(RepositoryError::DatabaseFailure(_))
    ));
}

#[test]
fn argon2_verifier_accepts_original_password_and_rejects_wrong_password() {
    let hasher = Argon2PasswordHasher::new().unwrap();
    let verifier = Argon2PasswordVerifier::new().unwrap();
    let encoded_hash = hasher.hash(PASSWORD).unwrap();

    assert!(verifier.verify(PASSWORD, &encoded_hash).unwrap());
    assert!(!verifier.verify("WrongPassword123!", &encoded_hash).unwrap());
}

#[test]
fn argon2_verifier_rejects_malformed_encoded_hash() {
    let verifier = Argon2PasswordVerifier::new().unwrap();

    assert!(matches!(
        verifier.verify(PASSWORD, "not-a-valid-argon2-hash"),
        Err(PasswordError::VerificationFailure(_))
    ));
}

#[test]
fn login_service_authenticates_against_real_sqlite_and_argon2_components() {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(
        "CREATE TABLE users (
            user_id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL COLLATE NOCASE UNIQUE,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );"
    ).unwrap();

    let hasher = Argon2PasswordHasher::new().unwrap();
    let encoded_hash = hasher.hash(PASSWORD).unwrap();
    connection.execute(
        "INSERT INTO users (username, password_hash) VALUES (?1, ?2)",
        rusqlite::params!["parkwise_operator", encoded_hash],
    ).unwrap();

    let repository = SqliteUserAuthenticationRepository::new(&connection);
    let verifier = Argon2PasswordVerifier::new().unwrap();
    let service = LoginService::new(repository, verifier);

    let operator = service.login("PARKWISE_OPERATOR", PASSWORD).unwrap();
    assert_eq!(operator.user_id, 1);
    assert_eq!(operator.username, "parkwise_operator");

    assert!(matches!(
        service.login("parkwise_operator", "WrongPassword123!"),
        Err(LoginError::InvalidCredentials)
    ));
}
