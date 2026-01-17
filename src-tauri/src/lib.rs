mod models;
mod workspace;
mod commands;
mod persistence;

use workspace::AppState;
use crate::persistence as persistence_module;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize workspace directory on startup
    if let Err(e) = persistence_module::init_workspace_dir() {
        eprintln!("Warning: Failed to initialize workspace directory: {}", e);
    }
    
    // Create AppState (loads workspace from file)
    let app_state = AppState::new().unwrap_or_else(|e| {
        eprintln!("Warning: Failed to load workspace: {}. Using empty workspace.", e);
        AppState::default()
    });
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::create_service,
            commands::get_workspace,
            commands::switch_environment,
            commands::update_service_environments,
            commands::update_service,
            commands::create_endpoint,
            commands::execute_request,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
