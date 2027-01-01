use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    domain::rules::parking_fee_rules::{calculate_parking_fee, ParkingFeeError},
    errors::{checkout_error::CheckoutError, repository_error::RepositoryError},
    models::{
        checkout::{CheckoutQuote, CheckoutSession},
        operator::Operator,
    },
    repository::interfaces::checkout_repository::CheckoutRepository,
};

pub struct CheckoutService<R> {
    repository: R,
}

impl<R: CheckoutRepository> CheckoutService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn prepare_checkout(
        &mut self,
        registration_number: &str,
        operator: &Operator,
    ) -> Result<CheckoutQuote, CheckoutError> {
        if operator.user_id <= 0 {
            return Err(CheckoutError::UnauthenticatedOperator);
        }

        let normalized = normalize_registration_number(registration_number)?;
        let session = self
            .repository
            .find_session_for_checkout(&normalized)
            .map_err(map_repository_error)?;

        if session.status == "AWAITING_PAYMENT" {
            return quote_from_session(&session);
        }

        if session.status != "ACTIVE" || session.exit_time_unix.is_some() {
            return Err(CheckoutError::SessionNotFound);
        }

        let exit_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| CheckoutError::InvalidTimeRange)?
            .as_secs();
        let exit_time = i64::try_from(exit_time)
            .map_err(|_| CheckoutError::InvalidTimeRange)?;

        let fee = calculate_parking_fee(
            session.entry_time_unix,
            exit_time,
            session.hourly_rate_snapshot_paise,
            session.grace_period_minutes_snapshot,
        )
        .map_err(map_fee_error)?;

        self.repository
            .prepare_checkout(session.session_id, exit_time, fee.amount_paise)
            .map_err(map_repository_error)
    }
}

fn normalize_registration_number(value: &str) -> Result<String, CheckoutError> {
    crate::domain::rules::check_in_rules::normalize_registration_number(value)
        .map_err(|_| CheckoutError::InvalidRegistrationNumber)
}

fn quote_from_session(session: &CheckoutSession) -> Result<CheckoutQuote, CheckoutError> {
    let exit_time_unix = session
        .exit_time_unix
        .ok_or(CheckoutError::InvalidTimeRange)?;
    let stored_amount = session
        .total_amount_paise
        .ok_or(CheckoutError::InvalidTariffSnapshot)?;

    let fee = calculate_parking_fee(
        session.entry_time_unix,
        exit_time_unix,
        session.hourly_rate_snapshot_paise,
        session.grace_period_minutes_snapshot,
    )
    .map_err(map_fee_error)?;

    if stored_amount != fee.amount_paise {
        return Err(CheckoutError::InvalidTariffSnapshot);
    }

    Ok(CheckoutQuote {
        session_id: session.session_id,
        ticket_number: session.ticket_number.clone(),
        registration_number: session.registration_number.clone(),
        floor_name: session.floor_name.clone(),
        slot_number: session.slot_number.clone(),
        entry_time_unix: session.entry_time_unix,
        exit_time_unix,
        duration_seconds: fee.duration_seconds,
        grace_period_minutes: session.grace_period_minutes_snapshot,
        billable_seconds: fee.billable_seconds,
        billable_hours: fee.billable_hours,
        hourly_rate_paise: session.hourly_rate_snapshot_paise,
        amount_paise: stored_amount,
    })
}

fn map_fee_error(error: ParkingFeeError) -> CheckoutError {
    match error {
        ParkingFeeError::InvalidTimeRange => CheckoutError::InvalidTimeRange,
        ParkingFeeError::InvalidTariff => CheckoutError::InvalidTariffSnapshot,
        ParkingFeeError::AmountOverflow => CheckoutError::AmountOverflow,
    }
}

fn map_repository_error(error: RepositoryError) -> CheckoutError {
    match error {
        RepositoryError::SessionNotFound => CheckoutError::SessionNotFound,
        RepositoryError::InvalidCheckoutTime => CheckoutError::InvalidTimeRange,
        RepositoryError::InvalidCheckoutTariff => CheckoutError::InvalidTariffSnapshot,
        RepositoryError::CheckoutAmountOverflow => CheckoutError::AmountOverflow,
        other => CheckoutError::RepositoryFailure(other),
    }
}
