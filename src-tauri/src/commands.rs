use serde::Deserialize;
use tauri::State;

use crate::{
    database::DatabaseState,
    errors::session_error::SessionError,
    models::{
        available_slot::AvailableSlot,
        check_in::{CheckInRequest, SlotSelection},
        floor_management::{NewFloor, UpdateFloor},
        operator::Operator,
        payment::{ConfirmPaymentRequest, PaymentMethod},
        parking_settings::UpdateParkingSettings,
        slot_management::{NewSlot, UpdateSlot},
    },
    repository::implementations::{
        sqlite_check_in_repository::SqliteCheckInRepository,
        sqlite_facility_availability_repository::SqliteFacilityAvailabilityRepository,
        sqlite_floor_management_repository::SqliteFloorManagementRepository,
        sqlite_operator_repository::SqliteOperatorRepository,
        sqlite_payment_repository::SqlitePaymentRepository,
        sqlite_parking_settings_repository::SqliteParkingSettingsRepository,
        sqlite_checkout_repository::SqliteCheckoutRepository,
        sqlite_slot_management_repository::SqliteSlotManagementRepository,
        sqlite_user_authentication_repository::SqliteUserAuthenticationRepository,
    },
    security::implementations::{
        argon2_password_hasher::Argon2PasswordHasher,
        argon2_password_verifier::Argon2PasswordVerifier,
    },
    services::{
        check_in_service::CheckInService,
        facility_availability_service::FacilityAvailabilityService,
        floor_management_service::FloorManagementService,
        login_service::LoginService,
        payment_service::PaymentService,
        parking_settings_service::ParkingSettingsService,
        checkout_service::CheckoutService,
        registration_service::RegistrationService,
        slot_management_service::SlotManagementService,
    },
    session::session_manager::SessionManager,
};

fn require_operator(session: &SessionManager) -> Result<Operator, String> {
    session.current_operator().map_err(|error| match error {
        SessionError::NotAuthenticated => "Please sign in to continue.".to_string(),
        _ => "The application session is unavailable. Restart the application.".to_string(),
    })
}

fn lock_database(state: &DatabaseState) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, String> {
    state.connection.lock().map_err(|_| "The local database is unavailable. Restart ParkWise.".to_string())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsInput {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloorInput {
    pub floor_name: String,
    pub floor_number: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotInput {
    pub floor_id: i64,
    pub slot_number: String,
    pub vehicle_type: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckInInput {
    pub registration_number: String,
    pub vehicle_type: String,
    pub selection_mode: String,
    pub slot_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityInput {
    pub target_id: i64,
    pub is_available: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub session_id: i64,
    pub amount_paise: i64,
    pub payment_method: String,
    pub transaction_reference: Option<String>,
}

#[tauri::command]
pub fn register_operator(input: CredentialsInput, database: State<'_, DatabaseState>) -> Result<Operator, String> {
    let mut connection = lock_database(&database)?;
    let hasher = Argon2PasswordHasher::new().map_err(|_| "Password security could not be initialized.".to_string())?;
    let repository = SqliteOperatorRepository::new(&connection);
    RegistrationService::new(repository, hasher)
        .register(&input.username, &input.password)
        .map_err(|error| error.user_message().to_string())
}

#[tauri::command]
pub fn login(input: CredentialsInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<Operator, String> {
    let connection = lock_database(&database)?;
    let verifier = Argon2PasswordVerifier::new().map_err(|_| "Password security could not be initialized.".to_string())?;
    let repository = SqliteUserAuthenticationRepository::new(&connection);
    let operator = LoginService::new(repository, verifier)
        .login(&input.username, &input.password)
        .map_err(|error| error.user_message().to_string())?;
    session.login(operator.clone()).map_err(|_| "An operator is already signed in.".to_string())?;
    Ok(operator)
}

#[tauri::command]
pub fn logout(session: State<'_, SessionManager>) -> Result<(), String> {
    session.logout().map_err(|_| "Unable to end the current session.".to_string())
}

#[tauri::command]
pub fn get_current_operator(session: State<'_, SessionManager>) -> Result<Option<Operator>, String> {
    match session.current_operator() {
        Ok(operator) => Ok(Some(operator)),
        Err(SessionError::NotAuthenticated) => Ok(None),
        Err(_) => Err("The application session is unavailable.".to_string()),
    }
}

#[tauri::command]
pub fn list_floors(database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<Vec<crate::models::floor_management::Floor>, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FloorManagementService::new(SqliteFloorManagementRepository::new(&mut connection))
        .list_floors().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_floor(input: FloorInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::floor_management::Floor, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FloorManagementService::new(SqliteFloorManagementRepository::new(&mut connection))
        .create_floor(NewFloor { floor_name: input.floor_name, floor_number: input.floor_number })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_floor(floor_id: i64, input: FloorInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::floor_management::Floor, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FloorManagementService::new(SqliteFloorManagementRepository::new(&mut connection))
        .update_floor(floor_id, UpdateFloor { floor_name: input.floor_name, floor_number: input.floor_number })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_floor(floor_id: i64, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<(), String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FloorManagementService::new(SqliteFloorManagementRepository::new(&mut connection))
        .delete_floor(floor_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_slots(floor_id: Option<i64>, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<Vec<crate::models::slot_management::ParkingSlot>, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    SlotManagementService::new(SqliteSlotManagementRepository::new(&mut connection))
        .list_slots(floor_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_slot(input: SlotInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::slot_management::ParkingSlot, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    SlotManagementService::new(SqliteSlotManagementRepository::new(&mut connection))
        .create_slot(NewSlot { floor_id: input.floor_id, slot_number: input.slot_number, vehicle_type: input.vehicle_type })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_slot(slot_id: i64, input: SlotInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::slot_management::ParkingSlot, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    SlotManagementService::new(SqliteSlotManagementRepository::new(&mut connection))
        .update_slot(slot_id, UpdateSlot { floor_id: input.floor_id, slot_number: input.slot_number, vehicle_type: input.vehicle_type })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_slot(slot_id: i64, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<(), String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    SlotManagementService::new(SqliteSlotManagementRepository::new(&mut connection))
        .delete_slot(slot_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_facility_overview(database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::facility_availability_overview::FacilityAvailabilityOverview, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FacilityAvailabilityService::new(SqliteFacilityAvailabilityRepository::new(&mut connection))
        .get_facility_availability_overview().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_floor_availability(floor_id: i64, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::floor_availability::FloorAvailability, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FacilityAvailabilityService::new(SqliteFacilityAvailabilityRepository::new(&mut connection))
        .get_floor_availability(floor_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_slot_availability(slot_id: i64, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::slot_availability::SlotAvailability, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FacilityAvailabilityService::new(SqliteFacilityAvailabilityRepository::new(&mut connection))
        .get_slot_availability(slot_id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_floor_availability(input: AvailabilityInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<(), String> {
    let operator = require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FacilityAvailabilityService::new(SqliteFacilityAvailabilityRepository::new(&mut connection))
        .set_floor_availability(input.target_id, input.is_available, &operator, input.reason.as_deref())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_slot_availability(input: AvailabilityInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<(), String> {
    let operator = require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    FacilityAvailabilityService::new(SqliteFacilityAvailabilityRepository::new(&mut connection))
        .set_slot_availability(input.target_id, input.is_available, &operator, input.reason.as_deref())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_available_slots(vehicle_type: String, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<Vec<AvailableSlot>, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    CheckInService::new(SqliteCheckInRepository::new(&mut connection))
        .get_available_slots(&vehicle_type).map_err(|error| error.user_message().to_string())
}

#[tauri::command]
pub fn check_in(input: CheckInInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::parking_ticket::ParkingTicket, String> {
    let operator = require_operator(&session)?;
    let selection = match input.selection_mode.as_str() {
        "automatic" => SlotSelection::Automatic,
        "manual" => SlotSelection::Manual { slot_id: input.slot_id.ok_or_else(|| "Choose an available parking slot.".to_string())? },
        _ => return Err("Choose automatic or manual slot selection.".to_string()),
    };
    let mut connection = lock_database(&database)?;
    CheckInService::new(SqliteCheckInRepository::new(&mut connection))
        .check_in(CheckInRequest { registration_number: input.registration_number, vehicle_type: input.vehicle_type, slot_selection: selection }, &operator)
        .map_err(|error| error.user_message().to_string())
}

#[tauri::command]
pub fn confirm_payment(input: PaymentInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::payment_receipt::PaymentReceipt, String> {
    let operator = require_operator(&session)?;
    let method = match input.payment_method.as_str() {
        "UPI" => PaymentMethod::Upi,
        "NO_PAYMENT_REQUIRED" => PaymentMethod::NoPaymentRequired,
        _ => return Err("Select a supported payment method.".to_string()),
    };
    let mut connection = lock_database(&database)?;
    PaymentService::new(SqlitePaymentRepository::new(&mut connection))
        .confirm_payment(ConfirmPaymentRequest { session_id: input.session_id, amount_paise: input.amount_paise, payment_method: method, transaction_reference: input.transaction_reference }, &operator)
        .map_err(|error| error.user_message().to_string())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParkingSettingsInput {
    pub hourly_rate_paise: i64,
    pub grace_period_minutes: i64,
}

#[tauri::command]
pub fn get_parking_settings(database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<Option<crate::models::parking_settings::ParkingSettings>, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    ParkingSettingsService::new(SqliteParkingSettingsRepository::new(&mut connection))
        .get_settings().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn update_parking_settings(input: ParkingSettingsInput, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::parking_settings::ParkingSettings, String> {
    require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    ParkingSettingsService::new(SqliteParkingSettingsRepository::new(&mut connection))
        .update_settings(UpdateParkingSettings {
            hourly_rate_paise: input.hourly_rate_paise,
            grace_period_minutes: input.grace_period_minutes,
        }).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn prepare_checkout(registration_number: String, database: State<'_, DatabaseState>, session: State<'_, SessionManager>) -> Result<crate::models::checkout::CheckoutQuote, String> {
    let operator = require_operator(&session)?;
    let mut connection = lock_database(&database)?;
    CheckoutService::new(SqliteCheckoutRepository::new(&mut connection))
        .prepare_checkout(&registration_number, &operator)
        .map_err(|error| error.user_message().to_string())
}
