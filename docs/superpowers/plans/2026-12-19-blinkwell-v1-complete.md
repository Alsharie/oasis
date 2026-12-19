# Blinkwell — Plan 2: Complete v1 — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finish every v1 feature in the spec on top of plan 1 — rename to Blinkwell with a new icon, eye training (in long breaks + 5-min sessions + progression/streak), blink reminders, screen warmth/dimming, workspace checkup + posture nudges, daily eye check-in with warning signs and trend, full eye score, CSV export, reset, reduce-motion, and a Windows installer.

**Architecture:** Same shape as plan 1: every rule that can be pure lives in a clock/inputs-injected Rust module with unit tests (`training.rs`, `blink.rs`, `screen.rs`, `history.rs` additions); the runtime loop and commands glue them to Windows and the Svelte UI. New windows: `training` (5-min session) and `blink` (click-through corner cue). Long-break overlay renders a routine supplied by Rust.

**Tech Stack:** as plan 1, plus `tauri-plugin-dialog` (save/confirm dialogs).

**Spec:** `docs/superpowers/specs/2026-12-19-eye-guard-design.md` (§6.1 B–I). Plan 1: `docs/superpowers/plans/2026-12-19-eyeguard-core-breaks.md` (its Global Constraints still apply).

**Owner decisions since the spec:** product name **Blinkwell** (the name "EyeGuard" is taken by another Windows app); new icon `src-tauri/app-icon.svg`; build everything in one go without pausing for plan review.

## Global Constraints

- Everything in plan 1's Global Constraints, with the product name now **Blinkwell** (identifier `com.blinkwell.app`, window/tray/toast titles "Blinkwell").
- Exact copy: training disclaimer "Exercises relieve eye strain. They don't change your glasses prescription."; warning-sign message title "Please see an eye doctor or urgent care now" and body "These symptoms can be signs of a problem that needs a doctor today. Blinkwell can't assess them."; posture tips (rotate): "Sit back and let your shoulders drop", "Feet flat, back against the chair", "Bring the screen to arm's length".
- Warning signs (exact list): sudden vision loss, flashes of light, a shower of new floaters, eye pain, double vision. Other symptoms: tired, dry, burning, blurry, headache.
- Defaults: mini routine in long breaks on; daily training reminder off (17:00); difficulty Auto; blink reminders on, every 10 min (5–30); screen warmth on, evening 20:00, morning 07:00, evening colour 4500 K (3400–6500), evening brightness 90 % (70–100), 30-min transitions; posture nudges on; reduce motion off.
- Nothing leaves the machine. Gamma must be restored to normal when the feature is turned off, on Quit, and on startup.

## Review Focus

1. **Gamma left warm/dim after Quit, crash or turning the feature off** → screen returns to normal. (Task 6: `identity_ramp_is_linear`; runtime restores on start/quit/disable.)
2. **Windows rejects the gamma ramp** (driver/limits) → no crash, no retry storm; feature reports "not supported on this display" once. (Task 6: `apply` returns error → logged once, setting stays.)
3. **Long break shorter than the routine** (long break 1 min) → routine fits inside the break, no negative rest time. (Task 2: `routine_fits_short_long_break`.)
4. **Check-in with a warning sign ticked** → only the doctor message, no other advice, and it is always shown even if other answers are missing. (Task 8: `red_flag_detected_for_any_warning_sign`.)
5. **Blink cue during a break, pause, call or idle** → never shown then. (Task 5: `no_blink_when_not_allowed`.)

---

### Task 1: Rename to Blinkwell and new icon

**Files:** Modify `src-tauri/Cargo.toml` (package `blinkwell`, lib `blinkwell_lib`), `src-tauri/src/main.rs`, `src-tauri/tauri.conf.json` (productName "Blinkwell", identifier `com.blinkwell.app`, window title), all user-visible strings ("EyeGuard" → "Blinkwell" in Rust and Svelte, tray tooltip/titles, toast title, overlay title, sidebar brand, footer "Blinkwell gives general guidance and is not a medical device."), `src/app.html` title, `package.json` name; regenerate `src-tauri/icons/*` with `pnpm tauri icon src-tauri/app-icon.svg` (delete generated `android/`, `ios/` folders). Rename Rust module docs mentioning EyeGuard. Event name `blinkwell://snapshot` (Rust const + `api.ts`).
- [ ] Verify: `rg -i eyeguard src src-tauri/src src-tauri/tauri.conf.json src-tauri/Cargo.toml package.json` → no matches; `cargo test --lib`, `pnpm test`, `pnpm check` pass; `pnpm tauri dev` window title "Blinkwell".
- [ ] Commit `chore: rename to Blinkwell and new icon`.

---

### Task 2: Training catalog, routines and progression (Rust, pure)

**Files:** Create `src-tauri/src/training.rs` (tests in-module).

**Interfaces — Produces:**
- `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "kebab-case")] pub enum Exercise { FollowDot, JumpDot, NearFar, FingerToNose, SlowBlinks, Palming }` with `pub const ALL: [Exercise; 6]`.
- `#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum Difficulty { Easy, Auto, Hard }`
- `#[derive(Clone, Debug, PartialEq, Serialize)] #[serde(rename_all = "camelCase")] pub struct Step { pub exercise: Exercise, pub secs: u64, pub speed: f32 }`
- `pub fn level(difficulty: Difficulty, streak_days: u32) -> f32` — Easy 0.8, Hard 1.3, Auto `1.0 + 0.05 * min(streak, 6)` (1.0–1.3).
- `pub fn mini_routine(day_seed: u64, break_secs: u64, level: f32) -> Vec<Step>` — 3 exercises, rotating by `day_seed` (no exercise repeats within a routine; consecutive seeds give different first exercises); base 30 s each scaled by `level`, total capped at `min(120, break_secs - 30)`; empty if `break_secs < 60`.
- `pub fn full_session(level: f32) -> Vec<Step>` — all six in order FollowDot, JumpDot, NearFar, FingerToNose, SlowBlinks, Palming; base 50 s each scaled by `level`, total ≥ 270 s and ≤ 330 s at level 1.0 (≈ 5 min).
- `speed` = `level` (UI scales animation speed by it).

- [ ] **Tests:** `level_by_difficulty_and_streak` (Easy 0.8, Hard 1.3, Auto 1.0 at 0 days, 1.3 at 6+ days); `mini_routine_three_distinct_exercises`; `mini_routine_rotates_by_day` (seed 0 vs 1 first exercise differ); `routine_fits_short_long_break` (break 90 → total ≤ 60; break 59 → empty; break 300 → total ≤ 120); `full_session_is_about_five_minutes` (level 1.0 → 270..=330 s, six steps in order).
- [ ] RED → implement → GREEN (`cargo test training`). Commit `feat: training routines and progression`.

---

### Task 3: Training history, streak, settings fields

**Files:** Modify `src-tauri/src/history.rs`, `src-tauri/src/settings.rs`.

**Interfaces — Produces:**
- Table `training(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, kind TEXT NOT NULL)` (`kind` ∈ `mini|full`). `History::record_training(&self, at: i64, kind: &str) -> anyhow::Result<()>`; `History::training_count(&self, from: i64, to: i64) -> anyhow::Result<u32>`; `History::training_streak(&self, now: i64) -> anyhow::Result<u32>` — consecutive local days ending today (or yesterday if none today yet) with ≥ 1 session.
- Settings fields (camelCase, defaults per Global Constraints): `training_in_long_breaks: bool`, `training_reminder: bool`, `training_reminder_hour: u32` (8–22), `difficulty: Difficulty`, `seen_exercises: Vec<Exercise>`, `blink_reminders: bool`, `blink_every_min: u32` (5–30), `screen_warmth: bool`, `evening_hour: u32` (16–23), `morning_hour: u32` (4–11), `evening_kelvin: u32` (3400–6500), `evening_brightness: u32` (70–100), `posture_nudges: bool`, `reduce_motion: bool`, `workspace_done: bool`. All clamped in `sanitized()`.
- [ ] **Tests:** `streak_counts_consecutive_days` (sessions today, yesterday, 2 days ago, none 3 days ago → 3; none today but yesterday → counts from yesterday; gap → 0); `training_count_in_range`; `new_settings_defaults_and_clamps` (old file without new fields loads with defaults; out-of-range hours/kelvin clamp).
- [ ] RED → implement → GREEN. Commit `feat: training history, streak and new settings`.

---

### Task 4: Training UI — exercises, long-break routine, 5-min session window

**Files:** Create `src/lib/exercises/paths.ts` (+ `paths.test.ts`), `src/lib/exercises/ExercisePlayer.svelte`, `src/lib/exercises/copy.ts`, `src/training/Training.svelte`, `src/routes/training/+page.svelte`; modify `src/overlay/Overlay.svelte`, `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/tray.rs` (add "Train now"), `src/main/pages/Overview.svelte` (Train now button + streak stat), `src/main/Sidebar.svelte` + `src/main/pages/Training.svelte` (settings page), capability windows list (+`training`, `blink`).

**Interfaces:**
- Commands: `get_long_break_routine() -> Vec<Step>` (empty when `training_in_long_breaks` is off; seed = local day number; level from difficulty + streak; uses the current long break's duration), `start_training()` (opens/focuses window `training`, 760×560, centred, normal decorations, URL `training`), `finish_training(kind: String)` (records + returns new streak), `mark_exercise_seen(exercise: Exercise)`, `get_full_session() -> Vec<Step>`; `TodayStats` gains `trained_today: bool` and `streak: u32`.
- TS: `pursuitPoint(pattern: 'line' | 'circle' | 'eight', t: number): { x: number; y: number }` (unit square 0..1, period 1, centred at 0.5), `jumpTargets(seed: number, n: number): { x: number; y: number }[]` (deterministic, all within 0.1..0.9, consecutive targets ≥ 0.3 apart), `stepAt(steps: Step[], elapsed: number): { index: number; stepElapsed: number } | null`.
- Copy per exercise (`copy.ts`): title + one-line instruction + first-time explanation (2 sentences) for each of the six (wording is the builder's, matching spec §6.1B descriptions).

Behaviour:
- `ExercisePlayer` takes `step`, `stepElapsed`, `reduceMotion`, renders: FollowDot (dot follows line → circle → eight within the step), JumpDot (dot jumps every ~1.2 s / speed), NearFar (alternating "Look at your thumb" / "Now far away" every 6 s, soft chime on switch if sounds), FingerToNose (instruction + slow progress ring), SlowBlinks (animated eye closes/opens every 4 s), Palming (screen dims to near-black, "Palms over your eyes" + countdown). Reduce motion keeps the moving dot (spec) but removes glows/pulses.
- First time an exercise appears, show its explanation for its first 5 s and call `mark_exercise_seen`.
- Long-break overlay: if the routine is non-empty, play it first (elapsed = total − left), then show the long-break rest copy for the remaining time; record `finish_training("mini")` when the routine completes. Below the routine: the disclaimer line.
- Training window: intro screen ("5-minute session", streak, Start), the six steps with a step indicator (1/6 …), end screen ("Done — streak N days"), `finish_training("full")`. Closable at any time (not recorded unless finished).
- Daily reminder: runtime sends a toast "Time for your 5-minute eye training" once per day at `training_reminder_hour` if enabled and not trained today.
- Training settings page: Toggle "Mini routine in long breaks", Toggle "Daily training reminder" + Slider hour 8–22, Segmented Difficulty Easy/Auto/Hard, disclaimer.
- [ ] **Tests (vitest):** `pursuitPoint` stays inside 0..1 for t in 0..1 step 0.01 and returns to start at t=1 for all patterns; `jumpTargets` deterministic, in range, spacing ≥ 0.3; `stepAt` (steps 30/30/30: elapsed 0 → {0,0}, 45 → {1,15}, 90 → null). Rust: `daily_reminder_due` pure fn in `runtime.rs` — `reminder_due(now_local: DateTime<Local>, hour: u32, trained_today: bool, sent_today: bool) -> bool`.
- [ ] RED → implement → GREEN; manual: long break shows routine then rest; Train now opens session; streak updates. Commit `feat: eye training in long breaks and 5-minute sessions`.

---

### Task 5: Blink reminders

**Files:** Create `src-tauri/src/blink.rs` (pure, tests), `src/blink/Blink.svelte`, `src/routes/blink/+page.svelte`, `src/main/pages/DryEye.svelte`; modify `runtime.rs`, sidebar.

**Interfaces:** `pub struct BlinkTimer` with `pub fn new(every_secs: u64) -> Self`, `pub fn set_every(&mut self, secs: u64)`, `pub fn tick(&mut self, gap: u64, allowed: bool) -> bool` (returns true when the cue should show; accrues only while `allowed`; resets after firing). Runtime `allowed` = setting on ∧ phase Running ∧ not suppressed ∧ idle < 120 s. Window `blink`: 180×180, transparent, no decorations, always on top, skip taskbar, `focused(false)`, `set_ignore_cursor_events(true)`, bottom-right of the primary monitor's work area (24 px margin); created once hidden, shown for 4 s per cue (soft teal pulse + "Blink" text), then hidden. Dry eye page: Toggle "Blink reminders", Slider "Every" 5–30 min; card "Tips" with the spec's advice (fan/AC not at face, humidifier if dry).
- [ ] **Tests:** `fires_after_interval`, `no_blink_when_not_allowed` (allowed=false for 2× interval → never fires, doesn't accrue), `resets_after_firing`.
- [ ] RED → implement → GREEN; manual: cue appears bottom-right, can click through it, never steals focus. Commit `feat: blink reminders`.

---

### Task 6: Screen warmth and dimming

**Files:** Create `src-tauri/src/screen.rs` (pure maths + tests; Windows apply), `src/main/pages/Screen.svelte`; modify `runtime.rs`, `lib.rs` (restore on start/exit), sidebar.

**Interfaces:**
- `pub fn target_at(now: chrono::NaiveTime, evening_hour: u32, morning_hour: u32, evening_kelvin: u32, evening_brightness: u32) -> (u32, f32)` — day = (6500 K, 1.0); evening = (evening_kelvin, brightness/100); linear 30-min transition starting at `evening_hour:00` and at `morning_hour:00`; handles evening > morning across midnight.
- `pub fn kelvin_to_rgb(k: u32) -> (f32, f32, f32)` — channel multipliers 0..1, 6500 K → (1,1,1), lower K → blue < green < red = 1 (Tanner Helland approximation, clamped).
- `pub fn ramp(k: u32, brightness: f32) -> [[u16; 256]; 3]`; `pub fn identity_ramp() -> [[u16; 256]; 3]`.
- `pub fn apply(r: &[[u16; 256]; 3]) -> anyhow::Result<()>` — Windows: `SetDeviceGammaRamp` on each display's DC (enumerate with `EnumDisplayDevicesW`/`CreateDCW`); error if any fails.
- `pub fn night_light_on() -> bool` — reads the Windows Night Light state blob (`HKCU\...\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate`, value `Data`); false on any failure.
- Runtime: once per minute (and on settings change) compute target and apply if changed; on failure log once and stop retrying until settings change; on startup apply identity first; on Quit / feature off apply identity. If `night_light_on()` and warmth on, toast once per launch: "Windows Night Light is also on — use one of them so the screen isn't double-warmed."
- Screen page: Toggle "Warmer, dimmer screen in the evening", Slider "Evening starts" 16–23 h, "Morning" 4–11 h, "Evening colour" 3400–6500 K step 100, "Evening brightness" 70–100 % step 5, live preview swatch.
- [ ] **Tests:** `day_and_evening_targets`, `transition_is_linear_over_30_min`, `wraps_past_midnight`, `kelvin_6500_is_neutral`, `lower_kelvin_cuts_blue_more_than_green`, `identity_ramp_is_linear`, `ramp_scales_with_brightness`.
- [ ] RED → implement → GREEN; manual: set evening hour to now → screen warms over the transition; toggle off → back to normal; Quit → normal. Commit `feat: evening screen warmth and dimming`.

---

### Task 7: Workspace checkup and posture nudges

**Files:** Create `src/main/pages/Workspace.svelte`, `src/lib/posture.ts` (+ test); modify `Overlay.svelte`, `App.svelte` (first run → open Workspace page with the checkup), sidebar.

Behaviour: checkup = 6 steps from spec §6.1E (arm's length 50–70 cm; top of screen at/below eye level; no bright window behind/in front; room light ≈ screen brightness; font big enough not to lean in; no fan/AC at face), each a card with a short why and buttons "Done" / "Not yet" (Not yet keeps a reminder chip on the page); finishing sets `workspace_done`. Re-run button. Posture toggle on this page. Overlay: short breaks show `postureTip(n)` under the subtitle when `posture_nudges` and `n % 3 === 0`, where `n` = today's taken count.
- TS: `postureTip(n: number): string | null` → tip from the Global Constraints list rotating by `n / 3`, `null` when `n % 3 !== 0`.
- [ ] **Tests:** `postureTip` returns null for 1, 2; a tip for 0, 3, 6 cycling through all three.
- [ ] RED → implement → GREEN. Commit `feat: workspace checkup and posture nudges`.

---

### Task 8: Daily eye check-in, warning signs, trend

**Files:** Modify `history.rs`, `commands.rs`; create `src-tauri/src/checkin.rs` (pure), `src/lib/components/CheckIn.svelte`, `src/main/pages/EyeHealth.svelte`, `src/lib/components/TrendChart.svelte`; modify `Overview.svelte`, `Overlay.svelte`.

**Interfaces:**
- Table `checkins(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, score INTEGER NOT NULL, symptoms TEXT NOT NULL)` (JSON array of symptom ids). `History::record_checkin(at, score: u8, symptoms: &[String])`, `History::checkin_on(from, to) -> Option<(u8, Vec<String>)>`, `History::checkin_series(from: i64, days: u32) -> Vec<Option<u8>>` (one per local day).
- `checkin.rs`: `pub const WARNING_SIGNS: [&str; 5] = ["vision-loss", "flashes", "floaters", "eye-pain", "double-vision"]`, `pub const SYMPTOMS: [&str; 5] = ["tired", "dry", "burning", "blurry", "headache"]`, `pub fn has_red_flag(symptoms: &[String]) -> bool`.
- Commands: `submit_checkin(score: u8, symptoms: Vec<String>) -> CheckinResult { red_flag: bool }` (score clamped 1–5, unknown symptom ids dropped), `get_checkin_today() -> Option<...>`, `get_checkin_series(days: u32) -> Vec<Option<u8>>`.
- UI: `CheckIn` = 1–5 face/number buttons + symptom chips (warning signs in their own group labelled "Warning signs") + Submit. If `red_flag`, replace the form with the red doctor message (exact copy) and nothing else. Shown: as a card on Overview until done today; inside the first long break of the day after the routine. Eye health page: today's check-in (or the form), trend chart (last 7 / 30 days toggle; bar per day, empty days shown as gaps, y 1–5, teal bars, violet average line) — read the `dataviz` skill before building the chart — and footer note.
- [ ] **Tests:** `red_flag_detected_for_any_warning_sign` (each of the five → true; only ordinary symptoms → false), `unknown_symptoms_dropped_and_score_clamped`, `checkin_series_has_gaps` (check-ins on day 0 and 2 of 3 → [Some, None, Some]).
- [ ] RED → implement → GREEN. Commit `feat: daily eye check-in with warning signs and trend`.

---

### Task 9: Full eye score, CSV export, reset, appearance

**Files:** Modify `history.rs` (`eye_score`), `commands.rs`, `General.svelte`, create `src/main/pages/Appearance.svelte`; add `tauri-plugin-dialog`.

- `pub fn eye_score(s: &DaySummary, trained_today: bool, checkin: Option<u8>) -> u8` = round(60 × breaks share (100 % when none) + 20 × trained + 20 × (checkin score − 1) / 4 (10 if no check-in yet)). Tooltip on Overview (exact): "60% breaks taken · 20% training today · 20% how your eyes feel".
- `export_csv(path: String)` writes `type,at_iso,kind_or_score,outcome_or_symptoms` rows for breaks, training and check-ins (RFC 4180 quoting). General page: "Export history (CSV)" → save dialog. `reset_all_data()` after a confirm dialog ("Delete all history and reset settings?"): clears all tables, writes default settings, applies them.
- Appearance page: Toggle "Reduce motion" (adds `data-reduce-motion` on `<html>` in every window; CSS disables glows/pulses/transitions; training dot still moves).
- [ ] **Tests:** `eye_score_full_formula` (all breaks taken + trained + score 5 → 100; nothing finished, no training, no check-in → 70; 50 % breaks, no training, score 1 → 30), `csv_escapes_and_lists_all_rows`, `reset_clears_everything`.
- [ ] RED → implement → GREEN. Commit `feat: full eye score, export, reset, reduce motion`.

---

### Task 10: Installer and final pass

**Files:** `src-tauri/tauri.conf.json` (`bundle.targets: ["nsis"]`, `publisher` "Blinkwell", `shortDescription`, `longDescription`, `copyright`, NSIS `installMode: "currentUser"`), `README.md` (what it is, dev commands, build, data locations, privacy note).
- [ ] `pnpm tauri build` → produces `src-tauri/target/release/bundle/nsis/Blinkwell_0.1.0_x64-setup.exe`.
- [ ] Full suite: `cargo test --lib`, `pnpm test`, `pnpm check` all pass. Commit `chore: installer and README`.

## Done when

Every v1 item in spec §6.1 A–I works in the installed build; all suites pass; owner's manual checklist (overlay on all monitors, Alt+F4/Alt+Tab, Esc-hold, full-screen video, call, tray, autostart, blink cue click-through, warmth on/off/quit) is handed over.
