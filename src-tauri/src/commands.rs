//! Commands the UI calls. Plain functions too, so the tray can reuse them.

use crate::engine::{EngineConfig, EngineError, Snapshot};
use crate::history::{DaySummary, eye_score, local_day_bounds};
use crate::runtime::{apply_events, emit_snapshot, next_six_am};
use crate::settings::{self, Settings};
use crate::state::{AppState, now_secs};
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayStats {
    pub summary: DaySummary,
    pub eye_score: u8,
}

fn st(app: &AppHandle) -> Arc<AppState> {
    app.state::<Arc<AppState>>().inner().clone()
}

fn err(e: EngineError) -> String {
    format!("{e:?}")
}

/// Run an engine action, apply its events and push a fresh snapshot.
fn act(
    app: &AppHandle,
    f: impl FnOnce(&mut crate::engine::Engine, u64) -> Result<Vec<crate::engine::EngineEvent>, EngineError>,
) -> Result<(), String> {
    let events = f(&mut st(app).engine.lock().unwrap(), now_secs()).map_err(err)?;
    apply_events(app, events);
    emit_snapshot(app);
    Ok(())
}

#[tauri::command]
pub fn get_snapshot(app: AppHandle) -> Snapshot {
    st(&app).engine.lock().unwrap().snapshot(now_secs())
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    st(&app).settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Settings {
    let s = settings.sanitized();
    let state = st(&app);
    if let Err(e) = settings::save(&state.settings_path, &s) {
        eprintln!("settings: {e}");
    }
    *state.settings.lock().unwrap() = s.clone();
    state.engine.lock().unwrap().set_config(EngineConfig::from(&s));
    apply_autostart(&app, s.start_with_windows);
    emit_snapshot(&app);
    s
}

/// Match Windows autostart to the setting. Skipped in debug builds so a dev
/// binary never registers itself to start with Windows.
pub fn apply_autostart(app: &AppHandle, on: bool) {
    if cfg!(debug_assertions) {
        return;
    }
    let al = app.autolaunch();
    let res = if on { al.enable() } else { al.disable() };
    if let Err(e) = res {
        eprintln!("autostart: {e}");
    }
}

#[tauri::command]
pub fn postpone(app: AppHandle) -> Result<(), String> {
    act(&app, |e, now| e.postpone(now))
}

#[tauri::command]
pub fn skip(app: AppHandle) -> Result<(), String> {
    act(&app, |e, now| e.skip(now))
}

#[tauri::command]
pub fn emergency_exit(app: AppHandle) -> Result<(), String> {
    act(&app, |e, now| e.emergency_exit(now))
}

#[tauri::command]
pub fn take_break_now(app: AppHandle) -> Result<(), String> {
    act(&app, |e, now| e.take_break_now(now))
}

/// `None` pauses until the next local 06:00.
#[tauri::command]
pub fn pause(app: AppHandle, minutes: Option<u32>) -> Result<(), String> {
    let until = match minutes {
        Some(m) => now_secs() + m as u64 * 60,
        None => next_six_am(chrono::Local::now()).timestamp() as u64,
    };
    act(&app, |e, _| e.pause_until(until).map(|_| Vec::new()))
}

#[tauri::command]
pub fn resume(app: AppHandle) {
    st(&app).engine.lock().unwrap().resume();
    emit_snapshot(&app);
}

#[tauri::command]
pub fn get_today(app: AppHandle) -> TodayStats {
    let (from, to) = local_day_bounds(now_secs() as i64);
    let summary = st(&app).history.lock().unwrap().summary(from, to).unwrap_or_default();
    TodayStats { eye_score: eye_score(&summary), summary }
}
