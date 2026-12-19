//! Blink reminders: a timer over allowed screen time, and the small click-through
//! cue window in the bottom-right corner.

use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, Position, WebviewUrl, WebviewWindowBuilder};

pub struct BlinkTimer {
    every: u64,
    accrued: u64,
}

impl BlinkTimer {
    pub fn new(every_secs: u64) -> Self {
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

const LABEL: &str = "blink";
const SIZE: f64 = 180.0;
const MARGIN: f64 = 24.0;
const SHOW_FOR: Duration = Duration::from_secs(4);

/// Show the cue for a few seconds. Never takes focus and lets clicks pass through.
pub fn show_cue(app: &AppHandle) {
    let app = app.clone();
    // Off the main thread: window creation from it can deadlock on Windows.
    std::thread::spawn(move || {
        let w = match app.get_webview_window(LABEL) {
            Some(w) => w,
            None => match WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("blink".into()))
                .title("Blink")
                .inner_size(SIZE, SIZE)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .resizable(false)
                .focused(false)
                .focusable(false)
                .visible(false)
                .build()
            {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("blink window: {e}");
                    return;
                }
            },
        };
        let _ = w.set_ignore_cursor_events(true);
        if let Ok(Some(m)) = app.primary_monitor() {
            let area = m.work_area();
            let scale = m.scale_factor();
            let side = ((SIZE + MARGIN) * scale) as i32;
            let pos = PhysicalPosition::new(
                area.position.x + area.size.width as i32 - side,
                area.position.y + area.size.height as i32 - side,
            );
            let _ = w.set_position(Position::Physical(pos));
        }
        let _ = w.show();
        std::thread::sleep(SHOW_FOR);
        let _ = w.hide();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
