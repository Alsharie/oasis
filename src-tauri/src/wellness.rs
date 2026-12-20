//! Local work schedule, opt-in reminders, activity counters and focus timer.
use crate::engine::{EngineConfig, GAP_SECS, IDLE_SHORT_SECS, Phase};
use crate::history::{DaySummary, local_day_bounds};
use crate::state::{AppState, now_secs};
use chrono::{Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub work_hours: bool,
    pub work_days: u8,
    pub start_hour: u32,
    pub end_hour: u32,
    pub adaptive: bool,
    pub hydration: bool,
    pub goal: u32,
    pub water_every: u32,
    pub focus_minutes: u32,
    pub rest_minutes: u32,
    pub scene: String,
    pub ambient: String,
    pub tone: String,
    pub theme: String,
    pub compact: bool,
    pub intensity: u32,
    pub tracking: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            work_hours: false,
            work_days: 31,
            start_hour: 9,
            end_hour: 17,
            adaptive: false,
            hydration: false,
            goal: 8,
            water_every: 60,
            focus_minutes: 25,
            rest_minutes: 5,
            scene: "lake".into(),
            ambient: "off".into(),
            tone: "bell".into(),
            theme: "mint".into(),
            compact: false,
            intensity: 2,
            tracking: true,
        }
    }
}

impl Preferences {
    pub fn sanitize(&mut self) {
        self.start_hour = self.start_hour.min(23);
        self.end_hour = self.end_hour.min(23);
        self.work_days &= 127;
        if self.work_days == 0 {
            self.work_days = 127;
        }
        self.goal = self.goal.clamp(1, 20);
        self.water_every = self.water_every.clamp(15, 180);
        self.focus_minutes = self.focus_minutes.clamp(1, 120);
        self.rest_minutes = self.rest_minutes.clamp(1, 30);
        self.intensity = self.intensity.clamp(1, 3);
    }

    fn working(&self, weekday: u32, hour: u32) -> bool {
        if !self.work_hours {
            return true;
        }
        let (a, b) = (self.start_hour, self.end_hour);
        let selected = |day| self.work_days & (1u8 << day) != 0;
        if a == b {
            return selected(weekday);
        }
        if a < b {
            return selected(weekday) && hour >= a && hour < b;
        }
        (hour >= a && selected(weekday)) || (hour < b && selected((weekday + 6) % 7))
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    focus_left: u64,
    focus_total: u64,
    recovery: bool,
    paused: bool,
    waiting: bool,
    outside: bool,
    meeting: bool,
    adapted: bool,
    dry: bool,
    glasses: u32,
    sessions: u32,
}

#[derive(Default)]
pub struct Tracker {
    state: Status,
    day: Option<i64>,
    comfort: (bool, bool),
    reload: bool,
    pending_seconds: u64,
    pending_sessions: u32,
    water_clock: u64,
    rest_length: u64,
}

impl Tracker {
    pub fn outside(&self) -> bool {
        self.state.outside
    }

    pub fn flush(&mut self, history: &crate::history::History) -> anyhow::Result<()> {
        if let Some(day) = self.day {
            if self.pending_seconds > 0 || self.pending_sessions > 0 {
                history.add_activity(day, self.pending_seconds, 0, self.pending_sessions)?;
                self.pending_seconds = 0;
                self.pending_sessions = 0;
            }
        }
        Ok(())
    }

    pub fn refresh(&mut self) {
        self.reload = true;
    }

    fn load(&mut self, app: &AppState, now: i64) -> anyhow::Result<()> {
        let (day, end) = local_day_bounds(now);
        if self.day == Some(day) && !self.reload {
            return Ok(());
        }
        let h = app.history.lock().unwrap();
        if self.day != Some(day) {
            self.flush(&h)?;
            self.water_clock = 0;
        }
        let (_, water, focus) = h.activity(day)?;
        self.state.glasses = water;
        self.state.sessions = focus + self.pending_sessions;
        self.comfort = comfort(h.checkin_on(day, end)?);
        self.day = Some(day);
        self.reload = false;
        Ok(())
    }

    fn action(&mut self, action: &str, p: &Preferences) -> Result<(), String> {
        let s = &mut self.state;
        match action {
            "start" if s.focus_left == 0 => {
                self.rest_length = p.rest_minutes as u64 * 60;
                s.focus_total = p.focus_minutes as u64 * 60;
                s.focus_left = s.focus_total;
            }
            "pause" if s.focus_left > 0 => s.paused = true,
            "resume" if s.focus_left > 0 => s.paused = false,
            "stop" => {
                s.focus_left = 0;
                s.focus_total = 0;
                s.paused = false;
                s.recovery = false;
                s.waiting = false;
            }
            _ => return Err("The timer has changed. Try again.".into()),
        }
        Ok(())
    }

    fn advance(&mut self, gap: u64, away: bool, interrupted: bool) -> Option<&'static str> {
        let s = &mut self.state;
        s.waiting = s.focus_left > 0 && !s.paused && (interrupted || (away && !s.recovery));
        if s.focus_left == 0 || s.paused || s.waiting || gap > GAP_SECS {
            return None;
        }
        s.focus_left = s.focus_left.saturating_sub(gap);
        if s.focus_left > 0 {
            return None;
        }
        if s.recovery {
            s.recovery = false;
            s.focus_total = 0;
            Some("Rest complete. Start another focus session when ready.")
        } else {
            s.sessions += 1;
            s.recovery = true;
            s.focus_left = self.rest_length;
            s.focus_total = self.rest_length;
            Some("Focus session complete. Time to rest.")
        }
    }
}

fn comfort(entry: Option<(u8, Vec<String>)>) -> (bool, bool) {
    match entry {
        Some((score, symptoms)) if !crate::checkin::has_red_flag(&symptoms) => (
            score <= 2 || symptoms.iter().any(|s| s == "tired"),
            symptoms.iter().any(|s| s == "dry"),
        ),
        _ => (false, false),
    }
}

pub struct Gate {
    pub working: bool,
    pub quiet: bool,
    pub blink_every: u32,
}

pub fn tick(app: &AppHandle, st: &AppState, gap: u64, idle: u64, suppressed: bool) -> Gate {
    let now = Local::now();
    let settings = st.settings.lock().unwrap().clone();
    let p = &settings.wellness;
    let working = p.working(now.weekday().num_days_from_monday(), now.hour());
    let mut tracker = st.wellness.lock().unwrap();
    let loaded = tracker.load(st, now.timestamp()).is_ok();
    let meeting = suppressed && settings.respect_fullscreen;
    tracker.state.outside = !working;
    tracker.state.meeting = meeting;
    tracker.state.adapted =
        loaded && p.adaptive && tracker.comfort.0 && settings.short_interval_min > 5;
    tracker.state.dry = loaded
        && p.adaptive
        && tracker.comfort.1
        && settings.blink_reminders
        && settings.blink_every_min > 5;
    let mut cfg = EngineConfig::from(&settings);
    if tracker.state.adapted {
        cfg.short_interval = cfg.short_interval.saturating_sub(300).max(300);
        cfg.postpone_secs = cfg.postpone_secs.min(cfg.short_interval);
    }
    let blink_every = if tracker.state.dry {
        settings.blink_every_min.saturating_sub(5).max(5)
    } else {
        settings.blink_every_min
    };
    let phase = {
        let mut engine = st.engine.lock().unwrap();
        engine.set_config(cfg);
        engine.snapshot(now_secs()).phase
    };
    let away = idle >= IDLE_SHORT_SECS;
    let active = !away && phase != Phase::Breaking && gap <= GAP_SECS;
    let focus_notice = tracker.advance(gap, away, meeting || phase == Phase::Breaking);
    let completed = focus_notice.is_some() && tracker.state.recovery;
    if loaded && p.tracking && active {
        tracker.pending_seconds += gap;
    }
    if completed {
        tracker.pending_sessions += 1;
    }
    if tracker.pending_seconds >= 30 || tracker.pending_sessions > 0 {
        if let Err(e) = tracker.flush(&st.history.lock().unwrap()) {
            eprintln!("activity: {e}");
        }
    }
    let quiet =
        !working || meeting || phase != Phase::Running || away || tracker.state.focus_left > 0;
    let mut notice = focus_notice;
    if !p.hydration || tracker.state.glasses >= p.goal {
        tracker.water_clock = 0;
    } else if loaded && !quiet && active && notice.is_none() {
        tracker.water_clock += gap;
        if tracker.water_clock >= p.water_every as u64 * 60 {
            tracker.water_clock = 0;
            notice = Some("Water break? Log a glass in Blinkwell.");
        }
    }
    let status = tracker.state.clone();
    drop(tracker);
    let _ = app.emit_to("main", "blinkwell://wellness", status);
    if completed {
        let _ = app.emit(crate::runtime::TODAY_EVENT, ());
    }
    if let Some(body) = notice {
        let _ = app
            .notification()
            .builder()
            .title("Blinkwell")
            .body(body)
            .show();
    }
    Gate {
        working,
        quiet,
        blink_every,
    }
}

#[tauri::command]
pub fn focus_action(app: AppHandle, action: String) -> Result<Status, String> {
    let st = app.state::<Arc<AppState>>();
    let settings = st.settings.lock().unwrap().clone();
    let mut tracker = st.wellness.lock().unwrap();
    tracker.action(&action, &settings.wellness)?;
    Ok(tracker.state.clone())
}

#[tauri::command]
pub fn log_water(app: AppHandle, delta: i32) -> Result<Status, String> {
    if !matches!(delta, 1 | -1) {
        return Err("Log one glass at a time.".into());
    }
    let st = app.state::<Arc<AppState>>();
    let mut tracker = st.wellness.lock().unwrap();
    tracker
        .load(&st, now_secs() as i64)
        .map_err(|e| e.to_string())?;
    let day = tracker.day.unwrap();
    st.history
        .lock()
        .unwrap()
        .add_activity(day, 0, delta, 0)
        .map_err(|e| e.to_string())?;
    tracker.state.glasses = tracker.state.glasses.saturating_add_signed(delta);
    tracker.water_clock = 0;
    let status = tracker.state.clone();
    drop(tracker);
    let _ = app.emit(crate::runtime::TODAY_EVENT, ());
    Ok(status)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    day: i64,
    summary: DaySummary,
    active: u64,
    glasses: u32,
    sessions: u32,
    training: u32,
}

#[tauri::command]
pub fn week_report(app: AppHandle) -> Result<Vec<Day>, String> {
    let st = app.state::<Arc<AppState>>();
    let tracker = st.wellness.lock().unwrap();
    let history = st.history.lock().unwrap();
    let mut days = Vec::new();
    let (mut day, mut end) = local_day_bounds(now_secs() as i64);
    for _ in 0..7 {
        let (mut active, glasses, mut sessions) =
            history.activity(day).map_err(|e| e.to_string())?;
        if tracker.day == Some(day) {
            active += tracker.pending_seconds;
            sessions += tracker.pending_sessions;
        }
        days.push(Day {
            day,
            active,
            glasses,
            sessions,
            summary: history.summary(day, end).map_err(|e| e.to_string())?,
            training: history
                .training_count(day, end)
                .map_err(|e| e.to_string())?,
        });
        (day, end) = local_day_bounds(day - 1);
    }
    days.reverse();
    Ok(days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overnight_schedule_uses_start_day() {
        let p = Preferences {
            work_hours: true,
            work_days: 1,
            start_hour: 22,
            end_hour: 6,
            ..Default::default()
        };
        assert!(p.working(0, 22) && p.working(1, 5));
        assert!(!p.working(1, 6) && !p.working(0, 5));
    }

    #[test]
    fn interrupted_focus_only_counts_completed_rounds() {
        let mut t = Tracker::default();
        let p = Preferences {
            focus_minutes: 1,
            rest_minutes: 1,
            ..Default::default()
        };
        t.action("start", &p).unwrap();
        t.advance(1, true, false);
        t.advance(1, false, true);
        t.action("pause", &p).unwrap();
        t.advance(3, false, false);
        assert_eq!(t.state.focus_left, 60);
        t.action("resume", &p).unwrap();
        for _ in 0..60 {
            t.advance(1, false, false);
        }
        assert_eq!(t.state.sessions, 1);
        assert!(t.state.recovery);
        for _ in 0..60 {
            t.advance(1, true, false);
        }
        assert_eq!(t.state.focus_left, 0);
        assert_eq!(t.state.sessions, 1);
    }

    #[test]
    fn warning_sign_prevents_adaptation() {
        assert_eq!(comfort(Some((2, vec!["dry".into()]))), (true, true));
        assert_eq!(comfort(Some((2, vec!["eye-pain".into()]))), (false, false));
    }

    #[test]
    fn flush_saves_partial_intervals_once() {
        let h = crate::history::History::open_in_memory().unwrap();
        let mut t = Tracker {
            day: Some(42),
            pending_seconds: 19,
            pending_sessions: 1,
            ..Default::default()
        };
        t.flush(&h).unwrap();
        t.flush(&h).unwrap();
        assert_eq!(h.activity(42).unwrap(), (19, 0, 1));
    }

    #[test]
    fn daily_activity_export_and_reset() {
        let h = crate::history::History::open_in_memory().unwrap();
        h.add_activity(123, 40, 1, 1).unwrap();
        h.add_activity(123, 20, -1, 0).unwrap();
        h.add_activity(123, 0, -1, 0).unwrap();
        assert_eq!(h.activity(123).unwrap(), (60, 0, 1));
        assert!(h.csv().unwrap().contains("active_seconds,60"));
        h.clear_all().unwrap();
        assert_eq!(h.activity(123).unwrap(), (0, 0, 0));
    }
}
