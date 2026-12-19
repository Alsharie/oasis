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

#[derive(Clone, Copy, Debug)]
struct ActiveBreak {
    kind: BreakKind,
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
        }
    }

    pub fn set_config(&mut self, cfg: EngineConfig) {
        self.cfg = cfg;
    }

    pub fn tick(&mut self, now: u64, idle_secs: u64, suppressed: bool) -> Vec<EngineEvent> {
        let _ = suppressed;
        let gap = now.saturating_sub(self.last_tick);
        self.last_tick = now;
        let mut ev = Vec::new();

        if let Some(b) = self.breaking {
            if now >= b.ends_at {
                self.finish(b.kind, Outcome::Taken, &mut ev);
            }
            return ev;
        }

        let eff = if gap > GAP_SECS {
            idle_secs.max(gap)
        } else if self.cfg.idle_counts_as_break {
            idle_secs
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
        if !self.heads_up_sent && self.cfg.heads_up_secs > 0 && secs > 0 && secs <= self.cfg.heads_up_secs {
            self.heads_up_sent = true;
            ev.push(EngineEvent::HeadsUp(kind));
        }
        if let Some(kind) = self.due_kind() {
            self.start(kind, now, &mut ev);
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
        self.breaking = Some(ActiveBreak { kind, ends_at });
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
        if outcome == Outcome::Taken {
            self.reset_for(kind);
            self.dodges = 0;
        }
        ev.push(EngineEvent::BreakEnded { kind, outcome });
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
}
