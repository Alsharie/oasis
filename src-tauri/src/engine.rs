//! The break engine: every scheduling decision, with the clock passed in.
//! No OS calls, so every rule is unit-tested. Times are unix seconds.

use crate::settings::Settings;
use serde::Serialize;

/// Idle (no keyboard/mouse) this long counts as a short break.
pub const IDLE_SHORT_SECS: u64 = 120;
/// A tick gap longer than this means the PC slept or the loop stalled.
pub const GAP_SECS: u64 = 5;
/// A short break is replaced by the long one if the long is due within this window.
pub const LONG_MERGE_SECS: u64 = 300;
/// A break held for a call/full screen starts anyway after this long, so a stuck
/// "microphone in use" reading can never turn breaks off for good.
pub const MAX_HOLD_SECS: u64 = 90 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BreakKind {
    Short,
    Long,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Taken,
    Postponed,
    Skipped,
    EmergencyExit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineConfig {
    pub short_interval: u64,
    pub short_duration: u64,
    pub long_interval: u64,
    pub long_duration: u64,
    pub postpone_limit: u8,
    pub postpone_secs: u64,
    pub idle_counts_as_break: bool,
    pub respect_suppression: bool,
    pub heads_up_secs: u64,
}

impl From<&Settings> for EngineConfig {
    fn from(s: &Settings) -> Self {
        EngineConfig {
            short_interval: s.short_interval_min as u64 * 60,
            short_duration: s.short_duration_sec as u64,
            long_interval: s.long_interval_min as u64 * 60,
            long_duration: s.long_duration_min as u64 * 60,
            postpone_limit: s.postpone_limit,
            postpone_secs: s.postpone_minutes as u64 * 60,
            idle_counts_as_break: s.pause_when_away,
            respect_suppression: s.respect_fullscreen,
            heads_up_secs: if s.heads_up { 30 } else { 0 },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EngineEvent {
    HeadsUp(BreakKind),
    BreakStarted { kind: BreakKind, ends_at: u64 },
    BreakEnded { kind: BreakKind, outcome: Outcome },
    IdleBreak(BreakKind),
}

#[derive(Debug, PartialEq)]
pub enum EngineError {
    NotBreaking,
    DodgeLimitReached,
    Breaking,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Running,
    Paused,
    Held,
    Breaking,
}

/// What the UI needs to draw the current state.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub phase: Phase,
    pub next_kind: BreakKind,
    pub secs_to_next: u64,
    pub next_interval: u64,
    pub break_kind: Option<BreakKind>,
    pub break_secs_left: Option<u64>,
    pub break_total: Option<u64>,
    pub can_dodge: bool,
    pub postpone_minutes: u64,
    pub paused_until: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
struct ActiveBreak {
    kind: BreakKind,
    started_at: u64,
    ends_at: u64,
}

pub struct Engine {
    cfg: EngineConfig,
    last_tick: u64,
    short_active: u64,
    long_active: u64,
    breaking: Option<ActiveBreak>,
    idle_credited: Option<BreakKind>,
    heads_up_sent: bool,
    dodges: u8,
    held: bool,
    held_since: Option<u64>,
    paused_until: Option<u64>,
}

impl Engine {
    pub fn new(cfg: EngineConfig, now: u64) -> Engine {
        Engine {
            cfg,
            last_tick: now,
            short_active: 0,
            long_active: 0,
            breaking: None,
            idle_credited: None,
            heads_up_sent: false,
            dodges: 0,
            held: false,
            held_since: None,
            paused_until: None,
        }
    }

    pub fn set_config(&mut self, cfg: EngineConfig) {
        self.cfg = cfg;
    }

    /// Outside work hours, freeze automatic breaks but finish manual breaks and expire pauses.
    pub fn off_hours(&mut self, now: u64) -> Vec<EngineEvent> {
        if self.breaking.is_some() {
            return self.tick(now, 0, false);
        }
        self.last_tick = now;
        self.held = false;
        self.held_since = None;
        if self.paused_until.is_some_and(|end| end <= now) {
            self.paused_until = None;
        }
        Vec::new()
    }

    pub fn tick(&mut self, now: u64, idle_secs: u64, suppressed: bool) -> Vec<EngineEvent> {
        let gap = now.saturating_sub(self.last_tick);
        self.last_tick = now;
        let mut ev = Vec::new();

        if let Some(until) = self.paused_until {
            if now < until {
                return ev;
            }
            self.paused_until = None;
        }

        if let Some(b) = self.breaking {
            if now >= b.ends_at {
                self.finish(b.kind, Outcome::Taken, &mut ev);
            }
            return ev;
        }

        // While a full-screen app or call is on, no input doesn't mean rest:
        // the eyes are on the screen. Sleep/lock gaps still count.
        let hold = self.cfg.respect_suppression && suppressed;
        let input_idle = if hold { 0 } else { idle_secs };
        let eff = if gap > GAP_SECS {
            input_idle.max(gap)
        } else if self.cfg.idle_counts_as_break {
            input_idle
        } else {
            0
        };

        if eff < IDLE_SHORT_SECS {
            self.idle_credited = None;
            self.short_active += gap;
            self.long_active += gap;
        } else {
            self.credit_idle(eff, &mut ev);
            return ev;
        }

        let (kind, secs) = self.next();
        if !hold && !self.heads_up_sent && self.cfg.heads_up_secs > 0 && secs > 0 && secs <= self.cfg.heads_up_secs {
            self.heads_up_sent = true;
            ev.push(EngineEvent::HeadsUp(kind));
        }
        if let Some(kind) = self.due_kind() {
            let since = *self.held_since.get_or_insert(now);
            if hold && now.saturating_sub(since) < MAX_HOLD_SECS {
                self.held = true;
            } else {
                self.start(kind, now, &mut ev);
            }
        }
        ev
    }

    /// Credit an idle stretch as a break, once per stretch (short may upgrade to long).
    fn credit_idle(&mut self, eff: u64, ev: &mut Vec<EngineEvent>) {
        if eff >= self.cfg.long_duration && self.idle_credited != Some(BreakKind::Long) {
            self.short_active = 0;
            self.long_active = 0;
            self.idle_credited = Some(BreakKind::Long);
            ev.push(EngineEvent::IdleBreak(BreakKind::Long));
        } else if self.idle_credited.is_none() {
            self.short_active = 0;
            self.idle_credited = Some(BreakKind::Short);
            ev.push(EngineEvent::IdleBreak(BreakKind::Short));
        } else {
            return;
        }
        self.dodges = 0;
        self.heads_up_sent = false;
        self.held = false;
        self.held_since = None;
    }

    fn short_left(&self) -> u64 {
        self.cfg.short_interval.saturating_sub(self.short_active)
    }

    fn long_left(&self) -> u64 {
        self.cfg.long_interval.saturating_sub(self.long_active)
    }

    /// Which break comes next and in how many active seconds.
    fn next(&self) -> (BreakKind, u64) {
        let (s, l) = (self.short_left(), self.long_left());
        let kind = if l <= s + LONG_MERGE_SECS { BreakKind::Long } else { BreakKind::Short };
        (kind, s.min(l))
    }

    fn due_kind(&self) -> Option<BreakKind> {
        let (kind, secs) = self.next();
        (secs == 0).then_some(kind)
    }

    fn start(&mut self, kind: BreakKind, now: u64, ev: &mut Vec<EngineEvent>) {
        let ends_at = now + self.duration(kind);
        self.held = false;
        self.held_since = None;
        self.breaking = Some(ActiveBreak { kind, started_at: now, ends_at });
        ev.push(EngineEvent::BreakStarted { kind, ends_at });
    }

    fn duration(&self, kind: BreakKind) -> u64 {
        match kind {
            BreakKind::Short => self.cfg.short_duration,
            BreakKind::Long => self.cfg.long_duration,
        }
    }

    fn reset_for(&mut self, kind: BreakKind) {
        self.short_active = 0;
        if kind == BreakKind::Long {
            self.long_active = 0;
        }
    }

    fn finish(&mut self, kind: BreakKind, outcome: Outcome, ev: &mut Vec<EngineEvent>) {
        self.breaking = None;
        self.heads_up_sent = false;
        match outcome {
            Outcome::Taken => {
                self.reset_for(kind);
                self.dodges = 0;
            }
            Outcome::Postponed => {
                // Come back after `postpone_secs` more active time, as the same kind.
                self.short_active = self.cfg.short_interval.saturating_sub(self.cfg.postpone_secs);
                if kind == BreakKind::Long {
                    self.long_active = self.cfg.long_interval.saturating_sub(self.cfg.postpone_secs);
                }
                self.dodges = self.dodges.saturating_add(1);
            }
            Outcome::Skipped | Outcome::EmergencyExit => {
                self.reset_for(kind);
                self.dodges = self.dodges.saturating_add(1);
            }
        }
        ev.push(EngineEvent::BreakEnded { kind, outcome });
    }

    fn can_dodge(&self) -> bool {
        self.dodges < self.cfg.postpone_limit
    }

    fn end_current(&mut self, outcome: Outcome, check_limit: bool) -> Result<Vec<EngineEvent>, EngineError> {
        let b = self.breaking.ok_or(EngineError::NotBreaking)?;
        if check_limit && !self.can_dodge() {
            return Err(EngineError::DodgeLimitReached);
        }
        let mut ev = Vec::new();
        self.finish(b.kind, outcome, &mut ev);
        Ok(ev)
    }

    pub fn postpone(&mut self, _now: u64) -> Result<Vec<EngineEvent>, EngineError> {
        self.end_current(Outcome::Postponed, true)
    }

    pub fn skip(&mut self, _now: u64) -> Result<Vec<EngineEvent>, EngineError> {
        self.end_current(Outcome::Skipped, true)
    }

    /// Always allowed while a break shows (the user must never be trapped); still counts as a dodge.
    pub fn emergency_exit(&mut self, _now: u64) -> Result<Vec<EngineEvent>, EngineError> {
        self.end_current(Outcome::EmergencyExit, false)
    }

    pub fn take_break_now(&mut self, now: u64) -> Result<Vec<EngineEvent>, EngineError> {
        self.start_manual(BreakKind::Short, now)
    }

    pub fn start_manual(&mut self, kind: BreakKind, now: u64) -> Result<Vec<EngineEvent>, EngineError> {
        if self.breaking.is_some() {
            return Err(EngineError::Breaking);
        }
        self.paused_until = None;
        let mut ev = Vec::new();
        self.start(kind, now, &mut ev);
        Ok(ev)
    }

    pub fn pause_until(&mut self, until: u64) -> Result<(), EngineError> {
        if self.breaking.is_some() {
            return Err(EngineError::Breaking);
        }
        self.paused_until = Some(until);
        self.held = false;
        self.held_since = None;
        Ok(())
    }

    pub fn resume(&mut self) {
        self.paused_until = None;
    }

    pub fn snapshot(&self, now: u64) -> Snapshot {
        let (next_kind, secs_to_next) = self.next();
        let phase = if self.breaking.is_some() {
            Phase::Breaking
        } else if self.paused_until.is_some() {
            Phase::Paused
        } else if self.held {
            Phase::Held
        } else {
            Phase::Running
        };
        Snapshot {
            phase,
            next_kind,
            secs_to_next,
            next_interval: match next_kind {
                BreakKind::Short => self.cfg.short_interval,
                BreakKind::Long => self.cfg.long_interval,
            },
            break_kind: self.breaking.map(|b| b.kind),
            break_secs_left: self.breaking.map(|b| b.ends_at.saturating_sub(now)),
            break_total: self.breaking.map(|b| b.ends_at - b.started_at),
            can_dodge: self.can_dodge(),
            postpone_minutes: self.cfg.postpone_secs / 60,
            paused_until: self.paused_until,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn cfg() -> EngineConfig {
        EngineConfig::from(&Settings::default())
    }

    /// Tick once per second for `secs` seconds with a constant idle reading.
    fn run(e: &mut Engine, t: &mut u64, secs: u64, idle: u64) -> Vec<EngineEvent> {
        let mut v = Vec::new();
        for _ in 0..secs {
            *t += 1;
            v.extend(e.tick(*t, idle, false));
        }
        v
    }

    /// Tick once per second while the user is away (idle grows 1, 2, 3, ...).
    fn run_idle(e: &mut Engine, t: &mut u64, secs: u64) -> Vec<EngineEvent> {
        let mut v = Vec::new();
        for i in 1..=secs {
            *t += 1;
            v.extend(e.tick(*t, i, false));
        }
        v
    }

    fn started(v: &[EngineEvent]) -> Vec<BreakKind> {
        v.iter()
            .filter_map(|e| match e {
                EngineEvent::BreakStarted { kind, .. } => Some(*kind),
                _ => None,
            })
            .collect()
    }

    fn heads_ups(v: &[EngineEvent]) -> usize {
        v.iter().filter(|e| matches!(e, EngineEvent::HeadsUp(_))).count()
    }

    #[test]
    fn short_break_starts_after_20_active_minutes() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        assert!(started(&run(&mut e, &mut t, 1199, 0)).is_empty());
        let v = run(&mut e, &mut t, 1, 0);
        assert!(v.contains(&EngineEvent::BreakStarted { kind: BreakKind::Short, ends_at: t + 20 }));
    }

    #[test]
    fn heads_up_once_30s_before() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        assert_eq!(heads_ups(&run(&mut e, &mut t, 1169, 0)), 0);
        assert_eq!(run(&mut e, &mut t, 1, 0), vec![EngineEvent::HeadsUp(BreakKind::Short)]);
        assert_eq!(heads_ups(&run(&mut e, &mut t, 29, 0)), 0);
    }

    #[test]
    fn short_break_completes_after_20s() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1200, 0);
        let v = run(&mut e, &mut t, 20, 0);
        assert!(v.contains(&EngineEvent::BreakEnded { kind: BreakKind::Short, outcome: Outcome::Taken }));
        assert!(started(&run(&mut e, &mut t, 1199, 0)).is_empty());
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn third_break_is_long() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        let v = run(&mut e, &mut t, 4000, 0);
        assert_eq!(started(&v)[..3], [BreakKind::Short, BreakKind::Short, BreakKind::Long]);
    }

    #[test]
    fn long_replaces_short_when_within_5_min() {
        let c = EngineConfig { long_interval: 1200 + 240, ..cfg() };
        let (mut e, mut t) = (Engine::new(c, 0), 0);
        assert_eq!(started(&run(&mut e, &mut t, 1200, 0)), vec![BreakKind::Long]);
    }

    #[test]
    fn idle_under_2_min_keeps_counting() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1000, 0);
        let away = run_idle(&mut e, &mut t, 90);
        assert!(!away.iter().any(|x| matches!(x, EngineEvent::IdleBreak(_))));
        assert!(started(&run(&mut e, &mut t, 109, 0)).is_empty());
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn idle_2_min_counts_as_short_break() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 600, 0);
        let v = run_idle(&mut e, &mut t, 120);
        assert_eq!(v, vec![EngineEvent::IdleBreak(BreakKind::Short)]);
        assert_eq!(e.long_active, 719, "long timer keeps its progress");
        assert!(started(&run(&mut e, &mut t, 1199, 0)).is_empty());
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn idle_5_min_counts_as_long_break() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        let v = run_idle(&mut e, &mut t, 300);
        assert_eq!(v, vec![EngineEvent::IdleBreak(BreakKind::Short), EngineEvent::IdleBreak(BreakKind::Long)]);
        assert_eq!((e.short_active, e.long_active), (0, 0));
    }

    #[test]
    fn idle_ignored_when_pause_when_away_off() {
        let c = EngineConfig { idle_counts_as_break: false, ..cfg() };
        let (mut e, mut t) = (Engine::new(c, 0), 0);
        run(&mut e, &mut t, 1080, 0);
        let v = run_idle(&mut e, &mut t, 120);
        assert!(!v.iter().any(|x| matches!(x, EngineEvent::IdleBreak(_))));
        assert_eq!(started(&v), vec![BreakKind::Short]);
        assert!(matches!(v.last(), Some(EngineEvent::BreakStarted { .. })));
    }

    #[test]
    fn sleep_gap_counts_as_long_break() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1000, 0);
        assert_eq!(e.tick(t + 3600, 0, false), vec![EngineEvent::IdleBreak(BreakKind::Long)]);
    }

    fn run_s(e: &mut Engine, t: &mut u64, secs: u64, suppressed: bool) -> Vec<EngineEvent> {
        let mut v = Vec::new();
        for _ in 0..secs {
            *t += 1;
            v.extend(e.tick(*t, 0, suppressed));
        }
        v
    }

    /// Run until the first short break is showing and dodge it twice (limit 2 reached, third showing).
    fn reach_dodge_limit(e: &mut Engine, t: &mut u64) {
        run(e, t, 1200, 0);
        e.postpone(*t).unwrap();
        run(e, t, 300, 0);
        e.postpone(*t).unwrap();
        assert_eq!(started(&run(e, t, 300, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn postpone_brings_break_back_after_5_active_min() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1200, 0);
        assert_eq!(
            e.postpone(t),
            Ok(vec![EngineEvent::BreakEnded { kind: BreakKind::Short, outcome: Outcome::Postponed }])
        );
        assert!(started(&run(&mut e, &mut t, 299, 0)).is_empty());
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn postponed_long_break_returns_as_long_after_5_min() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        let v = run(&mut e, &mut t, 3640, 0);
        assert_eq!(started(&v).last(), Some(&BreakKind::Long));
        e.postpone(t).unwrap();
        assert!(started(&run(&mut e, &mut t, 299, 0)).is_empty());
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Long]);
    }

    #[test]
    fn dodge_limit_hides_postpone_and_skip() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        reach_dodge_limit(&mut e, &mut t);
        assert!(!e.snapshot(t).can_dodge);
        assert_eq!(e.postpone(t), Err(EngineError::DodgeLimitReached));
        assert_eq!(e.skip(t), Err(EngineError::DodgeLimitReached));
    }

    #[test]
    fn skip_counts_as_dodge() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1200, 0);
        assert_eq!(e.skip(t), Ok(vec![EngineEvent::BreakEnded { kind: BreakKind::Short, outcome: Outcome::Skipped }]));
        assert_eq!(started(&run(&mut e, &mut t, 1200, 0)), vec![BreakKind::Short]);
        assert!(e.postpone(t).is_ok());
        run(&mut e, &mut t, 300, 0);
        assert_eq!(e.postpone(t), Err(EngineError::DodgeLimitReached));
    }

    #[test]
    fn emergency_exit_always_allowed_and_counts() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        reach_dodge_limit(&mut e, &mut t);
        assert_eq!(
            e.emergency_exit(t),
            Ok(vec![EngineEvent::BreakEnded { kind: BreakKind::Short, outcome: Outcome::EmergencyExit }])
        );
        assert_eq!(started(&run(&mut e, &mut t, 1200, 0)), vec![BreakKind::Short]);
        assert!(!e.snapshot(t).can_dodge);
    }

    #[test]
    fn limit_zero_means_no_dodges() {
        let (mut e, mut t) = (Engine::new(EngineConfig { postpone_limit: 0, ..cfg() }, 0), 0);
        run(&mut e, &mut t, 1200, 0);
        assert!(!e.snapshot(t).can_dodge);
        assert_eq!(e.postpone(t), Err(EngineError::DodgeLimitReached));
    }

    #[test]
    fn full_break_resets_dodges() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        reach_dodge_limit(&mut e, &mut t);
        run(&mut e, &mut t, 20, 0);
        assert_eq!(started(&run(&mut e, &mut t, 1200, 0)), vec![BreakKind::Short]);
        assert!(e.snapshot(t).can_dodge);
    }

    #[test]
    fn dodge_without_break_errors() {
        let mut e = Engine::new(cfg(), 0);
        assert_eq!(e.postpone(0), Err(EngineError::NotBreaking));
        assert_eq!(e.emergency_exit(0), Err(EngineError::NotBreaking));
    }

    #[test]
    fn held_break_shows_once_after_suppression() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        assert!(started(&run_s(&mut e, &mut t, 1200, true)).is_empty());
        assert_eq!(e.snapshot(t).phase, Phase::Held);
        assert!(started(&run_s(&mut e, &mut t, 600, true)).is_empty());
        assert_eq!(started(&run_s(&mut e, &mut t, 1, false)), vec![BreakKind::Short]);
        assert!(started(&run_s(&mut e, &mut t, 10, false)).is_empty());
    }

    #[test]
    fn no_heads_up_while_suppressed() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        assert_eq!(heads_ups(&run_s(&mut e, &mut t, 1200, true)), 0);
    }

    #[test]
    fn suppression_ignored_when_setting_off() {
        let (mut e, mut t) = (Engine::new(EngineConfig { respect_suppression: false, ..cfg() }, 0), 0);
        assert_eq!(started(&run_s(&mut e, &mut t, 1200, true)), vec![BreakKind::Short]);
    }

    #[test]
    fn pause_stops_breaks_and_auto_resumes() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 600, 0);
        e.pause_until(t + 3600).unwrap();
        assert_eq!(e.snapshot(t).phase, Phase::Paused);
        assert_eq!(e.snapshot(t).paused_until, Some(t + 3600));
        assert!(run(&mut e, &mut t, 3599, 0).is_empty());
        assert_eq!(e.snapshot(t).secs_to_next, 600);
        run(&mut e, &mut t, 2, 0);
        assert_eq!(e.snapshot(t).phase, Phase::Running);
        assert!(started(&run(&mut e, &mut t, 597, 0)).is_empty());
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn resume_ends_pause_immediately() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        e.pause_until(t + 3600).unwrap();
        e.resume();
        assert_eq!(e.snapshot(t).phase, Phase::Running);
        assert_eq!(started(&run(&mut e, &mut t, 1200, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn pause_during_break_errors() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1200, 0);
        assert_eq!(e.pause_until(t + 100), Err(EngineError::Breaking));
    }

    #[test]
    fn outside_hours_freeze_automatic_time_but_finish_manual_breaks() {
        let mut e = Engine::new(cfg(), 0);
        assert!(e.off_hours(3600).is_empty());
        assert_eq!(e.snapshot(3600).secs_to_next, 1200);
        e.take_break_now(3600).unwrap();
        assert_eq!(e.off_hours(3620).len(), 1);
        assert_eq!(e.snapshot(3620).phase, Phase::Running);
        e.tick(3621, 0, false);
        assert_eq!(e.snapshot(3621).secs_to_next, 1199);
    }

    #[test]
    fn manual_long_break_uses_configured_duration_and_resets_both_clocks() {
        let (mut e, mut t) = (Engine::new(EngineConfig { long_duration: 90, ..cfg() }, 0), 0);
        run(&mut e, &mut t, 600, 0);
        e.start_manual(BreakKind::Long, t).unwrap();
        assert_eq!(e.snapshot(t).break_kind, Some(BreakKind::Long));
        assert_eq!(e.snapshot(t).break_secs_left, Some(90));
        assert_eq!(e.start_manual(BreakKind::Long, t), Err(EngineError::Breaking));
        run(&mut e, &mut t, 90, 0);
        assert_eq!(e.short_left(), cfg().short_interval);
        assert_eq!(e.long_left(), cfg().long_interval);
    }

    #[test]
    fn take_break_now_starts_short() {
        let mut e = Engine::new(cfg(), 0);
        assert_eq!(e.take_break_now(5), Ok(vec![EngineEvent::BreakStarted { kind: BreakKind::Short, ends_at: 25 }]));
        assert_eq!(e.take_break_now(6), Err(EngineError::Breaking));
    }

    #[test]
    fn config_change_during_break_keeps_current_break() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1200, 0);
        e.set_config(EngineConfig { short_duration: 60, ..cfg() });
        let v = run(&mut e, &mut t, 20, 0);
        assert_eq!(v, vec![EngineEvent::BreakEnded { kind: BreakKind::Short, outcome: Outcome::Taken }]);
    }

    #[test]
    fn lowering_interval_below_accrued_makes_break_due() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 900, 0);
        e.set_config(EngineConfig { short_interval: 600, ..cfg() });
        assert_eq!(started(&run(&mut e, &mut t, 1, 0)), vec![BreakKind::Short]);
    }

    #[test]
    fn snapshot_while_running() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 200, 0);
        assert_eq!(
            e.snapshot(t),
            Snapshot {
                phase: Phase::Running,
                next_kind: BreakKind::Short,
                secs_to_next: 1000,
                next_interval: 1200,
                break_kind: None,
                break_secs_left: None,
                break_total: None,
                can_dodge: true,
                postpone_minutes: 5,
                paused_until: None,
            }
        );
    }

    #[test]
    fn snapshot_while_breaking() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 1205, 0);
        let s = e.snapshot(t);
        assert_eq!(s.phase, Phase::Breaking);
        assert_eq!((s.break_kind, s.break_secs_left, s.break_total), (Some(BreakKind::Short), Some(15), Some(20)));
    }

    #[test]
    fn held_break_starts_after_90_min_anyway() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        assert!(started(&run_s(&mut e, &mut t, 1200 + MAX_HOLD_SECS - 1, true)).is_empty());
        assert_eq!(started(&run_s(&mut e, &mut t, 1, true)).len(), 1);
    }

    #[test]
    fn idle_during_fullscreen_is_not_a_break() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        let mut v = Vec::new();
        for i in 1..=600u64 {
            t += 1;
            v.extend(e.tick(t, i, true));
        }
        assert!(!v.iter().any(|x| matches!(x, EngineEvent::IdleBreak(_))));
        assert_eq!(e.short_active, 600, "watching counts as screen time");
    }

    #[test]
    fn sleep_gap_counts_even_when_suppressed() {
        let (mut e, mut t) = (Engine::new(cfg(), 0), 0);
        run(&mut e, &mut t, 100, 0);
        assert_eq!(e.tick(t + 3600, 0, true), vec![EngineEvent::IdleBreak(BreakKind::Long)]);
    }
}
