//! Full-screen break windows: one per monitor, always on top, take focus back,
//! ignore Alt+F4 while a break runs. Closed only by `close_all` (destroy).
//! `reconcile_now` runs every second and repairs any mismatch (orphaned windows,
//! a failed build, a break that ended mid-build).

use crate::engine::Phase;
use crate::state::{AppState, now_secs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager, Position, Size, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const PREFIX: &str = "overlay-";
static BUILDING: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static PRIMARY_LABEL: Mutex<Option<String>> = Mutex::new(None);

#[derive(Debug, PartialEq)]
pub enum Reconcile {
    Open,
    Close,
}

/// What to do given whether a break runs, overlays exist, and a build is in flight.
pub fn reconcile(breaking: bool, open: bool, building: bool) -> Option<Reconcile> {
    match (breaking, open, building) {
        (false, true, _) => Some(Reconcile::Close),
        (true, false, false) => Some(Reconcile::Open),
        _ => None,
    }
}

fn overlays(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows().into_iter().filter(|(l, _)| l.starts_with(PREFIX)).map(|(_, w)| w).collect()
}

fn breaking(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>().engine.lock().unwrap().snapshot(now_secs()).phase == Phase::Breaking
}

pub fn reconcile_now(app: &AppHandle) {
    match reconcile(breaking(app), !overlays(app).is_empty(), BUILDING.load(Ordering::SeqCst)) {
        Some(Reconcile::Open) => open_all(app),
        Some(Reconcile::Close) => close_all(app),
        None => {}
    }
}

/// Open the overlays. Window creation runs on its own thread: building a webview from
/// a sync command or tray handler (main thread) can deadlock on Windows.
pub fn open_all(app: &AppHandle) {
    if BUILDING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        build_all(&app);
        BUILDING.store(false, Ordering::SeqCst);
    });
}

fn build_all(app: &AppHandle) {
    if !overlays(app).is_empty() || !breaking(app) {
        return;
    }
    // Fresh labels each time: destroyed windows linger briefly, so reusing a label could collide.
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst);
    let monitors = app.available_monitors().unwrap_or_default();
    let primary_pos = app.primary_monitor().ok().flatten().map(|m| *m.position());
    for (i, m) in monitors.iter().enumerate() {
        let is_primary = primary_pos.map_or(i == 0, |p| p == *m.position());
        let label = format!("{PREFIX}{generation}-{i}");
        let url = if is_primary { "overlay?primary=1" } else { "overlay" };
        let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(url.into()))
            .title("Break")
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .shadow(false)
            .visible(false)
            .build();
        let w = match built {
            Ok(w) => w,
            Err(e) => {
                eprintln!("overlay: {e}");
                continue;
            }
        };
        // Physical units per monitor, so mixed-DPI setups are covered exactly.
        let _ = w.set_position(Position::Physical(*m.position()));
        let _ = w.set_size(Size::Physical(*m.size()));
        attach(app, &w);
        // The break may have ended while we were building (e.g. a quick Skip).
        if !breaking(app) {
            close_all(app);
            return;
        }
        let _ = w.show();
        if is_primary {
            *PRIMARY_LABEL.lock().unwrap() = Some(label);
            let _ = w.set_focus();
        }
    }
}

fn attach(app: &AppHandle, w: &WebviewWindow) {
    let app = app.clone();
    w.on_window_event(move |ev| match ev {
        WindowEvent::CloseRequested { api, .. } => {
            if breaking(&app) {
                api.prevent_close();
            }
        }
        WindowEvent::Focused(false) => {
            let app = app.clone();
            // Wait a moment: focus moving between our own overlays is fine.
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(150));
                if !breaking(&app) {
                    return;
                }
                let ws = overlays(&app);
                if ws.iter().any(|w| w.is_focused().unwrap_or(false)) {
                    return;
                }
                for w in &ws {
                    let _ = w.set_always_on_top(true);
                }
                let primary = PRIMARY_LABEL.lock().unwrap().clone();
                let target = primary.and_then(|l| app.get_webview_window(&l)).or_else(|| ws.into_iter().next());
                if let Some(w) = target {
                    let _ = w.set_focus();
                }
            });
        }
        _ => {}
    });
}

pub fn close_all(app: &AppHandle) {
    for w in overlays(app) {
        let _ = w.destroy();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconcile_opens_closes_or_waits() {
        assert_eq!(reconcile(true, false, false), Some(Reconcile::Open));
        assert_eq!(reconcile(true, false, true), None, "a build is already running");
        assert_eq!(reconcile(true, true, false), None);
        assert_eq!(reconcile(false, true, false), Some(Reconcile::Close), "orphaned overlay");
        assert_eq!(reconcile(false, true, true), Some(Reconcile::Close));
        assert_eq!(reconcile(false, false, false), None);
    }
}
