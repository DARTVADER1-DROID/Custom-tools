use crate::{
    errors::repository_error::RepositoryError,
    models::checkout::{CheckoutQuote, CheckoutSession},
};

pub trait CheckoutRepository {
    fn find_session_for_checkout(&self, registration_number: &str) -> Result<CheckoutSession, RepositoryError>;
    fn prepare_checkout(&mut self, session_id: i64, exit_time_unix: i64, amount_paise: i64) -> Result<CheckoutQuote, RepositoryError>;
}
