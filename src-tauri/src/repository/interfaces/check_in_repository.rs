use crate::{
    errors::repository_error::RepositoryError,
    models::{available_slot::AvailableSlot, check_in::NewCheckIn, parking_ticket::ParkingTicket},
};

/// Persistence boundary for vehicle entry.
///
/// The implementation owns the SQLite transaction that creates/reuses the
/// vehicle and inserts its active parking session atomically.
pub trait CheckInRepository {
    fn list_available_slots(
        &self,
        vehicle_type: &str,
    ) -> Result<Vec<AvailableSlot>, RepositoryError>;

    fn create_check_in(
        &mut self,
        command: &NewCheckIn,
    ) -> Result<ParkingTicket, RepositoryError>;
}
