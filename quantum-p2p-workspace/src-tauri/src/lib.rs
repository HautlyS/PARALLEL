//! Tauri application library

mod commands;
mod state;

use state::AppState;
use tauri::Manager;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tauri::Builder::default()
        .setup(|app| {
            // Initialize app state
            let state = AppState::new();
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::create_workspace,
            commands::get_workspace_info,
            commands::share_file,
            commands::share_text,
            commands::download_file,
            commands::get_shared_files,
            commands::add_peer,
            commands::get_peers,
            commands::get_quantum_stats,
            commands::optimize_peers,
            commands::get_node_id,
            commands::shutdown_workspace,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
