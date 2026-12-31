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

            // All commands and services will share this one process-wide connection.
            app.manage(database::DatabaseState::new(connection));
            app.manage(session::SessionManager::new());

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running ParkWise");
}
