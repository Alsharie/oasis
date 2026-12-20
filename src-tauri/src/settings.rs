//! User settings: defaults from the spec, clamped to safe ranges, stored as JSON.

use crate::training::{Difficulty, Exercise};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum BreakGuide {
    #[default]
    Rest,
    Breathe,
    Blink,
    Relax,
    Stretch,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub short_interval_min: u32,
    pub short_duration_sec: u32,
    pub long_interval_min: u32,
    pub long_duration_min: u32,
    pub postpone_limit: u8,
    pub postpone_minutes: u32,
    pub pause_when_away: bool,
    #[serde(alias = "respectFullscreen")]
    pub protect_calls: bool,
    pub over_fullscreen: bool,
    pub reminders: crate::reminders::Preferences,
    pub heads_up: bool,
    pub sounds: bool,
    pub start_with_windows: bool,
    pub training_in_long_breaks: bool,
    pub training_reminder: bool,
    pub training_reminder_hour: u32,
    pub difficulty: Difficulty,
    pub seen_exercises: Vec<Exercise>,
    pub blink_reminders: bool,
    pub blink_every_min: u32,
    pub screen_warmth: bool,
    pub evening_hour: u32,
    pub morning_hour: u32,
    pub evening_kelvin: u32,
    pub evening_brightness: u32,
    pub posture_nudges: bool,
    pub reduce_motion: bool,
    pub break_guide: BreakGuide,
    pub dim_breaks: bool,
    pub wellness: crate::wellness::Preferences,
    pub workspace_done: bool,
    pub workspace_pending: Vec<u8>,
    pub workspace_step: u8,
    /// Set once the "Night Light is also on" reminder has been shown.
    pub night_light_warned: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            short_interval_min: 20,
            short_duration_sec: 20,
            long_interval_min: 60,
            long_duration_min: 5,
            postpone_limit: 2,
            postpone_minutes: 5,
            pause_when_away: true,
            protect_calls: true,
            over_fullscreen: true,
            reminders: Default::default(),
            heads_up: true,
            sounds: true,
            start_with_windows: true,
            training_in_long_breaks: true,
            training_reminder: false,
            training_reminder_hour: 17,
            difficulty: Difficulty::Auto,
            seen_exercises: Vec::new(),
            blink_reminders: true,
            blink_every_min: 10,
            screen_warmth: true,
            evening_hour: 20,
            morning_hour: 7,
            evening_kelvin: 4500,
            evening_brightness: 90,
            posture_nudges: true,
            reduce_motion: false,
            break_guide: BreakGuide::Rest,
            dim_breaks: false,
            wellness: Default::default(),
            workspace_done: false,
            workspace_pending: Vec::new(),
            workspace_step: 0,
            night_light_warned: false,
        }
    }
}

impl Settings {
    /// Clamp every value into its allowed range so a hand-edited file can never
    /// produce a break every second (or never).
    pub fn sanitized(mut self) -> Settings {
        self.short_interval_min = self.short_interval_min.clamp(5, 60);
        self.short_duration_sec = self.short_duration_sec.clamp(10, 60);
        self.long_interval_min = self.long_interval_min.clamp(30, 180);
        self.long_duration_min = self.long_duration_min.clamp(1, 15);
        self.postpone_limit = self.postpone_limit.min(3);
        self.postpone_minutes = self.postpone_minutes.clamp(1, self.short_interval_min.min(15));
        self.training_reminder_hour = self.training_reminder_hour.clamp(8, 22);
        self.blink_every_min = self.blink_every_min.clamp(5, 30);
        self.evening_hour = self.evening_hour.clamp(16, 23);
        self.morning_hour = self.morning_hour.clamp(4, 11);
        self.evening_kelvin = self.evening_kelvin.clamp(3400, 6500);
        self.evening_brightness = self.evening_brightness.clamp(70, 100);
        self.seen_exercises.dedup();
        self.wellness.sanitize();
        self.reminders.sanitize();
        self.workspace_step = self.workspace_step.min(5);
        self.workspace_pending.retain(|&step| step < 6);
        self.workspace_pending.sort_unstable();
        self.workspace_pending.dedup();
        if self.long_interval_min <= self.short_interval_min {
            self.long_interval_min = (self.short_interval_min + 10).min(180);
        }
        self
    }
}

/// Load settings; a missing file gives defaults, a corrupt one is kept as
/// `<name>.bak` and defaults are used. Never fails.
pub fn load(path: &Path) -> Settings {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return Settings::default(),
    };
    match serde_json::from_str::<Settings>(&text) {
        Ok(s) => s.sanitized(),
        Err(_) => {
            let mut bak = path.as_os_str().to_owned();
            bak.push(".bak");
            let _ = fs::rename(path, &bak);
            Settings::default()
        }
    }
}

/// Load settings, writing the defaults on first launch so the next launch isn't
/// mistaken for a first run. Returns `(settings, first_run)`.
pub fn load_or_init(path: &Path) -> (Settings, bool) {
    if path.exists() {
        return (load(path), false);
    }
    let s = Settings::default();
    if let Err(e) = save(path, &s) {
        eprintln!("settings: {e}");
    }
    (s, true)
}

/// Save atomically (temp file + rename), creating parent folders.
/// Fields only the app itself changes: a save from the settings UI (which may hold
/// an older copy) must not overwrite them.
pub fn keep_backend_fields(mut incoming: Settings, current: &Settings) -> Settings {
    incoming.night_light_warned = current.night_light_warned;
    incoming.seen_exercises = current.seen_exercises.clone();
    incoming
}

pub fn should_warn_night_light(warmth_on: bool, night_light_on: bool, already_warned: bool) -> bool {
    warmth_on && night_light_on && !already_warned
}

pub fn save(path: &Path, s: &Settings) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    fs::write(&tmp, serde_json::to_string_pretty(s)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_owned_fields_survive_a_ui_save() {
        let current = Settings {
            night_light_warned: true,
            seen_exercises: vec![crate::training::Exercise::Palming],
            ..Settings::default()
        };
        let incoming = Settings { sounds: !Settings::default().sounds, ..Settings::default() };
        let merged = keep_backend_fields(incoming.clone(), &current);
        assert!(merged.night_light_warned);
        assert_eq!(merged.seen_exercises, current.seen_exercises);
        assert_eq!(merged.sounds, incoming.sounds);
    }

    #[test]
    fn night_light_warning_only_once() {
        assert!(should_warn_night_light(true, true, false));
        assert!(!should_warn_night_light(true, true, true));
        assert!(!should_warn_night_light(false, true, false));
        assert!(!should_warn_night_light(true, false, false));
    }
    use std::fs;

    #[test]
    fn defaults_match_spec() {
        let s = Settings::default();
        assert_eq!(
            (s.short_interval_min, s.short_duration_sec, s.long_interval_min, s.long_duration_min),
            (20, 20, 60, 5)
        );
        assert_eq!((s.postpone_limit, s.postpone_minutes), (2, 5));
        assert!(s.pause_when_away && s.protect_calls && s.over_fullscreen && s.heads_up && s.sounds && s.start_with_windows);
    }

    #[test]
    fn sanitize_clamps_out_of_range() {
        let s = Settings {
            short_interval_min: 0,
            short_duration_sec: 999,
            long_interval_min: 1000,
            long_duration_min: 0,
            postpone_limit: 9,
            postpone_minutes: 0,
            ..Default::default()
        }
        .sanitized();
        assert_eq!(
            (s.short_interval_min, s.short_duration_sec, s.long_interval_min, s.long_duration_min),
            (5, 60, 180, 1)
        );
        assert_eq!((s.postpone_limit, s.postpone_minutes), (3, 1));
    }

    #[test]
    fn checkup_progress_survives_reload_and_ignores_unknown_steps() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let s = Settings {
            workspace_step: 4,
            workspace_pending: vec![2, 0, 2, 6],
            ..Default::default()
        };
        save(&path, &s).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.workspace_step, 4);
        assert_eq!(loaded.workspace_pending, vec![0, 2]);
        assert!(!loaded.workspace_done);
    }

    #[test]
    fn postponement_fits_short_interval() {
        let s = Settings { short_interval_min: 5, postpone_minutes: 15, ..Default::default() };
        assert_eq!(s.sanitized().postpone_minutes, 5);
    }

    #[test]
    fn sanitize_keeps_long_interval_above_short() {
        let s = Settings { short_interval_min: 60, long_interval_min: 30, ..Default::default() }.sanitized();
        assert!(s.long_interval_min > s.short_interval_min);
        let s = Settings { short_interval_min: 30, long_interval_min: 30, ..Default::default() }.sanitized();
        assert_eq!(s.long_interval_min, 40);
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(&dir.path().join("nope.json")), Settings::default());
    }

    #[test]
    fn partial_file_fills_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        fs::write(&p, r#"{"shortIntervalMin": 25}"#).unwrap();
        let s = load(&p);
        assert_eq!(s.short_interval_min, 25);
        assert_eq!(s, Settings { short_interval_min: 25, ..Default::default() });
    }

    #[test]
    fn corrupt_file_falls_back_and_backs_up() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        fs::write(&p, "{not json").unwrap();
        assert_eq!(load(&p), Settings::default());
        let bak = dir.path().join("settings.json.bak");
        assert_eq!(fs::read_to_string(bak).unwrap(), "{not json");
    }

    #[test]
    fn save_then_load_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sub").join("settings.json");
        let s = Settings { short_interval_min: 30, postpone_limit: 0, sounds: false, ..Default::default() };
        save(&p, &s).unwrap();
        assert_eq!(load(&p), s);
    }

    #[test]
    fn load_or_init_writes_defaults_once() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        assert_eq!(load_or_init(&p), (Settings::default(), true));
        assert!(p.exists());
        assert_eq!(load_or_init(&p), (Settings::default(), false));
    }

    #[test]
    fn new_settings_defaults_and_clamps() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        fs::write(&p, r#"{"shortIntervalMin": 20}"#).unwrap();
        let s = load(&p);
        assert!(s.training_in_long_breaks && !s.training_reminder && s.blink_reminders && s.screen_warmth);
        assert!(s.posture_nudges && !s.reduce_motion && !s.workspace_done);
        assert_eq!(s.difficulty, Difficulty::Auto);
        assert_eq!((s.training_reminder_hour, s.blink_every_min), (17, 10));
        assert_eq!((s.evening_hour, s.morning_hour, s.evening_kelvin, s.evening_brightness), (20, 7, 4500, 90));
        assert!(s.seen_exercises.is_empty());

        let s = Settings {
            training_reminder_hour: 3,
            blink_every_min: 99,
            evening_hour: 2,
            morning_hour: 20,
            evening_kelvin: 1000,
            evening_brightness: 10,
            ..Default::default()
        }
        .sanitized();
        assert_eq!((s.training_reminder_hour, s.blink_every_min), (8, 30));
        assert_eq!((s.evening_hour, s.morning_hour, s.evening_kelvin, s.evening_brightness), (16, 11, 3400, 70));
    }
}
