//! Integration tests for operator-verified payment confirmation.
//!
//! Run with:
//! cargo test --manifest-path src-tauri/Cargo.toml --test payment_service_tests

use parkwise_lib::{
    database::initialize_database,
    errors::payment_error::PaymentError,
    models::{
        operator::Operator,
        payment::{ConfirmPaymentRequest, PaymentMethod},
    },
    repository::implementations::sqlite_payment_repository::SqlitePaymentRepository,
    services::payment_service::PaymentService,
};
use rusqlite::{params, Connection};

fn setup_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    initialize_database(&connection).unwrap();

    connection.execute(
        "INSERT INTO users (username, password_hash)
         VALUES ('attendant', 'test-hash')",
        [],
    ).unwrap();

    connection.execute(
        "INSERT INTO parking_floors (floor_name, floor_number, is_active)
         VALUES ('Ground Floor', 0, 1)",
        [],
    ).unwrap();

    connection.execute(
        "INSERT INTO parking_slots (floor_id, slot_number, vehicle_type, status)
         VALUES (1, 'G-01', 'CAR', 'AVAILABLE')",
        [],
    ).unwrap();

    connection
}

fn create_awaiting_session(
    connection: &Connection,
    registration_number: &str,
    amount_paise: i64,
) -> i64 {
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type)
         VALUES (?1, 'CAR')",
        params![registration_number],
    ).unwrap();

    let vehicle_id = connection.last_insert_rowid();

    connection.execute(
        "INSERT INTO parking_sessions (
            ticket_number,
            vehicle_id,
            slot_id,
            registered_by_user_id,
            entry_time,
            exit_time,
            hourly_rate_snapshot_paise,
            total_amount_paise,
            status
        )
        VALUES (?1, ?2, 1, 1, 1000, 2000, 6000, ?3, 'AWAITING_PAYMENT')",
        params![format!("PW-TEST-{registration_number}"), vehicle_id, amount_paise],
    ).unwrap();

    connection.last_insert_rowid()
}

fn operator() -> Operator {
    Operator {
        user_id: 1,
        username: "attendant".to_string(),
    }
}

fn upi_request(session_id: i64, amount_paise: i64, reference: &str) -> ConfirmPaymentRequest {
    ConfirmPaymentRequest {
        session_id,
        amount_paise,
        payment_method: PaymentMethod::Upi,
        transaction_reference: Some(reference.to_string()),
    }
}

fn no_payment_request(session_id: i64) -> ConfirmPaymentRequest {
    ConfirmPaymentRequest {
        session_id,
        amount_paise: 0,
        payment_method: PaymentMethod::NoPaymentRequired,
        transaction_reference: None,
    }
}

fn service<'a>(
    connection: &'a mut Connection,
) -> PaymentService<SqlitePaymentRepository<'a>> {
    PaymentService::new(SqlitePaymentRepository::new(connection))
}

#[test]
fn valid_upi_confirmation_records_payment_and_completes_session() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1001", 2500);

    let receipt = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "UPI-REF-1001"), &operator())
        .unwrap();

    assert_eq!(receipt.session_id, session_id);
    assert_eq!(receipt.amount_paise, 2500);
    assert_eq!(receipt.payment_method, "UPI");
    assert_eq!(receipt.transaction_reference.as_deref(), Some("UPI-REF-1001"));
    assert_eq!(receipt.verified_by_user_id, 1);
    assert!(receipt.verified_at > 0);

    let status: String = connection.query_row(
        "SELECT status FROM parking_sessions WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    ).unwrap();
    let payment_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM payments WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    ).unwrap();

    assert_eq!(status, "COMPLETED");
    assert_eq!(payment_count, 1);
}

#[test]
fn zero_amount_session_can_be_completed_without_payment_transaction() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1002", 0);

    let receipt = service(&mut connection)
        .confirm_payment(no_payment_request(session_id), &operator())
        .unwrap();

    assert_eq!(receipt.amount_paise, 0);
    assert_eq!(receipt.payment_method, "NO_PAYMENT_REQUIRED");

    let status: String = connection.query_row(
        "SELECT status FROM parking_sessions WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    ).unwrap();
    assert_eq!(status, "COMPLETED");
}

#[test]
fn unknown_session_is_rejected() {
    let mut connection = setup_database();

    let result = service(&mut connection)
        .confirm_payment(upi_request(999, 2500, "UPI-REF-1003"), &operator());

    assert!(matches!(result, Err(PaymentError::SessionNotFound)));
}

#[test]
fn active_session_is_rejected() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1004", 2500);
    connection.execute(
        "UPDATE parking_sessions SET status = 'ACTIVE', exit_time = NULL,
         total_amount_paise = NULL WHERE session_id = ?1",
        params![session_id],
    ).unwrap();

    let result = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "UPI-REF-1004"), &operator());

    assert!(matches!(result, Err(PaymentError::SessionNotAwaitingPayment)));
}

#[test]
fn amount_mismatch_is_rejected_without_writing_payment() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1005", 2500);

    let result = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2400, "UPI-REF-1005"), &operator());

    assert!(matches!(result, Err(PaymentError::PaymentAmountMismatch)));

    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM payments WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn duplicate_confirmation_is_rejected() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1006", 2500);

    service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "UPI-REF-1006"), &operator())
        .unwrap();

    let result = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "UPI-REF-1006"), &operator());

    assert!(matches!(result, Err(PaymentError::PaymentAlreadyRecorded)));
}

#[test]
fn duplicate_transaction_reference_across_sessions_is_rejected() {
    let mut connection = setup_database();
    let first = create_awaiting_session(&connection, "TN10AA1007", 2500);

    service(&mut connection)
        .confirm_payment(upi_request(first, 2500, "UPI-SHARED-REF"), &operator())
        .unwrap();

    // The first session is now COMPLETED and has released its slot, so the
    // second session can validly reuse slot 1 under the occupancy constraint.
    let second = create_awaiting_session(&connection, "TN10AA1008", 2500);

    let result = service(&mut connection)
        .confirm_payment(upi_request(second, 2500, "UPI-SHARED-REF"), &operator());

    assert!(matches!(result, Err(PaymentError::DuplicateTransactionReference)));
}

#[test]
fn unauthenticated_operator_is_rejected() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1009", 2500);
    let invalid_operator = Operator {
        user_id: 0,
        username: "nobody".to_string(),
    };

    let result = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "UPI-REF-1009"), &invalid_operator);

    assert!(matches!(result, Err(PaymentError::UnauthenticatedOperator)));
}

#[test]
fn invalid_upi_reference_is_rejected_before_database_write() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1010", 2500);

    let result = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "  "), &operator());

    assert!(matches!(result, Err(PaymentError::InvalidTransactionReference)));
}

#[test]
fn rollback_removes_payment_when_session_update_fails() {
    let mut connection = setup_database();
    let session_id = create_awaiting_session(&connection, "TN10AA1011", 2500);

    connection.execute_batch(
        "CREATE TRIGGER reject_session_completion
         BEFORE UPDATE OF status ON parking_sessions
         WHEN NEW.status = 'COMPLETED'
         BEGIN
             SELECT RAISE(ABORT, 'test completion failure');
         END;",
    ).unwrap();

    let result = service(&mut connection)
        .confirm_payment(upi_request(session_id, 2500, "UPI-REF-1011"), &operator());

    assert!(matches!(result, Err(PaymentError::RepositoryFailure(_))));

    let payment_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM payments WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    ).unwrap();
    let status: String = connection.query_row(
        "SELECT status FROM parking_sessions WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    ).unwrap();

    assert_eq!(payment_count, 0);
    assert_eq!(status, "AWAITING_PAYMENT");
}
