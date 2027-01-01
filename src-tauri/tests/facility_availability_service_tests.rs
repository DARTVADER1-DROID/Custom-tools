use parkwise_lib::{
    database::initialize_database,
    errors::facility_availability_error::FacilityAvailabilityError,
    models::operator::Operator,
    repository::implementations::sqlite_facility_availability_repository::SqliteFacilityAvailabilityRepository,
    services::facility_availability_service::FacilityAvailabilityService,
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
         VALUES (1, 'G-01', 'CAR', 'AVAILABLE'),
                (1, 'G-02', 'CAR', 'UNAVAILABLE'),
                (2, 'F1-01', 'CAR', 'AVAILABLE')",
        [],
    ).unwrap();
    connection
}

fn operator() -> Operator {
    Operator { user_id: 1, username: "attendant".to_string() }
}

fn service<'a>(connection: &'a mut Connection)
    -> FacilityAvailabilityService<SqliteFacilityAvailabilityRepository<'a>>
{
    FacilityAvailabilityService::new(SqliteFacilityAvailabilityRepository::new(connection))
}

#[test]
fn floor_can_be_disabled_and_enabled_again() {
    let mut connection = setup_database();
    {
        let mut availability = service(&mut connection);
        availability.set_floor_availability(1, false, &operator(), Some("Maintenance")).unwrap();
        assert!(!availability.get_floor_availability(1).unwrap().is_available);
        availability.set_floor_availability(1, true, &operator(), None).unwrap();
    }
    assert_eq!(connection.query_row("SELECT is_active FROM parking_floors WHERE floor_id = 1", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
}

#[test]
fn disabling_floor_with_an_occupied_slot_is_rejected() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type) VALUES ('TN01AA0001', 'CAR')", [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions
         (ticket_number, vehicle_id, slot_id, registered_by_user_id, entry_time,
          hourly_rate_snapshot_paise, status)
         VALUES ('PW-TEST', 1, 1, 1, 100, 6000, 'ACTIVE')", [],
    ).unwrap();

    let result = service(&mut connection)
        .set_floor_availability(1, false, &operator(), None);
    assert!(matches!(result, Err(FacilityAvailabilityError::FloorHasOccupiedSlots)));
}

#[test]
fn slot_can_be_disabled_and_enabled_again() {
    let mut connection = setup_database();
    {
        let mut availability = service(&mut connection);
        availability.set_slot_availability(1, false, &operator(), Some("Repair")).unwrap();
        assert!(!availability.get_slot_availability(1).unwrap().is_available);
        availability.set_slot_availability(1, true, &operator(), None).unwrap();
    }
    let status: String = connection.query_row(
        "SELECT status FROM parking_slots WHERE slot_id = 1", [], |row| row.get(0),
    ).unwrap();
    assert_eq!(status, "AVAILABLE");
}

#[test]
fn disabling_occupied_slot_is_rejected() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type) VALUES ('TN01AA0001', 'CAR')", [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions
         (ticket_number, vehicle_id, slot_id, registered_by_user_id, entry_time,
          hourly_rate_snapshot_paise, status)
         VALUES ('PW-TEST', 1, 1, 1, 100, 6000, 'ACTIVE')", [],
    ).unwrap();

    let result = service(&mut connection)
        .set_slot_availability(1, false, &operator(), None);
    assert!(matches!(result, Err(FacilityAvailabilityError::SlotIsOccupied)));
}

#[test]
fn missing_floor_and_slot_are_reported() {
    let mut connection = setup_database();
    let mut availability = service(&mut connection);
    assert!(matches!(availability.set_floor_availability(999, false, &operator(), None), Err(FacilityAvailabilityError::FloorNotFound)));
    assert!(matches!(availability.set_slot_availability(999, false, &operator(), None), Err(FacilityAvailabilityError::SlotNotFound)));
}

#[test]
fn repeated_request_is_idempotent_and_does_not_duplicate_audit() {
    let mut connection = setup_database();
    {
        let mut availability = service(&mut connection);
        availability.set_slot_availability(1, false, &operator(), None).unwrap();
        availability.set_slot_availability(1, false, &operator(), None).unwrap();
    }
    let audit_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM facility_availability_audit", [], |row| row.get(0),
    ).unwrap();
    assert_eq!(audit_count, 1);
}

#[test]
fn audit_and_state_change_are_persisted_together() {
    let mut connection = setup_database();
    {
        let mut availability = service(&mut connection);
        availability.set_floor_availability(1, false, &operator(), Some("Cleaning")).unwrap();
    }
    let audit: (String, i64, i64, i64, Option<String>) = connection.query_row(
        "SELECT target_type, target_id, previous_available, new_available, reason
         FROM facility_availability_audit", [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
    ).unwrap();
    assert_eq!(audit, ("FLOOR".to_string(), 1, 1, 0, Some("Cleaning".to_string())));
}

#[test]
fn inactive_floor_makes_available_slots_operationally_unavailable() {
    let mut connection = setup_database();
    connection.execute("UPDATE parking_floors SET is_active = 0 WHERE floor_id = 1", []).unwrap();
    let availability = service(&mut connection);
    let slot = availability.get_slot_availability(1).unwrap();
    assert!(slot.is_available);
    assert!(!slot.is_floor_available);
    let overview = availability.get_facility_availability_overview().unwrap();
    assert_eq!(overview.usable_slots, 1);
    assert_eq!(overview.unavailable_slots, 2);
}

#[test]
fn floor_availability_counts_are_consistent() {
    let mut connection = setup_database();
    connection.execute("UPDATE parking_floors SET is_active = 0 WHERE floor_id = 1", []).unwrap();
    let availability = service(&mut connection);
    let floor = availability.get_floor_availability(1).unwrap();
    assert_eq!(floor.total_slots, 2);
    assert_eq!(floor.available_slots, 0);
    assert_eq!(floor.occupied_slots, 0);
    assert_eq!(floor.unavailable_slots, 2);
}

#[test]
fn invalid_operator_is_rejected() {
    let mut connection = setup_database();
    let invalid = Operator { user_id: 0, username: "nobody".to_string() };
    let result = service(&mut connection).set_slot_availability(1, false, &invalid, None);
    assert!(matches!(result, Err(FacilityAvailabilityError::InvalidOperator)));
}

#[test]
fn availability_overview_counts_occupied_slots_separately() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type) VALUES ('TN01AA0001', 'CAR')", [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions
         (ticket_number, vehicle_id, slot_id, registered_by_user_id, entry_time,
          hourly_rate_snapshot_paise, status)
         VALUES ('PW-TEST', 1, 1, 1, 100, 6000, 'ACTIVE')", [],
    ).unwrap();

    let overview = service(&mut connection).get_facility_availability_overview().unwrap();
    assert_eq!(overview.total_slots, 3);
    assert_eq!(overview.usable_slots, 1);
    assert_eq!(overview.occupied_slots, 1);
    assert_eq!(overview.unavailable_slots, 1);
}

#[test]
fn no_audit_entry_is_created_for_rejected_change() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type) VALUES ('TN01AA0001', 'CAR')", [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions
         (ticket_number, vehicle_id, slot_id, registered_by_user_id, entry_time,
          hourly_rate_snapshot_paise, status)
         VALUES ('PW-TEST', 1, 1, 1, 100, 6000, 'ACTIVE')", [],
    ).unwrap();

    let _ = service(&mut connection).set_slot_availability(1, false, &operator(), None);
    let audit_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM facility_availability_audit", [], |r| r.get(0),
    ).unwrap();
    assert_eq!(audit_count, 0);
}

#[test]
fn awaiting_payment_session_counts_as_occupied_and_blocks_unavailability() {
    let mut connection = setup_database();
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type)
         VALUES ('TN01AA0001', 'CAR')",
        [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions (
            ticket_number, vehicle_id, slot_id, registered_by_user_id,
            entry_time, exit_time, total_amount_paise,
            hourly_rate_snapshot_paise, status
         ) VALUES ('PW-AWAITING-2', 1, 1, 1, 100, 200, 6000, 6000, 'AWAITING_PAYMENT')",
        [],
    ).unwrap();

    let mut availability = service(&mut connection);
    assert!(matches!(
        availability.set_slot_availability(1, false, &operator(), None),
        Err(FacilityAvailabilityError::SlotIsOccupied)
    ));
    assert!(matches!(
        availability.set_floor_availability(1, false, &operator(), None),
        Err(FacilityAvailabilityError::FloorHasOccupiedSlots)
    ));

    let slot = availability.get_slot_availability(1).unwrap();
    assert!(slot.is_occupied);
    let floor = availability.get_floor_availability(1).unwrap();
    assert_eq!(floor.occupied_slots, 1);
    let overview = availability.get_facility_availability_overview().unwrap();
    assert_eq!(overview.occupied_slots, 1);
}
