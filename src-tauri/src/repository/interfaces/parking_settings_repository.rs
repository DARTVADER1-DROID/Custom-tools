use crate::{errors::repository_error::RepositoryError, models::parking_settings::{ParkingSettings, UpdateParkingSettings}};

pub trait ParkingSettingsRepository {
    fn get_settings(&self) -> Result<Option<ParkingSettings>, RepositoryError>;
    fn update_settings(&mut self, settings: &UpdateParkingSettings) -> Result<ParkingSettings, RepositoryError>;
}
