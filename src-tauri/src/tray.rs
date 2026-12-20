//! System tray: status line, quick actions, grey icon while paused.

use crate::commands;
use crate::engine::{Phase, Snapshot};
use chrono::{Local, TimeZone};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

struct TrayHandles {
    tray: TrayIcon,
    status: MenuItem<Wry>,
    resume: MenuItem<Wry>,
    active_icon: Image<'static>,
    paused_icon: Image<'static>,
    cache: Mutex<TrayCache>,
}

/// What the tray currently shows, to skip no-op updates.
#[derive(Default)]
pub struct TrayCache {
    text: String,
    paused: Option<bool>,
}

/// What changed since the last update.
#[derive(Debug, Default)]
pub struct TrayDelta {
    pub text: Option<String>,
    pub paused: Option<bool>,
}

#[cfg(test)]
pub fn diff(cache: &mut TrayCache, snap: &Snapshot) -> TrayDelta {
    diff_with_schedule(cache, snap, false)
}

fn diff_with_schedule(cache: &mut TrayCache, snap: &Snapshot, outside: bool) -> TrayDelta {
    let text = if outside && snap.phase == Phase::Running {
        "Outside work hours".into()
    } else { status_text(snap) };
    let paused = snap.phase == Phase::Paused;
    TrayDelta {
        text: (cache.text != text).then(|| {
            cache.text = text.clone();
            text
        }),
        paused: (cache.paused != Some(paused)).then(|| {
            cache.paused = Some(paused);
            paused
        }),
    }
}

pub fn status_text(snap: &Snapshot) -> String {
    match snap.phase {
        Phase::Running => format!("Next break in {} min", snap.secs_to_next.div_ceil(60).max(1)),
        Phase::Breaking => "Break in progress".into(),
        Phase::Held => "Waiting for your call/full screen to end".into(),
        Phase::Paused => match snap.paused_until.and_then(|t| Local.timestamp_opt(t as i64, 0).single()) {
            Some(t) => format!("Paused until {}", t.format("%H:%M")),
            None => "Paused".into(),
        },
    }
}

/// One RGBA pixel to grey (luma), alpha kept.
fn greyscale(px: &[u8]) -> [u8; 4] {
    let l = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) as u8;
    let dim = (l as f32 * 0.8) as u8;
    [dim, dim, dim, px[3]]
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Starting…", false, None::<&str>)?;
    let break_now = MenuItem::with_id(app, "break_now", "Take break now", true, None::<&str>)?;
    let long_break = MenuItem::with_id(app, "long_break", "Take long break now", true, None::<&str>)?;
    let train = MenuItem::with_id(app, "train", "Train now", true, None::<&str>)?;
    let p30 = MenuItem::with_id(app, "pause_30", "30 minutes", true, None::<&str>)?;
    let p60 = MenuItem::with_id(app, "pause_60", "1 hour", true, None::<&str>)?;
    let ptm = MenuItem::with_id(app, "pause_tomorrow", "Until tomorrow", true, None::<&str>)?;
    let pause = Submenu::with_items(app, "Pause", true, &[&p30, &p60, &ptm])?;
    let resume = MenuItem::with_id(app, "resume", "Resume", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open Blinkwell", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &break_now,
            &long_break,
            &train,
            &pause,
            &resume,
            &PredefinedMenuItem::separator(app)?,
            &open,
            &quit,
        ],
    )?;

    let active_icon = app.default_window_icon().cloned().expect("bundle has an icon").to_owned();
    let grey: Vec<u8> = active_icon.rgba().chunks_exact(4).flat_map(greyscale).collect();
    let paused_icon = Image::new_owned(grey, active_icon.width(), active_icon.height());

    let tray = TrayIconBuilder::with_id("main")
        .icon(active_icon.clone())
        .tooltip("Blinkwell")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| {
            let app = app.clone();
            let r = match ev.id.as_ref() {
                "break_now" => commands::take_break_now(app.clone()),
                "long_break" => commands::take_long_break(app.clone()),
                "train" => {
                    commands::start_training(app.clone());
                    Ok(())
                }
                "pause_30" => commands::pause(app.clone(), Some(30)),
                "pause_60" => commands::pause(app.clone(), Some(60)),
                "pause_tomorrow" => commands::pause(app.clone(), None),
                "resume" => {
                    commands::resume(app.clone());
                    Ok(())
                }
                "open" => {
                    crate::show_main(&app);
                    Ok(())
                }
                "quit" => {
                    app.exit(0);
                    Ok(())
                }
                _ => Ok(()),
            };
            if let Err(e) = r {
                eprintln!("tray: {e}");
            }
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                crate::show_main(tray.app_handle());
            }
        })
        .build(app)?;

    app.manage(TrayHandles {
        tray,
        status,
        resume,
        active_icon,
        paused_icon,
        cache: Mutex::new(TrayCache::default()),
    });
    Ok(())
}

/// Refresh the status line, tooltip and icon — only when something changed.
///
/// Rule: never hold a lock across a Tauri UI call. Those calls block on the main
/// thread when made from another thread, and the main thread also calls this
/// (via commands) — holding a lock there deadlocks the app. So: work out the
/// change under the lock, drop it, then hand the UI calls to the main thread
/// without waiting.
pub fn update(app: &AppHandle, snap: &Snapshot) {
    let Some(h) = app.try_state::<TrayHandles>() else { return };
    let outside = app.state::<std::sync::Arc<crate::state::AppState>>().wellness.lock().unwrap().outside();
    let delta = diff_with_schedule(&mut h.cache.lock().unwrap(), snap, outside);
    if delta.text.is_none() && delta.paused.is_none() {
        return;
    }
    let (tray, status, resume) = (h.tray.clone(), h.status.clone(), h.resume.clone());
    let (active, paused_icon) = (h.active_icon.clone(), h.paused_icon.clone());
    let _ = app.run_on_main_thread(move || {
        if let Some(text) = delta.text {
            let _ = status.set_text(&text);
            let _ = tray.set_tooltip(Some(format!("Blinkwell — {text}")));
        }
        if let Some(paused) = delta.paused {
            let _ = tray.set_icon(Some(if paused { paused_icon } else { active }));
            let _ = resume.set_enabled(paused);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::BreakKind;

    fn snap(phase: Phase, secs_to_next: u64, paused_until: Option<u64>) -> Snapshot {
        Snapshot {
            phase,
            next_kind: BreakKind::Short,
            secs_to_next,
            next_interval: 1200,
            break_kind: None,
            break_secs_left: None,
            break_total: None,
            can_dodge: true,
            postpone_minutes: 5,
            paused_until,
        }
    }

    #[test]
    fn status_text_per_phase() {
        assert_eq!(status_text(&snap(Phase::Running, 372, None)), "Next break in 7 min");
        assert_eq!(status_text(&snap(Phase::Running, 20, None)), "Next break in 1 min");
        assert_eq!(status_text(&snap(Phase::Breaking, 0, None)), "Break in progress");
        assert_eq!(status_text(&snap(Phase::Held, 0, None)), "Waiting for your call/full screen to end");
        let until = Local.with_ymd_and_hms(2026, 12, 20, 6, 0, 0).unwrap().timestamp() as u64;
        assert_eq!(status_text(&snap(Phase::Paused, 0, Some(until))), "Paused until 06:00");
    }

    #[test]
    fn greyscale_keeps_alpha_and_equalises_channels() {
        let px = greyscale(&[200, 100, 0, 128]);
        assert_eq!(px[3], 128);
        assert!(px[0] == px[1] && px[1] == px[2]);
    }

    #[test]
    fn tray_diff_reports_only_changes() {
        let mut c = TrayCache::default();
        let d = diff(&mut c, &snap(Phase::Running, 372, None));
        assert_eq!((d.text.as_deref(), d.paused), (Some("Next break in 7 min"), Some(false)));
        let d = diff(&mut c, &snap(Phase::Running, 370, None));
        assert_eq!((d.text, d.paused), (None, None));
        let d = diff(&mut c, &snap(Phase::Paused, 0, None));
        assert_eq!((d.text.as_deref(), d.paused), (Some("Paused"), Some(true)));
    }
}
