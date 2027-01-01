use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use crate::{
    domain::rules::parking_fee_rules::{calculate_parking_fee, ParkingFeeError},
    errors::repository_error::RepositoryError,
    models::checkout::{CheckoutQuote, CheckoutSession},
    repository::interfaces::checkout_repository::CheckoutRepository,
};

pub struct SqliteCheckoutRepository<'a> {
    connection: &'a mut Connection,
}

impl<'a> SqliteCheckoutRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self {
        Self { connection }
    }

    fn read_quote(
        connection: &Connection,
        session_id: i64,
    ) -> Result<CheckoutQuote, RepositoryError> {
        let row: Option<(i64, String, String, String, String, i64, i64, i64, i64, i64)> =
            connection
                .query_row(
                    "SELECT ps.session_id, ps.ticket_number, v.registration_number, f.floor_name, s.slot_number,
                            ps.entry_time, ps.exit_time, ps.hourly_rate_snapshot_paise,
                            ps.grace_period_minutes_snapshot, ps.total_amount_paise
                     FROM parking_sessions ps
                     JOIN vehicles v ON v.vehicle_id = ps.vehicle_id
                     JOIN parking_slots s ON s.slot_id = ps.slot_id
                     JOIN parking_floors f ON f.floor_id = s.floor_id
                     WHERE ps.session_id = ?1 AND ps.status = 'AWAITING_PAYMENT'",
                    params![session_id],
                    |r| {
                        Ok((
                            r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
                            r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?, r.get(9)?,
                        ))
                    },
                )
                .optional()
                .map_err(RepositoryError::DatabaseFailure)?;

        let (
            session_id, ticket_number, registration_number, floor_name, slot_number,
            entry_time, exit_time, hourly_rate, grace_period, stored_amount,
        ) = row.ok_or(RepositoryError::SessionNotAwaitingPayment)?;

        let fee = calculate_parking_fee(entry_time, exit_time, hourly_rate, grace_period)
            .map_err(map_fee_error)?;

        if fee.amount_paise != stored_amount {
            return Err(RepositoryError::CheckoutAmountOverflow);
        }

        Ok(CheckoutQuote {
            session_id,
            ticket_number,
            registration_number,
            floor_name,
            slot_number,
            entry_time_unix: entry_time,
            exit_time_unix: exit_time,
            duration_seconds: fee.duration_seconds,
            grace_period_minutes: grace_period,
            billable_seconds: fee.billable_seconds,
            billable_hours: fee.billable_hours,
            hourly_rate_paise: hourly_rate,
            amount_paise: stored_amount,
        })
    }
}

impl CheckoutRepository for SqliteCheckoutRepository<'_> {
    fn find_session_for_checkout(
        &self,
        registration_number: &str,
    ) -> Result<CheckoutSession, RepositoryError> {
        self.connection
            .query_row(
                "SELECT ps.session_id, ps.ticket_number, v.registration_number, f.floor_name, s.slot_number,
                        ps.entry_time, ps.hourly_rate_snapshot_paise, ps.grace_period_minutes_snapshot,
                        ps.status, ps.exit_time, ps.total_amount_paise
                 FROM parking_sessions ps
                 JOIN vehicles v ON v.vehicle_id = ps.vehicle_id
                 JOIN parking_slots s ON s.slot_id = ps.slot_id
                 JOIN parking_floors f ON f.floor_id = s.floor_id
                 WHERE v.registration_number = ?1 AND ps.status IN ('ACTIVE','AWAITING_PAYMENT')
                 ORDER BY ps.session_id DESC LIMIT 1",
                params![registration_number],
                |r| {
                    Ok(CheckoutSession {
                        session_id: r.get(0)?,
                        ticket_number: r.get(1)?,
                        registration_number: r.get(2)?,
                        floor_name: r.get(3)?,
                        slot_number: r.get(4)?,
                        entry_time_unix: r.get(5)?,
                        hourly_rate_snapshot_paise: r.get(6)?,
                        grace_period_minutes_snapshot: r.get(7)?,
                        status: r.get(8)?,
                        exit_time_unix: r.get(9)?,
                        total_amount_paise: r.get(10)?,
                    })
                },
            )
            .optional()
            .map_err(RepositoryError::DatabaseFailure)?
            .ok_or(RepositoryError::SessionNotFound)
    }

    fn prepare_checkout(
        &mut self,
        session_id: i64,
        exit_time_unix: i64,
        amount_paise: i64,
    ) -> Result<CheckoutQuote, RepositoryError> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let updated = tx
            .execute(
                "UPDATE parking_sessions
                 SET exit_time = ?2, total_amount_paise = ?3, status = 'AWAITING_PAYMENT'
                 WHERE session_id = ?1 AND status = 'ACTIVE' AND exit_time IS NULL",
                params![session_id, exit_time_unix, amount_paise],
            )
            .map_err(RepositoryError::DatabaseFailure)?;

        if updated == 0 {
            let status: Option<String> = tx
                .query_row(
                    "SELECT status FROM parking_sessions WHERE session_id = ?1",
                    params![session_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(RepositoryError::DatabaseFailure)?;

            if status.as_deref() != Some("AWAITING_PAYMENT") {
                return Err(RepositoryError::SessionNotActive);
            }
        }

        let quote = Self::read_quote(&tx, session_id)?;
        tx.commit().map_err(RepositoryError::DatabaseFailure)?;
        Ok(quote)
    }
}

fn map_fee_error(error: ParkingFeeError) -> RepositoryError {
    match error {
        ParkingFeeError::InvalidTimeRange => RepositoryError::InvalidCheckoutTime,
        ParkingFeeError::InvalidTariff => RepositoryError::InvalidCheckoutTariff,
        ParkingFeeError::AmountOverflow => RepositoryError::CheckoutAmountOverflow,
    }
}
