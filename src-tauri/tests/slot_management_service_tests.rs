use parkwise_lib::{
    database::initialize_database,
    errors::slot_management_error::SlotManagementError,
    models::slot_management::{NewSlot, UpdateSlot},
    repository::implementations::sqlite_slot_management_repository::SqliteSlotManagementRepository,
    services::slot_management_service::SlotManagementService,
};
use rusqlite::Connection;

fn setup_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    initialize_database(&connection).unwrap();
    connection.execute(
        "INSERT INTO users (username, password_hash) VALUES ('attendant', 'test-hash')",
        [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_floors (floor_name, floor_number)
         VALUES ('Ground Floor', 0), ('First Floor', 1)",
        [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_slots (floor_id, slot_number, vehicle_type, status)
         VALUES (1, 'G-01', 'CAR', 'AVAILABLE'),
                (1, 'G-02', 'MOTORCYCLE', 'UNAVAILABLE'),
                (2, 'F1-01', 'CAR', 'AVAILABLE')",
        [],
    ).unwrap();
    connection
}

fn service<'a>(
    connection: &'a mut Connection,
) -> SlotManagementService<SqliteSlotManagementRepository<'a>> {
    SlotManagementService::new(SqliteSlotManagementRepository::new(connection))
}

fn new_slot(floor_id: i64, number: &str, vehicle_type: &str) -> NewSlot {
    NewSlot {
        floor_id,
        slot_number: number.to_string(),
        vehicle_type: vehicle_type.to_string(),
    }
}

fn update_slot(floor_id: i64, number: &str, vehicle_type: &str) -> UpdateSlot {
    UpdateSlot {
        floor_id,
        slot_number: number.to_string(),
        vehicle_type: vehicle_type.to_string(),
    }
}

fn occupy_first_slot(connection: &Connection) {
    connection.execute(
        "INSERT INTO vehicles (registration_number, vehicle_type)
         VALUES ('TN01AA0001', 'CAR')",
        [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_sessions (
            ticket_number, vehicle_id, slot_id, registered_by_user_id,
            entry_time, hourly_rate_snapshot_paise, status
         ) VALUES ('PW-SLOT-TEST', 1, 1, 1, 100, 6000, 'ACTIVE')",
        [],
    ).unwrap();
}

#[test]
fn creates_slot_with_available_status_and_normalized_vehicle_type() {
    let mut connection = setup_database();
    let created = service(&mut connection)
        .create_slot(new_slot(1, " G-03 ", " car "))
        .unwrap();

    assert_eq!(created.floor_id, 1);
    assert_eq!(created.slot_number, "G-03");
    assert_eq!(created.vehicle_type, "CAR");
    assert_eq!(created.status, "AVAILABLE");
}

#[test]
fn rejects_creation_under_nonexistent_floor() {
    let mut connection = setup_database();
    let result = service(&mut connection).create_slot(new_slot(999, "X-01", "CAR"));
    assert!(matches!(result, Err(SlotManagementError::FloorNotFound)));
}

#[test]
fn rejects_invalid_creation_input() {
    let mut connection = setup_database();
    let mut slot_service = service(&mut connection);
    assert!(matches!(
        slot_service.create_slot(new_slot(0, "G-03", "CAR")),
        Err(SlotManagementError::InvalidFloorId)
    ));
    assert!(matches!(
        slot_service.create_slot(new_slot(1, "  ", "CAR")),
        Err(SlotManagementError::EmptySlotNumber)
    ));
    assert!(matches!(
        slot_service.create_slot(new_slot(1, "G-03", "car type")),
        Err(SlotManagementError::InvalidVehicleType)
    ));
}

#[test]
fn rejects_duplicate_slot_number_on_same_floor_but_allows_another_floor() {
    let mut connection = setup_database();
    {
        let mut slot_service = service(&mut connection);
        assert!(matches!(
            slot_service.create_slot(new_slot(1, "G-01", "CAR")),
            Err(SlotManagementError::DuplicateSlotNumber)
        ));
        assert!(slot_service.create_slot(new_slot(2, "G-01", "CAR")).is_ok());
    }
}

#[test]
fn updates_slot_configuration_without_changing_availability() {
    let mut connection = setup_database();
    let updated = service(&mut connection)
        .update_slot(2, update_slot(2, "F1-02", "car"))
        .unwrap();

    assert_eq!(updated.slot_number, "F1-02");
    assert_eq!(updated.vehicle_type, "CAR");
    assert_eq!(updated.status, "UNAVAILABLE");
}

#[test]
fn rejects_update_to_nonexistent_floor_or_duplicate_number() {
    let mut connection = setup_database();
    let mut slot_service = service(&mut connection);
    assert!(matches!(
        slot_service.update_slot(1, update_slot(999, "G-01", "CAR")),
        Err(SlotManagementError::FloorNotFound)
    ));
    assert!(matches!(
        slot_service.update_slot(1, update_slot(1, "G-02", "CAR")),
        Err(SlotManagementError::DuplicateSlotNumber)
    ));
}

#[test]
fn rejects_updating_an_occupied_slot() {
    let mut connection = setup_database();
    occupy_first_slot(&connection);
    let result = service(&mut connection)
        .update_slot(1, update_slot(2, "F1-99", "CAR"));
    assert!(matches!(result, Err(SlotManagementError::SlotOccupied)));
}

#[test]
fn rejects_deleting_an_occupied_slot() {
    let mut connection = setup_database();
    occupy_first_slot(&connection);
    let result = service(&mut connection).delete_slot(1);
    assert!(matches!(result, Err(SlotManagementError::SlotOccupied)));
}

#[test]
fn deletes_unoccupied_slot_without_session_references() {
    let mut connection = setup_database();
    service(&mut connection).delete_slot(2).unwrap();
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM parking_slots WHERE slot_id = 2", [], |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn reports_missing_slot_and_invalid_ids() {
    let mut connection = setup_database();
    let mut slot_service = service(&mut connection);
    assert!(matches!(slot_service.get_slot(999), Err(SlotManagementError::SlotNotFound)));
    assert!(matches!(slot_service.delete_slot(0), Err(SlotManagementError::InvalidSlotId)));
    assert!(matches!(slot_service.update_slot(-1, update_slot(1, "X", "CAR")), Err(SlotManagementError::InvalidSlotId)));
}

#[test]
fn lists_all_slots_and_filters_by_floor() {
    let mut connection = setup_database();
    let slot_service = service(&mut connection);
    assert_eq!(slot_service.list_slots(None).unwrap().len(), 3);
    let first_floor = slot_service.list_slots(Some(1)).unwrap();
    assert_eq!(first_floor.len(), 2);
    assert!(first_floor.iter().all(|slot| slot.floor_id == 1));
    assert!(matches!(slot_service.list_slots(Some(999)), Err(SlotManagementError::FloorNotFound)));
}

#[test]
fn awaiting_payment_session_prevents_slot_update_and_deletion() {
    let mut connection = setup_database();
    occupy_first_slot(&connection);
    connection.execute(
        "UPDATE parking_sessions SET status = 'AWAITING_PAYMENT',
                exit_time = 200, total_amount_paise = 6000
         WHERE slot_id = 1",
        [],
    ).unwrap();

    let update = service(&mut connection)
        .update_slot(1, update_slot(2, "F1-99", "CAR"));
    assert!(matches!(update, Err(SlotManagementError::SlotOccupied)));

    let delete = service(&mut connection).delete_slot(1);
    assert!(matches!(delete, Err(SlotManagementError::SlotOccupied)));
}
