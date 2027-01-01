use serde::Serialize;

/// Current facility-wide pricing configuration. Monetary values are stored in paise.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ParkingSettings {
    pub hourly_rate_paise: i64,
    pub grace_period_minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateParkingSettings {
    pub hourly_rate_paise: i64,
    pub grace_period_minutes: i64,
}
