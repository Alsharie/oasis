//! Commands the UI calls. Plain functions too, so the tray can reuse them.

use crate::engine::{EngineConfig, EngineError, Snapshot};
use crate::history::{DaySummary, eye_score, local_day_bounds};
use crate::runtime::{apply_events, emit_snapshot, next_six_am};
use crate::settings::{self, Settings};
use crate::state::{AppState, now_secs};
use crate::runtime::TODAY_EVENT;
use crate::training::{self, Exercise, Step};
use chrono::Datelike;
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayStats {
    pub summary: DaySummary,
    pub eye_score: u8,
    pub trained_today: bool,
    pub streak: u32,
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
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    let current = st(&app).settings.lock().unwrap().clone();
    apply_settings(&app, settings::keep_backend_fields(settings, &current))
}

/// Store, persist and apply settings everywhere (engine, autostart, windows).
fn apply_settings(app: &AppHandle, settings: Settings) -> Result<Settings, String> {
    let app = app.clone();
    let s = settings.sanitized();
    let state = st(&app);
    settings::save(&state.settings_path, &s).map_err(|e| e.to_string())?;
    *state.settings.lock().unwrap() = s.clone();
    state.engine.lock().unwrap().set_config(EngineConfig::from(&s));
    apply_autostart(&app, s.start_with_windows);
    emit_snapshot(&app);
    Ok(s)
}

/// Write all history as CSV to `path` (chosen in the save dialog).
#[tauri::command]
pub fn export_csv(app: AppHandle, path: String) -> Result<(), String> {
    let state = st(&app);
    let csv = {
        let mut tracker = state.wellness.lock().unwrap();
        let history = state.history.lock().unwrap();
        tracker.flush(&history).map_err(|e| e.to_string())?;
        history.csv().map_err(|e| e.to_string())?
    };
    std::fs::write(&path, csv).map_err(|e| e.to_string())
}

/// Delete all history and go back to default settings. The UI confirms first.
#[tauri::command]
pub fn reset_all_data(app: AppHandle) -> Result<Settings, String> {
    {
        let state = st(&app);
        let mut tracker = state.wellness.lock().unwrap();
        state.history.lock().unwrap().clear_all().map_err(|e| e.to_string())?;
        *tracker = Default::default();
    }
    let _ = app.emit(TODAY_EVENT, ());
    apply_settings(&app, Settings::default())
        .map_err(|e| format!("History deleted, but settings could not be reset. {e}"))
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

#[tauri::command]
pub fn take_long_break(app: AppHandle) -> Result<(), String> {
    act(&app, |e, now| e.start_manual(crate::engine::BreakKind::Long, now))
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
    let now = now_secs() as i64;
    let (from, to) = local_day_bounds(now);
    let state = st(&app);
    let h = state.history.lock().unwrap();
    let summary = h.summary(from, to).unwrap_or_default();
    let trained_today = h.training_count(from, to).unwrap_or(0) > 0;
    let streak = h.training_streak(now).unwrap_or(0);
    let checkin = h.checkin_on(from, to).ok().flatten().map(|(s, _)| s);
    TodayStats { eye_score: eye_score(&summary, trained_today, checkin), summary, trained_today, streak }
}

fn current_level(state: &AppState) -> f32 {
    let difficulty = state.settings.lock().unwrap().difficulty;
    let streak = state.history.lock().unwrap().training_streak(now_secs() as i64).unwrap_or(0);
    training::level(difficulty, streak)
}

/// The mini routine for the long break now showing (empty if turned off).
#[tauri::command]
pub fn get_long_break_routine(app: AppHandle) -> Vec<Step> {
    let state = st(&app);
    let (on, long_secs) = {
        let s = state.settings.lock().unwrap();
        (s.training_in_long_breaks, s.long_duration_min as u64 * 60)
    };
    if !on {
        return Vec::new();
    }
    let break_secs = state.engine.lock().unwrap().snapshot(now_secs()).break_total.unwrap_or(long_secs);
    let day = chrono::Local::now().date_naive().num_days_from_ce() as u64;
    training::mini_routine(day, break_secs, current_level(&state))
}

#[tauri::command]
pub fn get_full_session(app: AppHandle) -> Vec<Step> {
    training::full_session(current_level(&st(&app)))
}

/// Open (or focus) the training window.
#[tauri::command]
pub fn start_training(app: AppHandle) {
    if let Some(w) = app.get_webview_window("training") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    // Build off the main thread (see overlay.rs).
    std::thread::spawn(move || {
        let built = WebviewWindowBuilder::new(&app, "training", WebviewUrl::App("training".into()))
            .title("Blinkwell — Eye training")
            .inner_size(760.0, 560.0)
            .min_inner_size(640.0, 480.0)
            .center()
            .build();
        if let Err(e) = built {
            eprintln!("training window: {e}");
        }
    });
}

/// Record a finished routine ("mini" or "full"); returns the new streak.
#[tauri::command]
pub fn finish_training(app: AppHandle, kind: String) -> Result<u32, String> {
    let kind = match kind.as_str() {
        "mini" | "full" => kind,
        _ => return Err("kind must be mini or full".into()),
    };
    let now = now_secs() as i64;
    let state = st(&app);
    let h = state.history.lock().unwrap();
    h.record_training(now, &kind).map_err(|e| e.to_string())?;
    let streak = h.training_streak(now).map_err(|e| e.to_string())?;
    drop(h);
    let _ = app.emit(TODAY_EVENT, ());
    Ok(streak)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckinResult {
    pub red_flag: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkin {
    pub score: u8,
    pub symptoms: Vec<String>,
}

#[tauri::command]
pub fn submit_checkin(app: AppHandle, score: u8, symptoms: Vec<String>) -> Result<CheckinResult, String> {
    let (score, symptoms) = crate::checkin::clean(score, &symptoms);
    st(&app)
        .history
        .lock()
        .unwrap()
        .record_checkin(now_secs() as i64, score, &symptoms)
        .map_err(|e| e.to_string())?;
    st(&app).wellness.lock().unwrap().refresh();
    let _ = app.emit(TODAY_EVENT, ());
    let red_flag = crate::checkin::has_red_flag(&symptoms);
    if red_flag {
        // Also as a system notification, so it outlives the break overlay it may come from.
        let _ = app
            .notification()
            .builder()
            .title("Please see an eye doctor or urgent care now")
            .body("These symptoms can be signs of a problem that needs a doctor today. Blinkwell can't assess them.")
            .show();
    }
    Ok(CheckinResult { red_flag })
}

#[tauri::command]
pub fn get_checkin_today(app: AppHandle) -> Option<Checkin> {
    let (from, to) = local_day_bounds(now_secs() as i64);
    let c = st(&app).history.lock().unwrap().checkin_on(from, to).ok().flatten();
    c.map(|(score, symptoms)| Checkin { score, symptoms })
}

#[tauri::command]
pub fn get_checkin_series(app: AppHandle, days: u32) -> Vec<Option<u8>> {
    st(&app).history.lock().unwrap().checkin_series(now_secs() as i64, days.min(366)).unwrap_or_default()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenStatus {
    pub supported: bool,
    pub night_light: bool,
}

#[tauri::command]
pub fn get_screen_status() -> ScreenStatus {
    ScreenStatus {
        supported: !crate::screen::UNSUPPORTED.load(std::sync::atomic::Ordering::SeqCst),
        night_light: crate::screen::night_light_on(),
    }
}

/// Preview colour for a colour temperature, as 0..1 channel multipliers.
#[tauri::command]
pub fn kelvin_rgb(kelvin: u32) -> (f32, f32, f32) {
    crate::screen::kelvin_to_rgb(kelvin)
}

#[tauri::command]
pub fn mark_exercise_seen(app: AppHandle, exercise: Exercise) {
    let state = st(&app);
    let mut s = state.settings.lock().unwrap();
    if !s.seen_exercises.contains(&exercise) {
        s.seen_exercises.push(exercise);
        if let Err(e) = settings::save(&state.settings_path, &s) {
            eprintln!("settings: {e}");
        }
    }
}
