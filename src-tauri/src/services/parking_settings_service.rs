use crate::{
    errors::{parking_settings_error::ParkingSettingsError, repository_error::RepositoryError},
    models::parking_settings::{ParkingSettings, UpdateParkingSettings},
    repository::interfaces::parking_settings_repository::ParkingSettingsRepository,
};

pub struct ParkingSettingsService<R> { repository: R }

impl<R: ParkingSettingsRepository> ParkingSettingsService<R> {
    pub fn new(repository: R) -> Self { Self { repository } }

    pub fn get_settings(&self) -> Result<Option<ParkingSettings>, ParkingSettingsError> {
        self.repository.get_settings().map_err(ParkingSettingsError::RepositoryFailure)
    }

    pub fn update_settings(&mut self, settings: UpdateParkingSettings) -> Result<ParkingSettings, ParkingSettingsError> {
        if settings.hourly_rate_paise <= 0 { return Err(ParkingSettingsError::InvalidHourlyRate); }
        if settings.grace_period_minutes < 0 { return Err(ParkingSettingsError::InvalidGracePeriod); }
        self.repository.update_settings(&settings).map_err(ParkingSettingsError::RepositoryFailure)
    }
}
