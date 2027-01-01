use std::time::{SystemTime, UNIX_EPOCH};
use crate::{
    errors::{checkout_error::CheckoutError, repository_error::RepositoryError},
    models::{checkout::{CheckoutQuote, CheckoutSession}, operator::Operator},
    repository::interfaces::checkout_repository::CheckoutRepository,
};

pub struct CheckoutService<R> { repository: R }

impl<R: CheckoutRepository> CheckoutService<R> {
    pub fn new(repository: R) -> Self { Self { repository } }

    pub fn prepare_checkout(&mut self, registration_number: &str, operator: &Operator) -> Result<CheckoutQuote, CheckoutError> {
        if operator.user_id <= 0 { return Err(CheckoutError::UnauthenticatedOperator); }
        let normalized = normalize_registration_number(registration_number)?;
        let session = self.repository.find_session_for_checkout(&normalized)
            .map_err(map_repository_error)?;

        // Repeated checkout requests return the persisted quote and do not
        // reset the exit timestamp or calculate a second amount.
        if session.status == "AWAITING_PAYMENT" {
            return quote_from_session(&session);
        }
        if session.status != "ACTIVE" || session.exit_time_unix.is_some() {
            return Err(CheckoutError::SessionNotFound);
        }

        let exit_time = SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|_| CheckoutError::InvalidTimeRange)?.as_secs();
        let exit_time = i64::try_from(exit_time).map_err(|_| CheckoutError::InvalidTimeRange)?;
        let (_, _, _, amount) = calculate_fee(
            session.entry_time_unix, exit_time,
            session.hourly_rate_snapshot_paise, session.grace_period_minutes_snapshot,
        )?;
        self.repository.prepare_checkout(session.session_id, exit_time, amount)
            .map_err(map_repository_error)
    }
}

fn normalize_registration_number(value: &str) -> Result<String, CheckoutError> {
    let normalized = value.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect::<String>()
        .to_ascii_uppercase();
    if normalized.is_empty() || normalized.len() > 20
        || !normalized.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(CheckoutError::InvalidRegistrationNumber);
    }
    Ok(normalized)
}

fn calculate_fee(entry: i64, exit: i64, hourly_rate: i64, grace_minutes: i64) -> Result<(i64,i64,i64,i64), CheckoutError> {
    if entry < 0 || exit < entry { return Err(CheckoutError::InvalidTimeRange); }
    if hourly_rate <= 0 || grace_minutes < 0 { return Err(CheckoutError::InvalidTariffSnapshot); }
    let duration = exit.checked_sub(entry).ok_or(CheckoutError::InvalidTimeRange)?;
    let grace_seconds = grace_minutes.checked_mul(60).ok_or(CheckoutError::AmountOverflow)?;
    let billable_seconds = duration.saturating_sub(grace_seconds);
    let billable_hours = billable_seconds / 3600 + if billable_seconds % 3600 == 0 { 0 } else { 1 };
    let amount = hourly_rate.checked_mul(billable_hours).ok_or(CheckoutError::AmountOverflow)?;
    Ok((duration,billable_seconds,billable_hours,amount))
}

fn quote_from_session(session: &CheckoutSession) -> Result<CheckoutQuote, CheckoutError> {
    let exit = session.exit_time_unix.ok_or(CheckoutError::InvalidTimeRange)?;
    let amount = session.total_amount_paise.ok_or(CheckoutError::InvalidTariffSnapshot)?;
    let (duration,billable_seconds,billable_hours,calculated) =
        calculate_fee(session.entry_time_unix, exit, session.hourly_rate_snapshot_paise, session.grace_period_minutes_snapshot)?;
    if amount != calculated { return Err(CheckoutError::InvalidTariffSnapshot); }
    Ok(CheckoutQuote {
        session_id:session.session_id, ticket_number:session.ticket_number.clone(),
        registration_number:session.registration_number.clone(), floor_name:session.floor_name.clone(),
        slot_number:session.slot_number.clone(), entry_time_unix:session.entry_time_unix,
        exit_time_unix:exit, duration_seconds:duration,
        grace_period_minutes:session.grace_period_minutes_snapshot,
        billable_seconds, billable_hours,
        hourly_rate_paise:session.hourly_rate_snapshot_paise, amount_paise:amount,
    })
}

fn map_repository_error(error: RepositoryError) -> CheckoutError {
    match error {
        RepositoryError::SessionNotFound => CheckoutError::SessionNotFound,
        other => CheckoutError::RepositoryFailure(other),
    }
}
