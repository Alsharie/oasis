//! User settings: defaults from the spec, clamped to safe ranges, stored as JSON.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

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
    pub respect_fullscreen: bool,
    pub heads_up: bool,
    pub sounds: bool,
    pub start_with_windows: bool,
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
            respect_fullscreen: true,
            heads_up: true,
            sounds: true,
            start_with_windows: true,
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
        self.postpone_minutes = self.postpone_minutes.clamp(1, 15);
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
    use std::fs;

    #[test]
    fn defaults_match_spec() {
        let s = Settings::default();
        assert_eq!(
            (s.short_interval_min, s.short_duration_sec, s.long_interval_min, s.long_duration_min),
            (20, 20, 60, 5)
        );
        assert_eq!((s.postpone_limit, s.postpone_minutes), (2, 5));
        assert!(s.pause_when_away && s.respect_fullscreen && s.heads_up && s.sounds && s.start_with_windows);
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
}
