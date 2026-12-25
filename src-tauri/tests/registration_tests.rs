//! Integration tests for the operator registration use case.
//!
//! Run with: cargo test --manifest-path src-tauri/Cargo.toml --test registration_tests
//!
//! These tests exercise the public registration service boundary. Test doubles
//! make failure paths deterministic; SQLite and Argon2 are exercised where
//! their real behavior is important.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};

use parkwise_lib::{
    domain::rules::operator_registration_rules::{
        normalize_username,
        validate_password,
    },
    errors::{
        password_error::PasswordError,
        registration_error::RegistrationError,
        repository_error::RepositoryError,
    },
    models::operator::NewOperator,
    repository::interfaces::operator_repository::OperatorRepository,
    security::{
        implementations::argon2_password_hasher::Argon2PasswordHasher,
        interfaces::password_hasher::PasswordHasher,
    },
    services::registration_service::RegistrationService,
};

use rusqlite::{Connection, params};

// -----------------------------------------------------------------------------
// Test doubles
// -----------------------------------------------------------------------------

#[derive(Default)]
struct RecordingRepository {
    calls: AtomicUsize,
    inserted: Mutex<Vec<(String, String)>>,
    outcome: RepositoryOutcome,
}

#[derive(Default, Clone, Copy)]
enum RepositoryOutcome {
    #[default]
    Success,
    DuplicateUsername,
    DatabaseFailure,
}

impl RecordingRepository {
    fn with_outcome(outcome: RepositoryOutcome) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            inserted: Mutex::new(Vec::new()),
            outcome,
        }
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl OperatorRepository for RecordingRepository {
    fn create(&self, operator: &NewOperator) -> Result<i64, RepositoryError> {
        self.calls.fetch_add(1, Ordering::SeqCst);

        match self.outcome {
            RepositoryOutcome::Success => {
                self.inserted.lock().unwrap().push((
                    operator.username.clone(),
                    operator.password_hash.clone(),
                ));
                Ok(42)
            }
            RepositoryOutcome::DuplicateUsername => {
                Err(RepositoryError::DuplicateUsername)
            }
            RepositoryOutcome::DatabaseFailure => {
                Err(RepositoryError::DatabaseFailure(
                    rusqlite::Error::InvalidQuery,
                ))
            }
        }
    }
}

// The service owns its dependencies; these reference implementations let
// tests inspect the recording doubles after the service has been constructed.
impl OperatorRepository for &RecordingRepository {
    fn create(&self, operator: &NewOperator) -> Result<i64, RepositoryError> {
        (*self).create(operator)
    }
}

#[derive(Default)]
struct RecordingHasher {
    calls: AtomicUsize,
}

impl PasswordHasher for RecordingHasher {
    fn hash(&self, password: &str) -> Result<String, PasswordError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(format!("test-hash:{password}"))
    }
}

impl PasswordHasher for &RecordingHasher {
    fn hash(&self, password: &str) -> Result<String, PasswordError> {
        (*self).hash(password)
    }
}

struct FailingHasher;

impl PasswordHasher for FailingHasher {
    fn hash(&self, _password: &str) -> Result<String, PasswordError> {
        let error = argon2::Params::new(0, 2, 1, None)
            .expect_err("zero memory cost must be rejected");
        Err(PasswordError::ConfigurationFailure(error))
    }
}

fn valid_password() -> &'static str {
    "CorrectHorseBatteryStaple123!"
}

// -----------------------------------------------------------------------------
// Username validation and normalization
// -----------------------------------------------------------------------------

#[test]
fn username_is_trimmed_and_normalized_to_lowercase() {
    assert_eq!(normalize_username("  Balaji_01  ").unwrap(), "balaji_01");
}

#[test]
fn username_minimum_length_is_inclusive() {
    assert_eq!(normalize_username("abc").unwrap(), "abc");
}

#[test]
fn username_maximum_length_is_inclusive() {
    let username = "a".repeat(30);
    assert_eq!(normalize_username(&username).unwrap(), username);
}

#[test]
fn username_shorter_than_minimum_is_rejected() {
    assert!(matches!(
        normalize_username("ab"),
        Err(RegistrationError::InvalidUsernameLength)
    ));
}

#[test]
fn username_longer_than_maximum_is_rejected() {
    let username = "a".repeat(31);
    assert!(matches!(
        normalize_username(&username),
        Err(RegistrationError::InvalidUsernameLength)
    ));
}

#[test]
fn empty_username_is_rejected() {
    assert!(matches!(
        normalize_username(""),
        Err(RegistrationError::EmptyUsername)
    ));
}

#[test]
fn whitespace_only_username_is_rejected() {
    for username in [" ", "   ", "\t", "\n", " \t\n "] {
        assert!(matches!(
            normalize_username(username),
            Err(RegistrationError::EmptyUsername)
        ));
    }
}

#[test]
fn allowed_username_characters_are_accepted() {
    assert_eq!(normalize_username("User_123-abc").unwrap(), "user_123-abc");
}

#[test]
fn punctuation_and_whitespace_inside_username_are_rejected() {
    for username in ["user.name", "user name", "user@name", "user/name", "user:name"] {
        assert!(matches!(
            normalize_username(username),
            Err(RegistrationError::InvalidUsernameCharacters)
        ), "unexpectedly accepted {username:?}");
    }
}

#[test]
fn non_ascii_username_is_rejected() {
    for username in ["josé", "用户123", "пользователь"] {
        assert!(matches!(
            normalize_username(username),
            Err(RegistrationError::InvalidUsernameCharacters)
        ), "unexpectedly accepted {username:?}");
    }
}

#[test]
fn username_case_variants_normalize_to_the_same_value() {
    assert_eq!(normalize_username("PARKWISE_01").unwrap(),
               normalize_username("parkwise_01").unwrap());
}

// -----------------------------------------------------------------------------
// Password validation
// -----------------------------------------------------------------------------

#[test]
fn empty_password_is_rejected() {
    assert!(matches!(
        validate_password(""),
        Err(RegistrationError::EmptyPassword)
    ));
}

#[test]
fn password_of_eleven_characters_is_rejected() {
    assert!(matches!(
        validate_password("a".repeat(11).as_str()),
        Err(RegistrationError::WeakPassword)
    ));
}

#[test]
fn password_of_twelve_characters_is_accepted() {
    assert!(validate_password("a".repeat(12).as_str()).is_ok());
}

#[test]
fn password_of_128_characters_is_accepted() {
    assert!(validate_password("a".repeat(128).as_str()).is_ok());
}

#[test]
fn password_of_129_characters_is_rejected() {
    assert!(matches!(
        validate_password("a".repeat(129).as_str()),
        Err(RegistrationError::PasswordTooLong)
    ));
}

#[test]
fn password_validation_counts_unicode_characters_not_utf8_bytes() {
    // Twelve Unicode scalar values; more than twelve UTF-8 bytes.
    assert!(validate_password("é".repeat(12).as_str()).is_ok());
}

#[test]
fn whitespace_password_is_not_silently_trimmed() {
    // Current policy is length-based. This test makes that behavior explicit.
    assert!(validate_password("            ").is_ok());
}

#[test]
fn password_with_embedded_nul_is_currently_length_valid() {
    // This is a regression guard against accidental C-string truncation.
    assert!(validate_password("abc\0defghijk").is_ok());
}

// -----------------------------------------------------------------------------
// Registration service orchestration
// -----------------------------------------------------------------------------

#[test]
fn registration_returns_only_safe_operator_identity() {
    let repository = RecordingRepository::default();
    let hasher = RecordingHasher::default();
    let service = RegistrationService::new(&repository, &hasher);

    let result = service.register("  Balaji_01 ", valid_password()).unwrap();

    assert_eq!(result.user_id, 42);
    assert_eq!(result.username, "balaji_01");
    assert_eq!(repository.call_count(), 1);
    assert_eq!(hasher.calls.load(Ordering::SeqCst), 1);
    assert!(!format!("{result:?}").contains(valid_password()));
    assert!(!format!("{result:?}").contains("test-hash:"));
}

#[test]
fn service_persists_normalized_username_and_hash_not_plaintext_password() {
    let repository = RecordingRepository::default();
    let hasher = RecordingHasher::default();
    let service = RegistrationService::new(&repository, &hasher);
    let password = valid_password();

    service.register("  PARKWISE_01 ", password).unwrap();

    let inserted = repository.inserted.lock().unwrap();
    assert_eq!(inserted.len(), 1);
    assert_eq!(inserted[0].0, "parkwise_01");
    assert_ne!(inserted[0].1, password);
    assert!(inserted[0].1.starts_with("test-hash:"));
}

#[test]
fn invalid_username_stops_before_hashing_or_database_access() {
    let repository = RecordingRepository::default();
    let hasher = RecordingHasher::default();
    let service = RegistrationService::new(&repository, &hasher);

    let result = service.register("x", valid_password());

    assert!(matches!(
        result,
        Err(RegistrationError::InvalidUsernameLength)
    ));
    assert_eq!(hasher.calls.load(Ordering::SeqCst), 0);
    assert_eq!(repository.call_count(), 0);
}

#[test]
fn invalid_password_stops_before_hashing_or_database_access() {
    let repository = RecordingRepository::default();
    let hasher = RecordingHasher::default();
    let service = RegistrationService::new(&repository, &hasher);

    let result = service.register("valid_user", "short");

    assert!(matches!(result, Err(RegistrationError::WeakPassword)));
    assert_eq!(hasher.calls.load(Ordering::SeqCst), 0);
    assert_eq!(repository.call_count(), 0);
}

#[test]
fn duplicate_username_is_mapped_to_registration_error() {
    let repository = RecordingRepository::with_outcome(
        RepositoryOutcome::DuplicateUsername,
    );
    let service = RegistrationService::new(&repository, RecordingHasher::default());

    assert!(matches!(
        service.register("existing_user", valid_password()),
        Err(RegistrationError::UsernameAlreadyExists)
    ));
    assert_eq!(repository.call_count(), 1);
}

#[test]
fn database_failure_is_mapped_to_safe_registration_error() {
    let repository = RecordingRepository::with_outcome(
        RepositoryOutcome::DatabaseFailure,
    );
    let service = RegistrationService::new(&repository, RecordingHasher::default());

    let error = service.register("valid_user", valid_password()).unwrap_err();

    assert!(matches!(error, RegistrationError::RepositoryFailure(_)));
    assert_eq!(
        error.user_message(),
        "Registration could not be completed. Please try again."
    );
}

#[test]
fn password_hashing_failure_prevents_database_write() {
    let repository = RecordingRepository::default();
    let service = RegistrationService::new(&repository, FailingHasher);

    assert!(matches!(
        service.register("valid_user", valid_password()),
        Err(RegistrationError::PasswordHashFailure(_))
    ));
    assert_eq!(repository.call_count(), 0);
}

#[test]
fn duplicate_registration_does_not_return_a_success_identity() {
    let repository = RecordingRepository::with_outcome(
        RepositoryOutcome::DuplicateUsername,
    );
    let service = RegistrationService::new(&repository, RecordingHasher::default());

    let result = service.register("same_user", valid_password());
    assert!(result.is_err());
}

// -----------------------------------------------------------------------------
// Real SQLite repository behavior
// -----------------------------------------------------------------------------

fn sqlite_connection_with_users_table() -> Connection {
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
fn sqlite_persists_a_valid_operator() {
    let connection = sqlite_connection_with_users_table();
    let repository = parkwise_lib::repository::implementations::sqlite_operator_repository::SqliteOperatorRepository::new(&connection);
    let operator = NewOperator {
        username: "parkwise_user".to_string(),
        password_hash: "encoded-test-hash".to_string(),
    };

    assert_eq!(repository.create(&operator).unwrap(), 1);

    let row: (i64, String, String) = connection.query_row(
        "SELECT user_id, username, password_hash FROM users WHERE username = ?1",
        params!["parkwise_user"],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).unwrap();

    assert_eq!(row, (1, "parkwise_user".to_string(), "encoded-test-hash".to_string()));
}

#[test]
fn sqlite_unique_constraint_rejects_duplicate_username_case_insensitively() {
    let connection = sqlite_connection_with_users_table();
    let repository = parkwise_lib::repository::implementations::sqlite_operator_repository::SqliteOperatorRepository::new(&connection);

    let first = NewOperator {
        username: "parkwise_user".to_string(),
        password_hash: "hash-one".to_string(),
    };
    let second = NewOperator {
        username: "PARKWISE_USER".to_string(),
        password_hash: "hash-two".to_string(),
    };

    assert!(repository.create(&first).is_ok());
    assert!(matches!(
        repository.create(&second),
        Err(RepositoryError::DuplicateUsername)
    ));

    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM users",
        [],
        |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 1);
}

#[test]
fn sqlite_missing_table_returns_database_failure_instead_of_panicking() {
    let connection = Connection::open_in_memory().unwrap();
    let repository = parkwise_lib::repository::implementations::sqlite_operator_repository::SqliteOperatorRepository::new(&connection);
    let operator = NewOperator {
        username: "parkwise_user".to_string(),
        password_hash: "encoded-test-hash".to_string(),
    };

    assert!(matches!(
        repository.create(&operator),
        Err(RepositoryError::DatabaseFailure(_))
    ));
}

// -----------------------------------------------------------------------------
// Real Argon2 password hashing behavior
// -----------------------------------------------------------------------------

#[test]
fn argon2_hash_is_encoded_and_does_not_equal_plaintext() {
    let hasher = Argon2PasswordHasher::new().unwrap();
    let password = valid_password();
    let hash = hasher.hash(password).unwrap();

    assert!(hash.starts_with("$argon2id$"));
    assert_ne!(hash, password);
}

#[test]
fn argon2_uses_a_fresh_salt_for_each_hash() {
    let hasher = Argon2PasswordHasher::new().unwrap();
    let first = hasher.hash(valid_password()).unwrap();
    let second = hasher.hash(valid_password()).unwrap();

    assert_ne!(first, second);
}

#[test]
fn argon2_hash_can_be_verified_against_the_original_password() {
    use password_hash::{PasswordHash, PasswordVerifier};

    let hasher = Argon2PasswordHasher::new().unwrap();
    let password = valid_password();
    let encoded_hash = hasher.hash(password).unwrap();
    let parsed_hash = PasswordHash::new(&encoded_hash).unwrap();

    argon2::Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .expect("the original password must verify");
}

#[test]
fn argon2_hash_does_not_verify_for_a_different_password() {
    use password_hash::{PasswordHash, PasswordVerifier};

    let hasher = Argon2PasswordHasher::new().unwrap();
    let encoded_hash = hasher.hash(valid_password()).unwrap();
    let parsed_hash = PasswordHash::new(&encoded_hash).unwrap();

    assert!(argon2::Argon2::default()
        .verify_password(b"DefinitelyNotTheOriginalPassword", &parsed_hash)
        .is_err());
}
