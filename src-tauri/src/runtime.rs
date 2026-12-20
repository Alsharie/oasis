//! The 1-second loop and the single place engine events take effect.

use crate::screen::ScreenCtl;
use crate::engine::{EngineEvent, Outcome, Snapshot};
use crate::state::{AppState, now_secs};
use crate::{overlay, tray};
use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone};
use std::sync::Arc;
use std::time::Duration as StdDuration;
use tauri::{AppHandle, Emitter, Manager};
use crate::reminders::{self,Kind};

pub const SNAPSHOT_EVENT: &str = "oasis://snapshot";
/// Today's numbers changed (a break ended, idle credit, training, check-in).
pub const TODAY_EVENT: &str = "oasis://today";

fn break_inputs(idle:u64, fullscreen:bool, mic:bool, over:bool, protect:bool) -> (u64,bool) {
    // Passive video playback and controller-only games have no mouse input.
    let screen_idle = if fullscreen || mic { 0 } else { idle };
    (screen_idle, (fullscreen && !over) || (mic && protect))
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut screen = ScreenCtl::default();
        let mut last = now_secs();
        warn_night_light(&app);
        loop {
            std::thread::sleep(StdDuration::from_secs(1));
            let now = now_secs();
            let gap = now.saturating_sub(last).min(60);
            last = now;
            tick_once(&app, gap);
            update_screen(&app, &mut screen);
        }
    });
}

fn tick_once(app: &AppHandle, gap: u64) {
    let st = app.state::<Arc<AppState>>();
    let settings = st.settings.lock().unwrap().clone();
    let fullscreen = st.probe.fullscreen();
    let mic = st.probe.microphone();
    let idle = st.probe.idle_secs();
    let (screen_idle, suppressed) = break_inputs(idle,fullscreen,mic,settings.over_fullscreen,settings.protect_calls);
    let gate = crate::wellness::tick(app, &st, gap, idle, suppressed);
    let events = if gate.working {
        st.engine.lock().unwrap().tick(now_secs(), screen_idle, suppressed)
    } else {
        st.engine.lock().unwrap().off_hours(now_secs())
    };
    apply_events(app, events);
    let snap = emit_snapshot(app);
    overlay::reconcile_now(app);

    let blink_on = settings.blink_reminders && !gate.quiet;
    let every = gate.blink_every as u64 * 60;
    let allowed = crate::blink::blink_allowed(blink_on, snap.phase, suppressed, idle, snap.secs_to_next);
    let due = {
        let mut t = crate::blink::TIMER.lock().unwrap();
        t.set_every(every);
        t.tick(gap, allowed)
    };
    if due {
        reminders::queue(app,Kind::Blink);
    }
    reminders::tick(app,&settings,&snap,gap,gate.quiet,!gate.working || suppressed);
}

fn update_screen(app: &AppHandle, ctl: &mut ScreenCtl) {
    let s = app.state::<Arc<AppState>>().settings.lock().unwrap().clone();
    ctl.update(s.screen_warmth, s.evening_hour, s.morning_hour, s.evening_kelvin, s.evening_brightness, now_secs());
}

/// Tell the user once (ever) if Windows Night Light is on alongside evening warmth.
fn warn_night_light(app: &AppHandle) {
    let st = app.state::<Arc<AppState>>();
    let (on, warned) = {
        let s = st.settings.lock().unwrap();
        (s.screen_warmth, s.night_light_warned)
    };
    if crate::settings::should_warn_night_light(on, crate::screen::night_light_on(), warned) {
        let s = {
            let mut s = st.settings.lock().unwrap();
            s.night_light_warned = true;
            s.clone()
        };
        if let Err(e) = crate::settings::save(&st.settings_path, &s) {
            eprintln!("settings: {e}");
        }
        reminders::queue(app,Kind::Night);
    }
}

pub fn apply_events(app: &AppHandle, events: Vec<EngineEvent>) {
    let st = app.state::<Arc<AppState>>();
    let now = now_secs() as i64;
    let hide = crate::blink::TIMER.lock().unwrap().observe(&events);
    if hide {
        reminders::break_started(app);
    }
    for e in events {
        match e {
            EngineEvent::BreakStarted { .. } => overlay::open_all(app),
            EngineEvent::BreakEnded { kind, outcome } => {
                overlay::close_all(app);
                record(&st, now, kind, outcome);
                let _ = app.emit(TODAY_EVENT, ());
            }
            EngineEvent::IdleBreak(kind) => {
                record(&st, now, kind, Outcome::Taken);
                let _ = app.emit(TODAY_EVENT, ());
            }
            EngineEvent::HeadsUp(_) => {
                reminders::queue(app,Kind::Heads);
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

/// Daily training reminder: from `hour` on, once a day, unless already trained.
pub fn reminder_due(now: DateTime<Local>, hour: u32, trained_today: bool, sent_today: bool) -> bool {
    use chrono::Timelike;
    now.hour() >= hour && !trained_today && !sent_today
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

    #[test]
    fn fullscreen_without_input_counts_and_call_protection_is_independent() {
        assert_eq!(break_inputs(600,true,false,true,true),(0,false));
        assert_eq!(break_inputs(600,true,false,false,true),(0,true));
        assert_eq!(break_inputs(600,true,true,true,true),(0,true));
        assert_eq!(break_inputs(600,true,true,true,false),(0,false));
        assert_eq!(break_inputs(600,false,false,true,true),(600,false));
    }

    #[test]
    fn daily_reminder_due_after_hour_once() {
        let at = |h| Local.with_ymd_and_hms(2026, 12, 19, h, 30, 0).unwrap();
        assert!(!reminder_due(at(16), 17, false, false));
        assert!(reminder_due(at(17), 17, false, false));
        assert!(!reminder_due(at(18), 17, true, false), "already trained");
        assert!(!reminder_due(at(18), 17, false, true), "already sent today");
    }
}
