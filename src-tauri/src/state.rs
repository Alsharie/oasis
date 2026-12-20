//! Shared app state, owned by Tauri and reached via `app.state::<Arc<AppState>>()`.

use crate::engine::{Engine, EngineConfig};
use crate::history::History;
use crate::probe::{SystemProbe, WindowsProbe};
use crate::settings::{self, Settings};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

pub struct AppState {
    pub reminders: Mutex<crate::reminders::Queue>,
    pub wellness: Mutex<crate::wellness::Tracker>,
    pub engine: Mutex<Engine>,
    pub settings: Mutex<Settings>,
    pub history: Mutex<History>,
    pub settings_path: PathBuf,
    pub probe: Box<dyn SystemProbe>,
    /// No settings file existed at launch.
    pub first_run: bool,
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl AppState {
    pub fn init(app: &AppHandle) -> anyhow::Result<AppState> {
        let settings_path = app.path().app_config_dir()?.join("settings.json");
        let (s, first_run) = settings::load_or_init(&settings_path);
        let db_path = app.path().app_data_dir()?.join("history.db");
        let history = History::open(&db_path).or_else(|e| {
            eprintln!("history: cannot open {}: {e}; using memory", db_path.display());
            History::open_in_memory()
        })?;
        Ok(AppState {
            reminders: Mutex::default(),
            wellness: Mutex::default(),
            engine: Mutex::new(Engine::new(EngineConfig::from(&s), now_secs())),
            settings: Mutex::new(s),
            history: Mutex::new(history),
            settings_path,
            probe: Box::new(WindowsProbe),
            first_run,
        })
    }
}
