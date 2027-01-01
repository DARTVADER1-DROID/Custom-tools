use rusqlite::{
    params,
    Connection,
    OptionalExtension,
    TransactionBehavior,
};

use crate::{
    errors::repository_error::RepositoryError,
    models::{
        payment::ConfirmPayment,
        payment_receipt::PaymentReceipt,
    },
    repository::interfaces::payment_repository::PaymentRepository,
};

pub struct SqlitePaymentRepository<'a> {
    connection: &'a mut Connection,
}

impl<'a> SqlitePaymentRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self {
        Self { connection }
    }
}

impl PaymentRepository for SqlitePaymentRepository<'_> {
    fn confirm_payment(
        &mut self,
        command: &ConfirmPayment,
    ) -> Result<PaymentReceipt, RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        // Read and validate the authoritative checkout result inside the
        // same write transaction used for payment confirmation.
        let session: Option<(
            String,
            Option<i64>,
            Option<i64>,
            String,
            String,
        )> = transaction.query_row(
            "SELECT
                ps.status,
                ps.total_amount_paise,
                ps.exit_time,
                ps.ticket_number,
                v.registration_number
             FROM parking_sessions AS ps
             INNER JOIN vehicles AS v
                ON v.vehicle_id = ps.vehicle_id
             WHERE ps.session_id = ?1",
            params![command.session_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()
        .map_err(RepositoryError::DatabaseFailure)?;

        let (status, stored_amount, exit_time, ticket_number, registration_number) =
            session.ok_or(RepositoryError::SessionNotFound)?;

        if status == "COMPLETED" {
            return Err(RepositoryError::PaymentAlreadyRecorded);
        }

        if status != "AWAITING_PAYMENT" || exit_time.is_none() {
            return Err(RepositoryError::SessionNotAwaitingPayment);
        }

        let expected_amount =
            stored_amount.ok_or(RepositoryError::SessionNotAwaitingPayment)?;

        if expected_amount != command.amount_paise {
            return Err(RepositoryError::PaymentAmountMismatch);
        }

        if let Some(reference) = command.transaction_reference.as_deref() {
            let reference_exists: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1
                    FROM payments
                    WHERE transaction_reference = ?1
                )",
                params![reference],
                |row| row.get(0),
            )
            .map_err(RepositoryError::DatabaseFailure)?;

            if reference_exists {
                return Err(RepositoryError::DuplicateTransactionReference);
            }
        }

        transaction.execute(
            "INSERT INTO payments (
                session_id,
                amount_paise,
                payment_method,
                transaction_reference,
                verified_by_user_id,
                verified_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                command.session_id,
                command.amount_paise,
                command.payment_method.as_db_value(),
                command.transaction_reference,
                command.operator_id,
                command.verified_at_unix,
            ],
        )
        .map_err(RepositoryError::DatabaseFailure)?;

        let payment_id = transaction.last_insert_rowid();

        let updated = transaction.execute(
            "UPDATE parking_sessions
             SET status = 'COMPLETED'
             WHERE session_id = ?1
               AND status = 'AWAITING_PAYMENT'
               AND total_amount_paise = ?2
               AND exit_time IS NOT NULL",
            params![command.session_id, command.amount_paise],
        )
        .map_err(RepositoryError::DatabaseFailure)?;

        if updated != 1 {
            return Err(RepositoryError::SessionNotAwaitingPayment);
        }

        transaction.commit()
            .map_err(RepositoryError::DatabaseFailure)?;

        Ok(PaymentReceipt {
            payment_id,
            session_id: command.session_id,
            ticket_number,
            registration_number,
            amount_paise: command.amount_paise,
            payment_method: command.payment_method.as_db_value().to_string(),
            transaction_reference: command.transaction_reference.clone(),
            verified_by_user_id: command.operator_id,
            verified_at: command.verified_at_unix,
        })
    }
}
