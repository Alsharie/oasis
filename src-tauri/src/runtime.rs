//! The 1-second loop and the single place engine events take effect.

use crate::engine::{EngineEvent, Outcome, Snapshot};
use crate::state::{AppState, now_secs};
use crate::{overlay, tray};
use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone};
use std::sync::Arc;
use std::time::Duration as StdDuration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

pub const SNAPSHOT_EVENT: &str = "eyeguard://snapshot";

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(StdDuration::from_secs(1));
            tick_once(&app);
        }
    });
}

fn tick_once(app: &AppHandle) {
    let st = app.state::<Arc<AppState>>();
    let (idle, suppressed) = (st.probe.idle_secs(), st.probe.suppressed());
    let events = st.engine.lock().unwrap().tick(now_secs(), idle, suppressed);
    apply_events(app, events);
    emit_snapshot(app);
    overlay::reconcile_now(app);
}

pub fn apply_events(app: &AppHandle, events: Vec<EngineEvent>) {
    let st = app.state::<Arc<AppState>>();
    let now = now_secs() as i64;
    for e in events {
        match e {
            EngineEvent::BreakStarted { .. } => overlay::open_all(app),
            EngineEvent::BreakEnded { kind, outcome } => {
                overlay::close_all(app);
                record(&st, now, kind, outcome);
            }
            EngineEvent::IdleBreak(kind) => record(&st, now, kind, Outcome::Taken),
            EngineEvent::HeadsUp(_) => {
                let _ = app.notification().builder().title("EyeGuard").body("Break in 30 seconds").show();
            }
        }
    }
}

fn record(st: &AppState, now: i64, kind: crate::engine::BreakKind, outcome: Outcome) {
    if let Err(e) = st.history.lock().unwrap().record(now, kind, outcome) {
        eprintln!("history: {e}");
    }
}

/// Push the current state to every window and the tray.
pub fn emit_snapshot(app: &AppHandle) -> Snapshot {
    let snap = app.state::<Arc<AppState>>().engine.lock().unwrap().snapshot(now_secs());
    let _ = app.emit(SNAPSHOT_EVENT, &snap);
    tray::update(app, &snap);
    snap
}

/// The next local 06:00 strictly after `now` ("pause until tomorrow").
pub fn next_six_am(now: DateTime<Local>) -> DateTime<Local> {
    let six = NaiveTime::from_hms_opt(6, 0, 0).unwrap();
    let mut day = now.date_naive();
    loop {
        if let Some(t) = Local.from_local_datetime(&day.and_time(six)).earliest() {
            if t > now {
                return t;
            }
        }
        day += Duration::days(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};

    #[test]
    fn pause_until_tomorrow_is_next_6am() {
        let at = |y, m, d, h| Local.with_ymd_and_hms(y, m, d, h, 0, 0).unwrap();
        assert_eq!(next_six_am(at(2026, 12, 19, 23)), at(2026, 12, 20, 6));
        assert_eq!(next_six_am(at(2026, 12, 19, 5)), at(2026, 12, 19, 6));
        assert_eq!(next_six_am(at(2026, 12, 19, 6)), at(2026, 12, 20, 6));
    }
}
