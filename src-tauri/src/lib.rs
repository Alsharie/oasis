mod commands;
mod engine;
mod history;
mod overlay;
mod probe;
mod runtime;
mod settings;
mod state;
mod tray;

use state::AppState;
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let state = AppState::init(app.handle())?;
            app.manage(Arc::new(state));
            runtime::spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::get_settings,
            commands::save_settings,
            commands::postpone,
            commands::skip,
            commands::emergency_exit,
            commands::take_break_now,
            commands::pause,
            commands::resume,
            commands::get_today,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
