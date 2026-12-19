//! Full-screen break windows: one per monitor, always on top, take focus back,
//! ignore Alt+F4. Closed only by `close_all` (destroy).

use crate::engine::Phase;
use crate::state::{AppState, now_secs};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager, Position, Size, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const PREFIX: &str = "overlay-";
static BUILD_LOCK: Mutex<()> = Mutex::new(());

fn overlays(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows().into_iter().filter(|(l, _)| l.starts_with(PREFIX)).map(|(_, w)| w).collect()
}

fn breaking(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>().engine.lock().unwrap().snapshot(now_secs()).phase == Phase::Breaking
}

/// Open the overlays. Window creation runs on its own thread: building a webview from
/// a sync command or tray handler (main thread) can deadlock on Windows.
pub fn open_all(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _guard = BUILD_LOCK.lock().unwrap();
        if !overlays(&app).is_empty() || !breaking(&app) {
            return;
        }
        let monitors = app.available_monitors().unwrap_or_default();
        let primary_pos = app.primary_monitor().ok().flatten().map(|m| *m.position());
        for (i, m) in monitors.iter().enumerate() {
            let is_primary = primary_pos.map_or(i == 0, |p| p == *m.position());
            let url = if is_primary { "overlay?primary=1" } else { "overlay" };
            let built = WebviewWindowBuilder::new(&app, format!("{PREFIX}{i}"), WebviewUrl::App(url.into()))
                .title("EyeGuard break")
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
            let _ = w.show();
            if is_primary {
                let _ = w.set_focus();
            }
            attach(&app, &w);
        }
    });
}

fn attach(app: &AppHandle, w: &WebviewWindow) {
    let app = app.clone();
    w.on_window_event(move |ev| match ev {
        WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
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
                let primary = app.get_webview_window(&format!("{PREFIX}0"));
                if let Some(w) = primary.or_else(|| ws.into_iter().next()) {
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
