use parkwise_lib::{
    database::initialize_database,
    errors::floor_management_error::FloorManagementError,
    models::floor_management::{NewFloor, UpdateFloor},
    repository::implementations::sqlite_floor_management_repository::SqliteFloorManagementRepository,
    services::floor_management_service::FloorManagementService,
};
use rusqlite::Connection;

fn setup_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    initialize_database(&connection).unwrap();
    connection.execute(
        "INSERT INTO parking_floors (floor_name, floor_number, is_active)
         VALUES ('Ground Floor', 0, 1), ('First Floor', 1, 1), ('Second Floor', 2, 0)",
        [],
    ).unwrap();
    connection.execute(
        "INSERT INTO parking_slots (floor_id, slot_number, vehicle_type, status)
         VALUES (1, 'G-01', 'CAR', 'AVAILABLE'),
                (2, 'F1-01', 'CAR', 'UNAVAILABLE')",
        [],
    ).unwrap();
    connection
}

fn service<'a>(
    connection: &'a mut Connection,
) -> FloorManagementService<SqliteFloorManagementRepository<'a>> {
    FloorManagementService::new(SqliteFloorManagementRepository::new(connection))
}

fn new_floor(name: &str, number: i64) -> NewFloor {
    NewFloor { floor_name: name.to_string(), floor_number: number }
}

fn update_floor(name: &str, number: i64) -> UpdateFloor {
    UpdateFloor { floor_name: name.to_string(), floor_number: number }
}

#[test]
fn creates_floor_and_trims_name() {
    let mut connection = setup_database();
    let created = service(&mut connection).create_floor(new_floor("  Third Floor  ", 3)).unwrap();
    assert_eq!(created.floor_name, "Third Floor");
    assert_eq!(created.floor_number, 3);
    assert!(created.is_active);
}

#[test]
fn allows_ground_floor_number_zero() {
    let mut connection = Connection::open_in_memory().unwrap();
    initialize_database(&connection).unwrap();
    let created = service(&mut connection).create_floor(new_floor("Ground Floor", 0)).unwrap();
    assert_eq!(created.floor_number, 0);
}

#[test]
fn rejects_empty_name_and_negative_floor_number() {
    let mut connection = setup_database();
    let mut floor_service = service(&mut connection);
    assert!(matches!(
        floor_service.create_floor(new_floor("   ", 3)),
        Err(FloorManagementError::EmptyFloorName)
    ));
    assert!(matches!(
        floor_service.create_floor(new_floor("Basement", -1)),
        Err(FloorManagementError::InvalidFloorNumber)
    ));
}

#[test]
fn rejects_duplicate_floor_name_and_number() {
    let mut connection = setup_database();
    let mut floor_service = service(&mut connection);
    assert!(matches!(
        floor_service.create_floor(new_floor("Ground Floor", 3)),
        Err(FloorManagementError::DuplicateFloorName)
    ));
    assert!(matches!(
        floor_service.create_floor(new_floor("Third Floor", 1)),
        Err(FloorManagementError::DuplicateFloorNumber)
    ));
}

#[test]
fn updates_floor_configuration_and_preserves_availability() {
    let mut connection = setup_database();
    let updated = service(&mut connection)
        .update_floor(3, update_floor("Upper Floor", 4))
        .unwrap();
    assert_eq!(updated.floor_name, "Upper Floor");
    assert_eq!(updated.floor_number, 4);
    assert!(!updated.is_active);
}

#[test]
fn rejects_update_to_duplicate_name_or_number() {
    let mut connection = setup_database();
    let mut floor_service = service(&mut connection);
    assert!(matches!(
        floor_service.update_floor(3, update_floor("Ground Floor", 3)),
        Err(FloorManagementError::DuplicateFloorName)
    ));
    assert!(matches!(
        floor_service.update_floor(3, update_floor("Upper Floor", 1)),
        Err(FloorManagementError::DuplicateFloorNumber)
    ));
}

#[test]
fn rejects_update_of_nonexistent_floor_and_invalid_ids() {
    let mut connection = setup_database();
    let mut floor_service = service(&mut connection);
    assert!(matches!(
        floor_service.update_floor(999, update_floor("Missing", 9)),
        Err(FloorManagementError::FloorNotFound)
    ));
    assert!(matches!(
        floor_service.get_floor(0),
        Err(FloorManagementError::InvalidFloorId)
    ));
    assert!(matches!(
        floor_service.delete_floor(-1),
        Err(FloorManagementError::InvalidFloorId)
    ));
}

#[test]
fn deletes_floor_without_slots() {
    let mut connection = setup_database();
    service(&mut connection).delete_floor(3).unwrap();
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM parking_floors WHERE floor_id = 3", [], |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn rejects_deleting_floor_with_available_or_unavailable_slots() {
    let mut connection = setup_database();
    let mut floor_service = service(&mut connection);
    assert!(matches!(
        floor_service.delete_floor(1),
        Err(FloorManagementError::FloorContainsSlots)
    ));
    assert!(matches!(
        floor_service.delete_floor(2),
        Err(FloorManagementError::FloorContainsSlots)
    ));
}

#[test]
fn rejects_deleting_nonexistent_floor() {
    let mut connection = setup_database();
    let result = service(&mut connection).delete_floor(999);
    assert!(matches!(result, Err(FloorManagementError::FloorNotFound)));
}

#[test]
fn gets_floor_and_lists_in_floor_number_order() {
    let mut connection = setup_database();
    let floor_service = service(&mut connection);
    let ground = floor_service.get_floor(1).unwrap();
    assert_eq!(ground.floor_name, "Ground Floor");
    let floors = floor_service.list_floors().unwrap();
    assert_eq!(floors.len(), 3);
    assert_eq!(floors.iter().map(|floor| floor.floor_number).collect::<Vec<_>>(), vec![0, 1, 2]);
}

#[test]
fn lists_empty_database_without_error() {
    let mut connection = Connection::open_in_memory().unwrap();
    initialize_database(&connection).unwrap();
    assert!(service(&mut connection).list_floors().unwrap().is_empty());
}
