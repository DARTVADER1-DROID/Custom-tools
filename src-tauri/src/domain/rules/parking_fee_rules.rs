#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParkingFee {
    pub duration_seconds: i64,
    pub billable_seconds: i64,
    pub billable_hours: i64,
    pub amount_paise: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParkingFeeError {
    InvalidTimeRange,
    InvalidTariff,
    AmountOverflow,
}

/// Calculates the fee using the tariff snapshot captured at check-in.
///
/// Grace time is deducted before rounding billable time up to a whole hour.
/// Wide intermediate arithmetic prevents overflow while converting a large
/// grace period or multiplying the hourly rate.
pub fn calculate_parking_fee(
    entry_time_unix: i64,
    exit_time_unix: i64,
    hourly_rate_paise: i64,
    grace_period_minutes: i64,
) -> Result<ParkingFee, ParkingFeeError> {
    if entry_time_unix < 0 || exit_time_unix < entry_time_unix {
        return Err(ParkingFeeError::InvalidTimeRange);
    }

    if hourly_rate_paise <= 0 || grace_period_minutes < 0 {
        return Err(ParkingFeeError::InvalidTariff);
    }

    let duration_seconds = exit_time_unix
        .checked_sub(entry_time_unix)
        .ok_or(ParkingFeeError::InvalidTimeRange)?;

    let grace_seconds = u128::try_from(grace_period_minutes)
        .map_err(|_| ParkingFeeError::InvalidTariff)?
        .checked_mul(60)
        .ok_or(ParkingFeeError::AmountOverflow)?;

    let duration = u128::try_from(duration_seconds)
        .map_err(|_| ParkingFeeError::InvalidTimeRange)?;
    let billable = duration.saturating_sub(grace_seconds);

    if billable == 0 {
        return Ok(ParkingFee {
            duration_seconds,
            billable_seconds: 0,
            billable_hours: 0,
            amount_paise: 0,
        });
    }

    let billable_hours = billable / 3_600 + u128::from(billable % 3_600 != 0);
    let amount = u128::try_from(hourly_rate_paise)
        .map_err(|_| ParkingFeeError::InvalidTariff)?
        .checked_mul(billable_hours)
        .ok_or(ParkingFeeError::AmountOverflow)?;

    Ok(ParkingFee {
        duration_seconds,
        billable_seconds: i64::try_from(billable)
            .map_err(|_| ParkingFeeError::AmountOverflow)?,
        billable_hours: i64::try_from(billable_hours)
            .map_err(|_| ParkingFeeError::AmountOverflow)?,
        amount_paise: i64::try_from(amount)
            .map_err(|_| ParkingFeeError::AmountOverflow)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_inside_grace_period_is_free() {
        let fee = calculate_parking_fee(1_000, 1_120, 6_000, 1_440).unwrap();
        assert_eq!(fee, ParkingFee {
            duration_seconds: 120,
            billable_seconds: 0,
            billable_hours: 0,
            amount_paise: 0,
        });
    }

    #[test]
    fn exact_grace_period_is_free() {
        let fee = calculate_parking_fee(1_000, 1_600, 6_000, 10).unwrap();
        assert_eq!(fee.billable_seconds, 0);
        assert_eq!(fee.amount_paise, 0);
    }

    #[test]
    fn one_billable_second_rounds_up_to_one_hour() {
        let fee = calculate_parking_fee(1_000, 1_601, 6_000, 10).unwrap();
        assert_eq!(fee.billable_seconds, 1);
        assert_eq!(fee.billable_hours, 1);
        assert_eq!(fee.amount_paise, 6_000);
    }

    #[test]
    fn partial_billable_hour_rounds_up() {
        let fee = calculate_parking_fee(1_000, 4_601, 6_000, 10).unwrap();
        assert_eq!(fee.billable_seconds, 3_001);
        assert_eq!(fee.billable_hours, 1);
        assert_eq!(fee.amount_paise, 6_000);
    }

    #[test]
    fn rejects_invalid_time_range() {
        assert_eq!(
            calculate_parking_fee(2_000, 1_999, 6_000, 10),
            Err(ParkingFeeError::InvalidTimeRange)
        );
    }

    #[test]
    fn rejects_invalid_tariff() {
        assert_eq!(
            calculate_parking_fee(1_000, 1_100, 0, 10),
            Err(ParkingFeeError::InvalidTariff)
        );
        assert_eq!(
            calculate_parking_fee(1_000, 1_100, 6_000, -1),
            Err(ParkingFeeError::InvalidTariff)
        );
    }

    #[test]
    fn reports_amount_overflow() {
        assert_eq!(
            calculate_parking_fee(0, i64::MAX, i64::MAX, 0),
            Err(ParkingFeeError::AmountOverflow)
        );
    }
}
