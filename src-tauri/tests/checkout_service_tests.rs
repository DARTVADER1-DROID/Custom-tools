use std::time::{SystemTime, UNIX_EPOCH};

use parkwise_lib::{
    database::initialize_database,
    errors::checkout_error::CheckoutError,
    models::operator::Operator,
    repository::implementations::sqlite_checkout_repository::SqliteCheckoutRepository,
    services::checkout_service::CheckoutService,
};
use rusqlite::{params, Connection};

fn setup() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    initialize_database(&db).unwrap();
    db.execute(
        "INSERT INTO users (username,password_hash) VALUES ('attendant','hash')",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO parking_floors (floor_name,floor_number) VALUES ('Ground',0)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO parking_slots (floor_id,slot_number,vehicle_type) VALUES (1,'G-01','CAR')",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO parking_settings (setting_id,hourly_rate_paise,grace_period_minutes) VALUES (1,6000,10)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO vehicles (registration_number,vehicle_type) VALUES ('TN10AA1234','CAR')",
        [],
    )
    .unwrap();

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    db.execute(
        "INSERT INTO parking_sessions
         (ticket_number,vehicle_id,slot_id,registered_by_user_id,entry_time,
          hourly_rate_snapshot_paise,grace_period_minutes_snapshot,status)
         VALUES ('PW-CHECKOUT-1',1,1,1,?1,6000,10,'ACTIVE')",
        params![now - 3_660],
    )
    .unwrap();

    db
}

fn operator() -> Operator {
    Operator {
        user_id: 1,
        username: "attendant".into(),
    }
}

fn service<'a>(
    db: &'a mut Connection,
) -> CheckoutService<SqliteCheckoutRepository<'a>> {
    CheckoutService::new(SqliteCheckoutRepository::new(db))
}

#[test]
fn prepares_checkout_using_snapshot_and_rounds_partial_billable_hour_up() {
    let mut db = setup();
    let quote = service(&mut db)
        .prepare_checkout("tn 10 aa 1234", &operator())
        .unwrap();

    assert_eq!(quote.registration_number, "TN10AA1234");
    assert_eq!(quote.ticket_number, "PW-CHECKOUT-1");
    assert_eq!(quote.grace_period_minutes, 10);
    assert_eq!(quote.billable_hours, 1);
    assert_eq!(quote.amount_paise, 6_000);

    let status: String = db
        .query_row(
            "SELECT status FROM parking_sessions WHERE session_id=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "AWAITING_PAYMENT");
}

#[test]
fn checkout_is_idempotent_and_does_not_reset_exit_time_or_amount() {
    let mut db = setup();
    let first = service(&mut db)
        .prepare_checkout("TN10AA1234", &operator())
        .unwrap();
    let second = service(&mut db)
        .prepare_checkout("TN10AA1234", &operator())
        .unwrap();
    assert_eq!(first, second);
}

#[test]
fn checkout_keeps_slot_and_vehicle_occupied_until_payment_confirmation() {
    let mut db = setup();
    service(&mut db)
        .prepare_checkout("TN10AA1234", &operator())
        .unwrap();

    let occupied: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM parking_sessions
             WHERE slot_id=1 AND status IN ('ACTIVE','AWAITING_PAYMENT')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(occupied, 1);
}

#[test]
fn uses_zero_payment_when_duration_is_inside_grace_period() {
    let mut db = setup();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    db.execute(
        "UPDATE parking_sessions
         SET entry_time=?1, hourly_rate_snapshot_paise=6000,
             grace_period_minutes_snapshot=1440, total_amount_paise=NULL
         WHERE session_id=1",
        params![now - 120],
    )
    .unwrap();

    let quote = service(&mut db)
        .prepare_checkout("TN10AA1234", &operator())
        .unwrap();

    assert_eq!(quote.duration_seconds, 120);
    assert_eq!(quote.grace_period_minutes, 1_440);
    assert_eq!(quote.billable_seconds, 0);
    assert_eq!(quote.billable_hours, 0);
    assert_eq!(quote.amount_paise, 0);

    let (status, persisted_exit, persisted_amount): (String, i64, i64) = db
        .query_row(
            "SELECT status, exit_time, total_amount_paise
             FROM parking_sessions WHERE session_id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();

    assert_eq!(status, "AWAITING_PAYMENT");
    assert!(persisted_exit >= now);
    assert_eq!(persisted_amount, 0);
}

#[test]
fn settings_changes_do_not_reprice_an_already_parked_vehicle() {
    let mut db = setup();
    db.execute(
        "UPDATE parking_settings
         SET hourly_rate_paise=9900,grace_period_minutes=0 WHERE setting_id=1",
        [],
    )
    .unwrap();

    let quote = service(&mut db)
        .prepare_checkout("TN10AA1234", &operator())
        .unwrap();
    assert_eq!(quote.hourly_rate_paise, 6_000);
    assert_eq!(quote.grace_period_minutes, 10);
}

#[test]
fn rejects_vehicle_without_an_active_or_awaiting_payment_session() {
    let mut db = setup();
    let result = service(&mut db).prepare_checkout("TN99ZZ9999", &operator());
    assert!(matches!(result, Err(CheckoutError::SessionNotFound)));
}

#[test]
fn rejects_invalid_registration_number_and_unauthenticated_operator() {
    let mut db = setup();
    assert!(matches!(
        service(&mut db).prepare_checkout("   ", &operator()),
        Err(CheckoutError::InvalidRegistrationNumber)
    ));

    let nobody = Operator {
        user_id: 0,
        username: "nobody".into(),
    };
    assert!(matches!(
        service(&mut db).prepare_checkout("TN10AA1234", &nobody),
        Err(CheckoutError::UnauthenticatedOperator)
    ));
}

#[test]
fn prepared_checkout_can_be_confirmed_by_existing_payment_service() {
    use parkwise_lib::{
        models::payment::{ConfirmPaymentRequest, PaymentMethod},
        repository::implementations::sqlite_payment_repository::SqlitePaymentRepository,
        services::payment_service::PaymentService,
    };

    let mut db = setup();
    let quote = service(&mut db)
        .prepare_checkout("TN10AA1234", &operator())
        .unwrap();

    let receipt = PaymentService::new(SqlitePaymentRepository::new(&mut db))
        .confirm_payment(
            ConfirmPaymentRequest {
                session_id: quote.session_id,
                amount_paise: quote.amount_paise,
                payment_method: if quote.amount_paise == 0 {
                    PaymentMethod::NoPaymentRequired
                } else {
                    PaymentMethod::Upi
                },
                transaction_reference: if quote.amount_paise == 0 {
                    None
                } else {
                    Some("TEST-REF-1".into())
                },
            },
            &operator(),
        )
        .unwrap();

    assert_eq!(receipt.session_id, quote.session_id);
}
