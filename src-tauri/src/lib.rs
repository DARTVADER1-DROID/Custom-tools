pub mod database;
pub mod domain;
pub mod errors;
pub mod models;
pub mod repository;
pub mod security;
pub mod services;
pub mod session;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // One process-local session shared by all Tauri commands.
        .manage(session::SessionManager::new())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .run(tauri::generate_context!())
        .expect("error while running ParkWise");
}
