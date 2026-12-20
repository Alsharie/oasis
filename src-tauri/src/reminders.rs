//! One non-activating notification window at a time. The runtime owns timing, including
//! snoozes, so reminders keep working with the main window hidden in the tray.
use crate::{
    commands,
    engine::{Phase, Snapshot},
    settings::Settings,
    state::{now_secs, AppState},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Heads,
    Focus,
    Recovery,
    Night,
    Water,
    Training,
    Checkin,
    Blink,
    Posture,
    Move,
    Breathe,
}
use Kind::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Style {
    pub seconds: u64,
    pub corner: String,
    pub sound: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            seconds: 12,
            corner: "bottom-right".into(),
            sound: false,
        }
    }
}
impl Style {
    fn sanitize(&mut self) {
        self.seconds = self.seconds.clamp(5, 60);
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub styles: BTreeMap<Kind, Style>,
    pub posture: bool,
    pub posture_min: u64,
    pub movement: bool,
    pub movement_min: u64,
    pub breathing: bool,
    pub breathing_min: u64,
    pub checkin: bool,
    pub checkin_hour: u32,
    pub focus: bool,
    pub lead: u32,
    pub quiet: bool,
    pub quiet_start: u32,
    pub quiet_end: u32,
    pub spacing: u64,
    pub snooze: u64,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            styles: BTreeMap::new(),
            posture: false,
            posture_min: 30,
            movement: false,
            movement_min: 60,
            breathing: false,
            breathing_min: 45,
            checkin: false,
            checkin_hour: 16,
            focus: true,
            lead: 30,
            quiet: false,
            quiet_start: 22,
            quiet_end: 8,
            spacing: 60,
            snooze: 5,
        }
    }
}
impl Preferences {
    pub fn sanitize(&mut self) {
        for style in self.styles.values_mut() {
            style.sanitize();
        }
        for interval in [
            &mut self.posture_min,
            &mut self.movement_min,
            &mut self.breathing_min,
        ] {
            *interval = (*interval).clamp(5, 180);
        }
        self.checkin_hour = self.checkin_hour.min(23);
        self.quiet_start = self.quiet_start.min(23);
        self.quiet_end = self.quiet_end.min(23);
        self.lead = self.lead.clamp(10, 60);
        self.snooze = self.snooze.clamp(1, 30);
        self.spacing = self.spacing.clamp(15, 300);
    }
    pub fn muted(&self, hour: u32) -> bool {
        let (a, b) = (self.quiet_start, self.quiet_end);
        self.quiet
            && if a < b {
                hour >= a && hour < b
            } else {
                hour >= a || hour < b
            }
    }
}
impl Kind {
    fn enabled(self, s: &Settings) -> bool {
        match self {
            Blink => s.blink_reminders,
            Water => s.wellness.hydration,
            Training => s.training_reminder,
            Heads => s.heads_up,
            Posture => s.reminders.posture,
            Move => s.reminders.movement,
            Breathe => s.reminders.breathing,
            Checkin => s.reminders.checkin,
            Focus | Recovery => s.reminders.focus,
            Night => s.screen_warmth,
        }
    }
}

#[derive(Default)]
pub struct Queue {
    active: Option<Card>,
    pending: Vec<(Kind, u64)>,
    clocks: [u64; 3],
    next_slot: u64,
    daily: [Option<i64>; 2],
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    id: u64,
    kind: Kind,
    style: Style,
    preview: bool,
    expires: u64,
    glasses: u32,
    sessions: u32,
    recovery_left: u64,
    #[serde(skip)]
    ready: bool,
}
impl Card {
    fn label(&self) -> String {
        format!("reminder-{}", self.id)
    }
}
static ID: AtomicU64 = AtomicU64::new(1);
impl Queue {
    fn enqueue(&mut self, k: Kind, at: u64) {
        if !self.pending.iter().any(|(v, _)| *v == k)
            && !self
                .active
                .as_ref()
                .is_some_and(|a| a.kind == k && !a.preview)
        {
            self.pending.push((k, at));
        }
    }
    fn advance(&mut self, p: &Preferences, gap: u64, now: u64) {
        for (i, (kind, on, min)) in [
            (Posture, p.posture, p.posture_min),
            (Move, p.movement, p.movement_min),
            (Breathe, p.breathing, p.breathing_min),
        ]
        .into_iter()
        .enumerate()
        {
            self.clocks[i] = if on { self.clocks[i] + gap } else { 0 };
            if self.clocks[i] >= min * 60 {
                self.clocks[i] = 0;
                self.enqueue(kind, now);
            }
        }
    }
    fn pop(&mut self, now: u64, regular: bool) -> Option<Kind> {
        if self.active.is_some() {
            return None;
        }
        let index = self
            .pending
            .iter()
            .position(|(k, t)| *t <= now && *k == Heads)
            .or_else(|| {
                self.pending
                    .iter()
                    .position(|(k, t)| *t <= now && matches!(k, Focus | Recovery))
            })
            .or_else(|| {
                if regular && now >= self.next_slot {
                    self.pending.iter().position(|(_, t)| *t <= now)
                } else {
                    None
                }
            })?;
        Some(self.pending.remove(index).0)
    }
    fn begin(&mut self, kind: Kind, style: Style, preview: bool, now: u64) -> Card {
        let card = Card {
            id: ID.fetch_add(1, Ordering::Relaxed),
            kind,
            style,
            preview,
            expires: now + 15,
            ready: false,
            glasses: 0,
            sessions: 0,
            recovery_left: 0,
        };
        self.active = Some(card.clone());
        card
    }
}

fn destroy(app: &AppHandle, c: Card) {
    if let Some(w) = app.get_webview_window(&c.label()) {
        let _ = w.destroy();
    }
}
pub fn reset(app: &AppHandle) {
    let st = app.state::<Arc<AppState>>();
    let old = std::mem::take(&mut *st.reminders.lock().unwrap());
    if let Some(c) = old.active {
        destroy(app, c);
    }
}
pub fn queue(app: &AppHandle, kind: Kind) {
    app.state::<Arc<AppState>>()
        .reminders
        .lock()
        .unwrap()
        .enqueue(kind, now_secs());
}
pub fn cancel(app: &AppHandle, kind: Kind) {
    let st = app.state::<Arc<AppState>>();
    let old = {
        let mut q = st.reminders.lock().unwrap();
        q.pending.retain(|(k, _)| *k != kind);
        if q.active
            .as_ref()
            .is_some_and(|c| c.kind == kind && !c.preview)
        {
            q.active.take()
        } else {
            None
        }
    };
    if let Some(c) = old {
        destroy(app, c);
    }
}
pub fn break_started(app: &AppHandle) {
    let st = app.state::<Arc<AppState>>();
    let old = {
        let mut q = st.reminders.lock().unwrap();
        q.pending.retain(|(k, _)| !matches!(k, Heads | Blink));
        q.next_slot = now_secs() + 30;
        q.active.take()
    };
    if let Some(c) = old {
        destroy(app, c);
    }
}

pub fn tick(app: &AppHandle, s: &Settings, snap: &Snapshot, gap: u64, quiet: bool, blocked: bool) {
    use chrono::Timelike;
    let st = app.state::<Arc<AppState>>();
    let now = now_secs();
    let p = &s.reminders;
    let hour = chrono::Local::now().hour();
    let blocked = blocked || p.muted(hour) || snap.phase != Phase::Running;
    let (glasses, _, _) = st.wellness.lock().unwrap().reminder_info();
    let regular = !blocked && !quiet && snap.secs_to_next > 60;
    let mut q = st.reminders.lock().unwrap();
    if regular {
        if gap <= crate::engine::GAP_SECS {
            q.advance(p, gap, now);
        }
        let (from, to) = crate::history::local_day_bounds(now as i64);
        for (i, (kind, start)) in [
            (Training, s.training_reminder_hour),
            (Checkin, p.checkin_hour),
        ]
        .into_iter()
        .enumerate()
        {
            if kind.enabled(s)
                && crate::runtime::reminder_due(
                    chrono::Local::now(),
                    start,
                    false,
                    q.daily[i] == Some(from),
                )
            {
                let history = st.history.lock().unwrap();
                let done = if kind == Training {
                    history.training_count(from, to).map(|n| n > 0)
                } else {
                    history.checkin_on(from, to).map(|c| c.is_some())
                };
                if let Ok(done) = done {
                    if !done {
                        q.enqueue(kind, now);
                    }
                    q.daily[i] = Some(from);
                }
            }
        }
    }
    let valid = |k: Kind| {
        k.enabled(s)
            && match k {
                Water => glasses < s.wellness.goal,
                Heads => snap.secs_to_next <= p.lead as u64 && !blocked,
                Focus | Recovery => !blocked,
                _ => true,
            }
    };
    q.pending.retain(|(k, _)| valid(*k));
    if q.pending.iter().any(|(k, _)| *k == Heads) {
        q.pending.retain(|(k, _)| *k != Blink);
    }
    let hide = q.active.as_ref().is_some_and(|c| {
        now >= c.expires
            || (!c.preview
                && (blocked
                    || !valid(c.kind)
                    || (c.kind != Heads && q.pending.iter().any(|(k, _)| *k == Heads))
                    || (quiet && !matches!(c.kind, Heads | Focus | Recovery))))
    });
    let old = if hide { q.active.take() } else { None };
    let next = if !blocked {
        q.pop(now, regular).map(|k| {
            let style = p.styles.get(&k).cloned().unwrap_or_default();
            q.next_slot = now + style.seconds + p.spacing;
            q.begin(k, style, false, now)
        })
    } else {
        None
    };
    drop(q);
    if let Some(c) = old {
        destroy(app, c);
    }
    if let Some(c) = next {
        spawn(app, c);
    }
}

fn spawn(app: &AppHandle, c: Card) {
    let app = app.clone();
    std::thread::spawn(move || {
        let url = format!("blink?id={}", c.id);
        let result = WebviewWindowBuilder::new(&app, c.label(), WebviewUrl::App(url.into()))
            .title("Oasis reminder")
            .inner_size(378., 192.)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .focusable(false)
            .visible(false)
            .build();
        match result {
            Ok(w) => {
                let current = app
                    .state::<Arc<AppState>>()
                    .reminders
                    .lock()
                    .unwrap()
                    .active
                    .as_ref()
                    .is_some_and(|a| a.id == c.id);
                if !current {
                    let _ = w.destroy();
                }
            }
            Err(e) => eprintln!("Oasis reminder: {e}"),
        }
    });
}

#[tauri::command]
pub fn reminder_ready(app: AppHandle, window: WebviewWindow, id: u64) -> Result<Card, String> {
    let st = app.state::<Arc<AppState>>();
    let (glasses, sessions, recovery_left) = st.wellness.lock().unwrap().reminder_info();
    let card = {
        let mut q = st.reminders.lock().unwrap();
        let c = q
            .active
            .as_mut()
            .filter(|c| c.id == id && c.label() == window.label())
            .ok_or("Expired")?;
        c.expires = now_secs() + c.style.seconds;
        c.ready = true;
        c.glasses = glasses;
        c.sessions = sessions;
        c.recovery_left = recovery_left;
        c.clone()
    };
    if let Ok(Some(m)) = app.primary_monitor() {
        let a = m.work_area();
        let scale = m.scale_factor();
        let margin = (16. * scale) as i32;
        let size = window.outer_size().map_err(|e| e.to_string())?;
        let x = if card.style.corner.ends_with("left") {
            margin
        } else {
            a.size.width as i32 - size.width as i32 - margin
        };
        let y = if card.style.corner.starts_with("top") {
            margin
        } else {
            a.size.height as i32 - size.height as i32 - margin
        };
        window
            .set_position(PhysicalPosition::new(
                a.position.x + x.max(0),
                a.position.y + y.max(0),
            ))
            .map_err(|e| e.to_string())?;
    }
    window.show().map_err(|e| e.to_string())?;
    Ok(card)
}

#[tauri::command]
pub fn preview_reminder(app: AppHandle, kind: Kind, mut style: Style) -> Result<(), String> {
    style.sanitize();
    let st = app.state::<Arc<AppState>>();
    let (old, c) = {
        let mut q = st.reminders.lock().unwrap();
        if q.active.as_ref().is_some_and(|a| !a.preview) {
            return Err("Dismiss the current reminder first.".into());
        }
        let old = q.active.take();
        (old, q.begin(kind, style, true, now_secs()))
    };
    if let Some(c) = old {
        destroy(&app, c);
    }
    spawn(&app, c);
    Ok(())
}

pub fn open_page(app: &AppHandle, page: &str) {
    crate::show_main(app);
    let _ = app.emit_to("main", "oasis://navigate", page);
}

#[tauri::command]
pub fn answer_reminder(app: AppHandle, id: u64, action: String) -> Result<(), String> {
    let st = app.state::<Arc<AppState>>();
    let s = st.settings.lock().unwrap().clone();
    let card = {
        let mut q = st.reminders.lock().unwrap();
        if !q.active.as_ref().is_some_and(|a| a.id == id && a.ready) {
            return Err("Expired".into());
        }
        let c = q.active.take().unwrap();
        if !c.preview && action == "snooze" && c.kind != Heads {
            q.enqueue(c.kind, now_secs() + s.reminders.snooze * 60);
        }
        c
    };
    let result = if card.preview {
        Ok(())
    } else {
        match (card.kind, action.as_str()) {
            (Water, "primary") => crate::wellness::log_water(app.clone(), 1).map(|_| ()),
            (Training, "primary") => {
                commands::start_training(app.clone());
                Ok(())
            }
            (Checkin, "primary") => {
                open_page(&app, "health");
                Ok(())
            }
            (Night, "primary") => {
                open_page(&app, "screen");
                Ok(())
            }
            (Focus | Recovery, "primary") => {
                open_page(&app, "focus");
                Ok(())
            }
            (Heads, "primary") => commands::act(&app, |e, t| {
                let snap = e.snapshot(t);
                if snap.phase != Phase::Running || snap.secs_to_next > s.reminders.lead as u64 {
                    return Err(crate::engine::EngineError::NotBreaking);
                }
                e.start_manual(snap.next_kind, t)
            }),
            (Heads, "snooze") => commands::act(&app, |e, _| e.delay_upcoming()),
            _ => Ok(()),
        }
    };
    if result.is_err() {
        open_page(
            &app,
            if card.kind == Water {
                "focus"
            } else {
                "overview"
            },
        );
    }
    destroy(&app, card);
    result
}

#[cfg(test)]
#[path = "reminder_tests.rs"]
mod tests;
