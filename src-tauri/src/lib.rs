mod checkin;
mod screen;
mod blink;
mod reminders;
mod training;
mod commands;
mod engine;
mod history;
mod overlay;
mod probe;
mod runtime;
mod settings;
mod state;
mod tray;
mod wellness;

use state::AppState;
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

pub fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            // Undo any warm/dim ramp left behind by a crash.
            screen::reset();
            let state = AppState::init(&handle)?;
            let (first_run, start_with_windows) = (state.first_run, state.settings.lock().unwrap().start_with_windows);
            app.manage(Arc::new(state));
            tray::build(&handle)?;

            // Closing the window only hides it; "Quit" in the tray exits.
            if let Some(main) = handle.get_webview_window("main") {
                let w = main.clone();
                main.on_window_event(move |ev| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = ev {
                        api.prevent_close();
                        let _ = w.hide();
                    }
                });
            }
            commands::apply_autostart(&handle, start_with_windows);
            let minimized = std::env::args().any(|a| a == "--minimized");
            if first_run || !minimized {
                show_main(&handle);
            }
            runtime::spawn(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            reminders::reminder_ready,
            reminders::answer_reminder,
            reminders::preview_reminder,
            wellness::focus_action,
            wellness::log_water,
            wellness::week_report,
            commands::get_snapshot,
            commands::get_settings,
            commands::save_settings,
            commands::postpone,
            commands::skip,
            commands::emergency_exit,
            commands::take_break_now,
            commands::take_long_break,
            commands::pause,
            commands::resume,
            commands::get_today,
            commands::get_long_break_routine,
            commands::get_full_session,
            commands::start_training,
            commands::finish_training,
            commands::mark_exercise_seen,
            commands::get_screen_status,
            commands::kelvin_rgb,
            commands::submit_checkin,
            commands::get_checkin_today,
            commands::get_checkin_series,
            commands::export_csv,
            commands::reset_all_data,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app.try_state::<Arc<AppState>>() {
                    let mut tracker = state.wellness.lock().unwrap();
                    if let Err(e) = tracker.flush(&state.history.lock().unwrap()) {
                        eprintln!("activity: {e}");
                    }
                }
                // Never leave the screen warm or dim after quitting.
                screen::reset();
            }
        });
}
