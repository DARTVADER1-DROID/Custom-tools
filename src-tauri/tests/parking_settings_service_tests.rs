use parkwise_lib::{
    database::initialize_database,
    errors::parking_settings_error::ParkingSettingsError,
    models::parking_settings::UpdateParkingSettings,
    repository::implementations::sqlite_parking_settings_repository::SqliteParkingSettingsRepository,
    services::parking_settings_service::ParkingSettingsService,
};
use rusqlite::Connection;

fn service<'a>(connection: &'a mut Connection) -> ParkingSettingsService<SqliteParkingSettingsRepository<'a>> {
    ParkingSettingsService::new(SqliteParkingSettingsRepository::new(connection))
}

#[test]
fn reports_unconfigured_settings_without_inventing_a_default_rate() {
    let mut db = Connection::open_in_memory().unwrap();
    initialize_database(&db).unwrap();
    assert_eq!(service(&mut db).get_settings().unwrap(), None);
}

#[test]
fn saves_and_reads_hourly_rate_and_grace_period() {
    let mut db = Connection::open_in_memory().unwrap();
    initialize_database(&db).unwrap();
    let saved = service(&mut db).update_settings(UpdateParkingSettings {
        hourly_rate_paise: 7500, grace_period_minutes: 12,
    }).unwrap();
    assert_eq!(saved.hourly_rate_paise, 7500);
    assert_eq!(saved.grace_period_minutes, 12);
    assert_eq!(service(&mut db).get_settings().unwrap(), Some(saved));
}

#[test]
fn updates_existing_settings_instead_of_creating_duplicate_rows() {
    let mut db = Connection::open_in_memory().unwrap();
    initialize_database(&db).unwrap();
    service(&mut db).update_settings(UpdateParkingSettings { hourly_rate_paise: 5000, grace_period_minutes: 5 }).unwrap();
    service(&mut db).update_settings(UpdateParkingSettings { hourly_rate_paise: 8500, grace_period_minutes: 15 }).unwrap();
    let count: i64 = db.query_row("SELECT COUNT(*) FROM parking_settings", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 1);
    let current = service(&mut db).get_settings().unwrap().unwrap();
    assert_eq!(current.hourly_rate_paise, 8500);
    assert_eq!(current.grace_period_minutes, 15);
}

#[test]
fn rejects_zero_or_negative_hourly_rate() {
    let mut db = Connection::open_in_memory().unwrap();
    initialize_database(&db).unwrap();
    assert!(matches!(service(&mut db).update_settings(UpdateParkingSettings {
        hourly_rate_paise: 0, grace_period_minutes: 0,
    }), Err(ParkingSettingsError::InvalidHourlyRate)));
    assert!(matches!(service(&mut db).update_settings(UpdateParkingSettings {
        hourly_rate_paise: -1, grace_period_minutes: 0,
    }), Err(ParkingSettingsError::InvalidHourlyRate)));
}

#[test]
fn rejects_negative_grace_period() {
    let mut db = Connection::open_in_memory().unwrap();
    initialize_database(&db).unwrap();
    assert!(matches!(service(&mut db).update_settings(UpdateParkingSettings {
        hourly_rate_paise: 5000, grace_period_minutes: -1,
    }), Err(ParkingSettingsError::InvalidGracePeriod)));
}
