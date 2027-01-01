use rusqlite::{params, Connection, OptionalExtension};
use crate::{
    errors::repository_error::RepositoryError,
    models::parking_settings::{ParkingSettings, UpdateParkingSettings},
    repository::interfaces::parking_settings_repository::ParkingSettingsRepository,
};

pub struct SqliteParkingSettingsRepository<'a> { connection: &'a mut Connection }

impl<'a> SqliteParkingSettingsRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self { Self { connection } }
}

impl ParkingSettingsRepository for SqliteParkingSettingsRepository<'_> {
    fn get_settings(&self) -> Result<Option<ParkingSettings>, RepositoryError> {
        self.connection.query_row(
            "SELECT hourly_rate_paise, grace_period_minutes FROM parking_settings WHERE setting_id = 1",
            [],
            |row| Ok(ParkingSettings { hourly_rate_paise: row.get(0)?, grace_period_minutes: row.get(1)? }),
        ).optional().map_err(RepositoryError::DatabaseFailure)
    }

    fn update_settings(&mut self, settings: &UpdateParkingSettings) -> Result<ParkingSettings, RepositoryError> {
        self.connection.execute(
            "INSERT INTO parking_settings (setting_id, hourly_rate_paise, grace_period_minutes)
             VALUES (1, ?1, ?2)
             ON CONFLICT(setting_id) DO UPDATE SET
                 hourly_rate_paise = excluded.hourly_rate_paise,
                 grace_period_minutes = excluded.grace_period_minutes",
            params![settings.hourly_rate_paise, settings.grace_period_minutes],
        ).map_err(RepositoryError::DatabaseFailure)?;
        Ok(ParkingSettings {
            hourly_rate_paise: settings.hourly_rate_paise,
            grace_period_minutes: settings.grace_period_minutes,
        })
    }
}
