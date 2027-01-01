//! Integration tests for automatic and manual vehicle check-in.
//!
//! Run with: cargo test --manifest-path src-tauri/Cargo.toml --test check_in_service_tests

use parkwise_lib::{
    database::initialize_database,
    errors::check_in_error::CheckInError,
    models::{
        check_in::{CheckInRequest, SlotSelection},
        operator::Operator,
    },
    repository::implementations::sqlite_check_in_repository::SqliteCheckInRepository,
    services::check_in_service::CheckInService,
};
use rusqlite::{params, Connection};

fn setup_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    initialize_database(&connection).unwrap();

    connection.execute(
        "INSERT INTO users (username, password_hash) VALUES ('attendant', 'test-hash')",
        [],
    ).unwrap();

    connection.execute(
        "INSERT INTO parking_floors (floor_name, floor_number, is_active)
         VALUES ('Ground Floor', 0, 1), ('First Floor', 1, 1)",
        [],
    ).unwrap();

    connection.execute(
        "INSERT INTO parking_slots (floor_id, slot_number, vehicle_type, status)
         VALUES
            (1, 'G-02', 'CAR', 'AVAILABLE'),
            (1, 'G-01', 'CAR', 'AVAILABLE'),
            (2, 'F1-01', 'CAR', 'AVAILABLE'),
            (1, 'G-BIKE-01', 'MOTORCYCLE', 'AVAILABLE'),
            (2, 'F1-02', 'CAR', 'UNAVAILABLE')",
        [],
    ).unwrap();

    connection.execute(
        "INSERT INTO parking_settings (setting_id, hourly_rate_paise, grace_period_minutes)
         VALUES (1, 6000, 10)",
        [],
    ).unwrap();

    connection
}

fn operator() -> Operator {
    Operator {
        user_id: 1,
        username: "attendant".to_string(),
    }
}

fn request(registration_number: &str, slot_selection: SlotSelection) -> CheckInRequest {
    CheckInRequest {
        registration_number: registration_number.to_string(),
        vehicle_type: "car".to_string(),
        slot_selection,
    }
}

fn service<'a>(connection: &'a mut Connection) -> CheckInService<SqliteCheckInRepository<'a>> {
    CheckInService::new(SqliteCheckInRepository::new(connection))
}

#[test]
fn manual_slot_list_returns_every_eligible_slot_in_deterministic_order() {
    let mut connection = setup_database();
    let service = service(&mut connection);

    let slots = service.get_available_slots("car").unwrap();

    assert_eq!(slots.len(), 3);
    assert_eq!(slots.iter().map(|slot| slot.slot_number.as_str()).collect::<Vec<_>>(),
               vec!["G-01", "G-02", "F1-01"]);
    assert!(slots.iter().all(|slot| slot.vehicle_type == "CAR"));
}

#[test]
fn automatic_allocation_selects_first_eligible_slot() {
    let mut connection = setup_database();
    let ticket = service(&mut connection)
        .check_in(request("tn 09 ab 1234", SlotSelection::Automatic), &operator())
        .unwrap();

    assert_eq!(ticket.registration_number, "TN09AB1234");
    assert_eq!(ticket.floor_name, "Ground Floor");
    assert_eq!(ticket.slot_number, "G-01");
    assert_eq!(ticket.hourly_rate_paise, 6000);
    assert!(ticket.ticket_number.starts_with("PW-"));
}

#[test]
fn manual_allocation_uses_the_requested_eligible_slot() {
    let mut connection = setup_database();
    let ticket = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 3 }), &operator())
        .unwrap();

    assert_eq!(ticket.floor_name, "First Floor");
    assert_eq!(ticket.slot_number, "F1-01");
}

#[test]
fn manual_allocation_rejects_nonexistent_slot() {
    let mut connection = setup_database();
    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 999 }), &operator());

    assert!(matches!(result, Err(CheckInError::SlotNotFound)));
}

#[test]
fn manual_allocation_rejects_unavailable_slot() {
    let mut connection = setup_database();
    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 5 }), &operator());

    assert!(matches!(result, Err(CheckInError::SlotUnavailable)));
}

#[test]
fn manual_allocation_rejects_slot_for_another_vehicle_type() {
    let mut connection = setup_database();
    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 4 }), &operator());

    assert!(matches!(result, Err(CheckInError::IncompatibleVehicleType)));
}

#[test]
fn automatic_allocation_fails_when_no_compatible_slots_exist() {
    let mut connection = setup_database();
    connection.execute("UPDATE parking_slots SET status = 'UNAVAILABLE' WHERE vehicle_type = 'CAR'", []).unwrap();

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Automatic), &operator());

    assert!(matches!(result, Err(CheckInError::NoAvailableSlots)));
}

#[test]
fn a_vehicle_cannot_have_two_active_sessions() {
    let mut connection = setup_database();
    {
        let mut check_in = service(&mut connection);
        check_in.check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 1 }), &operator()).unwrap();
    }

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 2 }), &operator());

    assert!(matches!(result, Err(CheckInError::VehicleAlreadyParked)));
}

#[test]
fn an_occupied_slot_is_rejected_even_if_the_caller_has_a_stale_slot_id() {
    let mut connection = setup_database();
    {
        let mut check_in = service(&mut connection);
        check_in.check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 1 }), &operator()).unwrap();
    }

    let result = service(&mut connection)
        .check_in(request("TN11BB1234", SlotSelection::Manual { slot_id: 1 }), &operator());

    assert!(matches!(result, Err(CheckInError::SlotUnavailable)));
}

#[test]
fn vehicle_type_change_for_an_existing_registration_is_rejected() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type) VALUES ('TN10AA1234', 'MOTORCYCLE')",
        [],
    ).unwrap();

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 1 }), &operator());

    assert!(matches!(result, Err(CheckInError::VehicleTypeMismatch)));
}

#[test]
fn inactive_floor_slots_are_not_listed_or_allocated() {
    let mut connection = setup_database();
    connection.execute("UPDATE parking_floors SET is_active = 0 WHERE floor_id = 1", []).unwrap();

    let slots = service(&mut connection).get_available_slots("car").unwrap();
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].slot_number, "F1-01");

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 1 }), &operator());

    assert!(matches!(result, Err(CheckInError::InactiveFloor)));
}

#[test]
fn tariff_missing_rolls_back_vehicle_creation() {
    let mut connection = setup_database();
    connection.execute("DELETE FROM parking_settings", []).unwrap();

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 1 }), &operator());

    assert!(matches!(result, Err(CheckInError::TariffNotConfigured)));

    let vehicle_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM vehicles WHERE registration_number = ?1",
        params!["TN10AA1234"],
        |row| row.get(0),
    ).unwrap();
    let session_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM parking_sessions",
        [],
        |row| row.get(0),
    ).unwrap();

    assert_eq!(vehicle_count, 0);
    assert_eq!(session_count, 0);
}

#[test]
fn invalid_registration_is_rejected_before_database_access() {
    let mut connection = setup_database();
    let result = service(&mut connection)
        .check_in(request("  ", SlotSelection::Automatic), &operator());

    assert!(matches!(result, Err(CheckInError::InvalidRegistrationNumber)));
}

#[test]
fn unauthenticated_operator_identity_is_rejected() {
    let mut connection = setup_database();
    let invalid_operator = Operator { user_id: 0, username: "nobody".to_string() };

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Automatic), &invalid_operator);

    assert!(matches!(result, Err(CheckInError::UnauthenticatedOperator)));
}

#[test]
fn successful_check_in_persists_operator_slot_vehicle_and_rate_snapshot() {
    let mut connection = setup_database();
    let ticket = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 2 }), &operator())
        .unwrap();

    let persisted: (i64, i64, i64, i64, i64, String) = connection.query_row(
        "SELECT vehicle_id, slot_id, registered_by_user_id,
                hourly_rate_snapshot_paise, grace_period_minutes_snapshot, status
         FROM parking_sessions WHERE session_id = ?1",
        params![ticket.session_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?)),
    ).unwrap();

    assert_eq!(persisted.1, 2);
    assert_eq!(persisted.2, 1);
    assert_eq!(persisted.3, 6000);
    assert_eq!(persisted.4, 10);
    assert_eq!(persisted.5, "ACTIVE");
    assert!(persisted.0 > 0);
}

#[test]
fn awaiting_payment_session_keeps_slot_unavailable_and_vehicle_parked() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type)
         VALUES ('TN10AA1234', 'CAR')",
        [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions (
            ticket_number, vehicle_id, slot_id, registered_by_user_id,
            entry_time, exit_time, total_amount_paise,
            hourly_rate_snapshot_paise, status
         ) VALUES ('PW-AWAITING-1', 1, 1, 1, 100, 200, 6000, 6000, 'AWAITING_PAYMENT')",
        [],
    ).unwrap();

    let slots = service(&mut connection).get_available_slots("car").unwrap();
    assert!(!slots.iter().any(|slot| slot.slot_id == 1));

    let result = service(&mut connection)
        .check_in(request("TN11BB1234", SlotSelection::Manual { slot_id: 1 }), &operator());
    assert!(matches!(result, Err(CheckInError::SlotUnavailable)));

    let result = service(&mut connection)
        .check_in(request("TN10AA1234", SlotSelection::Manual { slot_id: 2 }), &operator());
    assert!(matches!(result, Err(CheckInError::VehicleAlreadyParked)));
}
