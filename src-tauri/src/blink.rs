//! Tracks active screen time between blink reminders.

use crate::engine::{EngineEvent, Phase};
use std::sync::Mutex;


pub struct BlinkTimer {
    every: u64,
    accrued: u64,
}

/// The one timer, shared by the runtime loop and `apply_events` (commands end breaks too).
pub static TIMER: Mutex<BlinkTimer> = Mutex::new(BlinkTimer::new(600));

/// Don't cue within this many seconds of a break — it would collide with the overlay.
const NEAR_BREAK_SECS: u64 = 60;

/// Whether screen time counts toward the next cue right now.
pub fn blink_allowed(on: bool, phase: Phase, suppressed: bool, idle_secs: u64, secs_to_next: u64) -> bool {
    on && phase == Phase::Running
        && !suppressed
        && idle_secs < crate::engine::IDLE_SHORT_SECS
        && secs_to_next >= NEAR_BREAK_SECS
}

impl BlinkTimer {
    /// React to engine events: a break or idle credit restarts the count (eyes just rested).
    /// Returns true when a break started and a visible cue must be hidden.
    pub fn observe(&mut self, events: &[EngineEvent]) -> bool {
        let mut hide = false;
        for e in events {
            match e {
                EngineEvent::BreakStarted { .. } => {
                    self.accrued = 0;
                    hide = true;
                }
                EngineEvent::BreakEnded { .. } | EngineEvent::IdleBreak(_) => self.accrued = 0,
                EngineEvent::HeadsUp(_) => {}
            }
        }
        hide
    }

    pub const fn new(every_secs: u64) -> Self {
        BlinkTimer { every: every_secs, accrued: 0 }
    }

    pub fn set_every(&mut self, secs: u64) {
        self.every = secs;
    }

    /// Count `gap` seconds of allowed screen time; true when the cue is due.
    pub fn tick(&mut self, gap: u64, allowed: bool) -> bool {
        if !allowed {
            return false;
        }
        self.accrued += gap;
        if self.accrued >= self.every {
            self.accrued = 0;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{BreakKind, EngineEvent, Outcome, Phase};

    #[test]
    fn cue_not_allowed_near_a_break_or_when_busy() {
        assert!(blink_allowed(true, Phase::Running, false, 0, 600));
        assert!(!blink_allowed(true, Phase::Running, false, 0, 59));
        assert!(blink_allowed(true, Phase::Running, false, 0, 60));
        assert!(!blink_allowed(false, Phase::Running, false, 0, 600));
        assert!(!blink_allowed(true, Phase::Breaking, false, 0, 600));
        assert!(!blink_allowed(true, Phase::Paused, false, 0, 600));
        assert!(!blink_allowed(true, Phase::Held, false, 0, 600));
        assert!(!blink_allowed(true, Phase::Running, true, 0, 600));
        assert!(!blink_allowed(true, Phase::Running, false, 120, 600));
    }

    #[test]
    fn break_events_restart_the_count_and_hide_on_start() {
        let mut t = BlinkTimer::new(600);
        run(&mut t, 599, true);
        assert!(t.observe(&[EngineEvent::BreakStarted { kind: BreakKind::Short, ends_at: 0 }]));
        assert!(!t.observe(&[EngineEvent::BreakEnded { kind: BreakKind::Short, outcome: Outcome::Taken }]));
        assert_eq!(run(&mut t, 599, true), 0);
        assert!(!t.observe(&[EngineEvent::IdleBreak(BreakKind::Short)]));
        assert_eq!(run(&mut t, 599, true), 0);
        assert_eq!(run(&mut t, 1, true), 1);
    }

    fn run(t: &mut BlinkTimer, secs: u64, allowed: bool) -> usize {
        (0..secs).filter(|_| t.tick(1, allowed)).count()
    }

    #[test]
    fn fires_after_interval() {
        let mut t = BlinkTimer::new(600);
        assert_eq!(run(&mut t, 599, true), 0);
        assert_eq!(run(&mut t, 1, true), 1);
    }

    #[test]
    fn no_blink_when_not_allowed() {
        let mut t = BlinkTimer::new(600);
        assert_eq!(run(&mut t, 1200, false), 0);
        assert_eq!(run(&mut t, 599, true), 0, "time while not allowed doesn't count");
        assert_eq!(run(&mut t, 1, true), 1);
    }

    #[test]
    fn resets_after_firing() {
        let mut t = BlinkTimer::new(600);
        assert_eq!(run(&mut t, 1800, true), 3);
    }

    #[test]
    fn shorter_interval_applies_immediately() {
        let mut t = BlinkTimer::new(600);
        run(&mut t, 400, true);
        t.set_every(300);
        assert!(t.tick(1, true));
    }
}
