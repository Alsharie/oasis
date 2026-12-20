use super::*;

#[test]
fn quiet_hours_span_midnight() {
    let mut p = Preferences {
        quiet: true,
        ..Default::default()
    };
    assert!(p.muted(22) && p.muted(7));
    assert!(!p.muted(8) && !p.muted(21));
    p.quiet_start = 10;
    p.quiet_end = 14;
    assert!(p.muted(12) && !p.muted(15));
}

#[test]
fn due_once_and_urgent_cards_take_priority() {
    let mut q = Queue::default();
    let p = Preferences {
        posture: true,
        posture_min: 5,
        ..Default::default()
    };
    for n in 1..=600 {
        q.advance(&p, 1, n);
    }
    assert_eq!(q.pending.len(), 1);
    q.next_slot = 800;
    q.enqueue(Focus, 619);
    q.enqueue(Heads, 620);
    assert_eq!(q.pop(620, false), Some(Heads));
    assert_eq!(q.pop(621, false), Some(Focus));
    assert_eq!(q.pop(750, true), None);
    assert_eq!(q.pop(800, true), Some(Posture));
    q.begin(Posture, Style::default(), false, 800);
    q.enqueue(Water, 801);
    assert_eq!(q.pop(900, true), None);
}

#[test]
fn snooze_wins_over_a_periodic_trigger() {
    let mut q = Queue::default();
    q.enqueue(Water, 500);
    q.enqueue(Water, 200);
    assert_eq!(q.pop(300, true), None);
    assert_eq!(q.pop(500, true), Some(Water));
    assert_eq!(q.pop(501, true), None);
}

#[test]
fn legacy_settings_keep_call_preference() {
    let s: Settings =
        serde_json::from_str(r#"{"respectFullscreen":false,"blinkEveryMin":15}"#).unwrap();
    assert!(!s.protect_calls);
    assert!(s.over_fullscreen);
    assert_eq!(s.blink_every_min, 15);
    let mut s = s;
    s.reminders.styles.insert(
        Water,
        Style {
            seconds: 23,
            ..Default::default()
        },
    );
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
}

#[test]
fn warning_postpone_consumes_one_allowance() {
    let mut e =
        crate::engine::Engine::new(crate::engine::EngineConfig::from(&Settings::default()), 0);
    assert!(e.delay_upcoming().is_err());
    for t in 1..=1170 {
        e.tick(t, 0, false);
    }
    assert_eq!(e.delay_upcoming().unwrap().len(), 1);
    assert_eq!(e.snapshot(1170).secs_to_next, 300);
    assert!(e.delay_upcoming().is_err());
    for t in 1171..=1440 {
        e.tick(t, 0, false);
    }
    e.delay_upcoming().unwrap();
    assert!(!e.snapshot(1440).can_dodge);
}

// Run after pnpm build with --features tauri/custom-protocol on an interactive Windows desktop.
// This isolated shell never initializes autostart, the tray, gamma control or real history.
#[cfg(windows)]
#[test]
#[ignore = "requires a Windows desktop and built frontend"]
fn desktop_reminder() {
    use std::sync::{atomic::AtomicBool, Mutex};
    use std::time::Duration;
    let dir = tempfile::tempdir().unwrap();
    let settings = Settings::default();
    let state = Arc::new(AppState {
        reminders: Mutex::default(),
        wellness: Mutex::default(),
        engine: Mutex::new(crate::engine::Engine::new(
            crate::engine::EngineConfig::from(&settings),
            now_secs(),
        )),
        settings: Mutex::new(settings),
        history: Mutex::new(crate::history::History::open_in_memory().unwrap()),
        settings_path: dir.path().join("settings.json"),
        probe: Box::new(crate::probe::WindowsProbe),
        first_run: false,
    });
    let success = Arc::new(AtomicBool::new(false));
    let passed = success.clone();
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    let app = tauri::Builder::default()
        .any_thread()
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            crate::commands::get_settings,
            crate::commands::get_snapshot,
            crate::reminders::reminder_ready,
            crate::reminders::answer_reminder
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let card = state.reminders.lock().unwrap().begin(
                    Water,
                    Style::default(),
                    false,
                    now_secs(),
                );
                spawn(&handle, card.clone());
                let mut clicked = false;
                for _ in 0..150 {
                    std::thread::sleep(Duration::from_millis(100));
                    if let Some(w) = handle.get_webview_window(&card.label()) {
                        if w.is_visible().unwrap_or(false) && !clicked {
                            std::thread::sleep(Duration::from_millis(500));
                            if w.is_focused().unwrap_or(true) {
                                eprintln!("Reminder took focus");
                                break;
                            }
                            clicked = w
                                .eval("document.querySelector('article button.primary')?.click()")
                                .is_ok();
                        }
                    } else if clicked {
                        let (day, _) = crate::history::local_day_bounds(now_secs() as i64);
                        let glasses = state.history.lock().unwrap().activity(day).unwrap().1;
                        passed.store(glasses == 1, Ordering::SeqCst);
                        break;
                    }
                }
                handle.exit(0);
            });
            Ok(())
        })
        .build(context)
        .unwrap();
    // The last window closes before the worker can inspect the database.
    app.run_return(|_, event| {
        if let tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } = event
        {
            api.prevent_exit();
        }
    });
    assert!(success.load(Ordering::SeqCst));
}
