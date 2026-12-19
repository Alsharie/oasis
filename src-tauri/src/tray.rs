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
    last_text: Mutex<String>,
    last_paused: Mutex<Option<bool>>,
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
    let p30 = MenuItem::with_id(app, "pause_30", "30 minutes", true, None::<&str>)?;
    let p60 = MenuItem::with_id(app, "pause_60", "1 hour", true, None::<&str>)?;
    let ptm = MenuItem::with_id(app, "pause_tomorrow", "Until tomorrow", true, None::<&str>)?;
    let pause = Submenu::with_items(app, "Pause", true, &[&p30, &p60, &ptm])?;
    let resume = MenuItem::with_id(app, "resume", "Resume", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open EyeGuard", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &break_now,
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
        .tooltip("EyeGuard")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| {
            let app = app.clone();
            let r = match ev.id.as_ref() {
                "break_now" => commands::take_break_now(app.clone()),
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
        last_text: Mutex::new(String::new()),
        last_paused: Mutex::new(None),
    });
    Ok(())
}

/// Refresh the status line, tooltip and icon — only when something changed.
pub fn update(app: &AppHandle, snap: &Snapshot) {
    let Some(h) = app.try_state::<TrayHandles>() else { return };
    let text = status_text(snap);
    {
        let mut last = h.last_text.lock().unwrap();
        if *last != text {
            let _ = h.status.set_text(&text);
            let _ = h.tray.set_tooltip(Some(format!("EyeGuard — {text}")));
            *last = text;
        }
    }
    let paused = snap.phase == Phase::Paused;
    let mut last = h.last_paused.lock().unwrap();
    if *last != Some(paused) {
        let icon = if paused { &h.paused_icon } else { &h.active_icon };
        let _ = h.tray.set_icon(Some(icon.clone()));
        let _ = h.resume.set_enabled(paused);
        *last = Some(paused);
    }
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
}
