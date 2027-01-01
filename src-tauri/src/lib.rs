pub mod commands;
pub mod database;
pub mod domain;
pub mod errors;
pub mod models;
pub mod repository;
pub mod security;
pub mod services;
pub mod session;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;

            let database_path = app_data_dir.join("parkwise.sqlite3");
            let connection = database::open_database(&database_path)
                .map_err(|error| std::io::Error::other(error.to_string()))?;

            app.manage(database::DatabaseState::new(connection));
            app.manage(session::SessionManager::new());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::register_operator,
            commands::login,
            commands::logout,
            commands::get_current_operator,
            commands::list_floors,
            commands::create_floor,
            commands::update_floor,
            commands::delete_floor,
            commands::list_slots,
            commands::create_slot,
            commands::update_slot,
            commands::delete_slot,
            commands::get_facility_overview,
            commands::get_floor_availability,
            commands::get_slot_availability,
            commands::set_floor_availability,
            commands::set_slot_availability,
            commands::get_available_slots,
            commands::check_in,
            commands::confirm_payment,
            commands::get_parking_settings,
            commands::update_parking_settings,
            commands::prepare_checkout
        ])
        .run(tauri::generate_context!())
        .expect("error while running ParkWise");
}
