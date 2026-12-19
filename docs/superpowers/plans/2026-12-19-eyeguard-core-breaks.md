# EyeGuard — Plan 1: Core app & breaks — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A working Windows tray app that runs the break schedule (short 20-20-20 breaks and long breaks) with a full-screen Calm Night overlay on every monitor, smart idle/full-screen/call handling, local history, and a main window with Overview, Breaks and General settings.

**Architecture:** Tauri 2 app. All decisions live in a pure, clock-injected Rust `Engine` (no OS calls, fully unit-tested). A 1-second runtime loop feeds it idle/suppression readings from a Windows probe, applies its events (open/close overlays, record history, toasts) and pushes a `Snapshot` to the Svelte frontend. Two Vite pages: `index.html` (main window) and `overlay.html` (one window per monitor).

**Tech Stack:** Rust 1.99 (stable), Tauri 2 (+ plugins: single-instance, autostart, notification), `rusqlite` (bundled), `chrono`, `serde`/`serde_json`, `windows` crate; Svelte 5 + TypeScript + Vite, Vitest; pnpm.

**Spec:** `docs/superpowers/specs/2026-12-19-eye-guard-design.md` (mockups in `docs/superpowers/specs/mockups/`)

**This is plan 1 of 4.** Later plans (written after this one ships): 2 — Eye training (exercises, long-break routine, 5-min session, progression, streak, reduce-motion); 3 — Comfort (blink reminders, screen warmth/dimming, Night Light notice); 4 — Workspace checkup, posture nudges, daily check-in & warning signs, full eye score, CSV export, reset all data, installer. In this plan the long break shows rest guidance only; plan 2 adds the training routine to it.

## Global Constraints

- Platform: Windows 11 first; works fully offline; **no network calls, no telemetry**. All data in the Tauri app-data / app-config folders.
- Language: Rust for all logic; the UI is Svelte + TypeScript.
- Visual style "Calm Night": bg `#0f172a`, deep bg `#0b1220`, cards/lines `#1e293b`, muted text `#94a3b8`, dim text `#64748b`, text `#e2e8f0`, accent `#2dd4bf`, accent-hi `#5eead4`, accent ink `#042f2e`, violet `#a78bfa`. Overlay background `radial-gradient(circle at 50% 40%, #134e4a, #020617 70%)`. Font: `'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif`.
- Defaults (spec §6.1A): short break every 20 min active use, 20 s long; long break every 60 min, 5 min long; postpone 5 min; dodge limit 2 (options 0–3); heads-up 30 s before; start with Windows on; sounds on.
- Idle rules: idle < 2 min changes nothing; idle ≥ 2 min = short break taken; idle ≥ long-break length = long break taken; lock/sleep = idle.
- Overlay: every monitor, always on top, retakes focus; **no low-level keyboard hook**; Alt+F4 must not close it; holding Esc 3 s always exits (recorded `emergency_exit`).
- Copy (exact): short break title "Look at something far away", subtitle "About 6 metres (20 feet) away — relax your focus"; long break title "Time for a longer break", subtitle "Stand up, stretch, and look out a window"; heads-up toast "Break in 30 seconds"; buttons "Postpone 5 min" (minutes from settings), "Skip"; Esc hint "Hold Esc for 3 s to exit".
- Footer on main window (exact): "EyeGuard gives general guidance and is not a medical device."
- Every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **PC sleeps or is locked for an hour** → on wake there is no burst of stale breaks; the gap counts as a long break taken and timers start fresh. (Task 3: `sleep_gap_counts_as_long_break`.)
2. **Corrupt or hand-edited settings file** (bad JSON, `shortIntervalMin: 0`) → app starts with defaults/clamped values, never panics, never fires a break every second; a corrupt file is kept as `settings.json.bak`. (Task 2: `corrupt_file_falls_back_and_backs_up`, `sanitize_clamps_out_of_range`.)
3. **A break comes due during a long call or full-screen game** → exactly one break appears after it ends, no stacked breaks, no repeated heads-up toasts. (Task 4: `held_break_shows_once_after_suppression`, `no_heads_up_while_suppressed`.)
4. **Settings changed mid-cycle or mid-break** (e.g. interval lowered below time already accrued) → the running break is unaffected and the next break comes due promptly, no panic/underflow. (Task 4: `config_change_during_break_keeps_current_break`, `lowering_interval_below_accrued_makes_break_due`.)
5. **User tries to get rid of the overlay** with Alt+F4, Alt+Tab or clicking another monitor → overlay stays/returns on top; Esc-hold still exits. (Task 8 manual checklist.)

---

### Task 1: Repository and Tauri scaffold

**Files:**
- Create: `.gitignore`, whole Tauri + Svelte scaffold at repo root (`package.json`, `src/`, `src-tauri/`, `index.html`, `vite.config.ts`, …)
- Create: `overlay.html`, `src/main/main.ts`, `src/main/App.svelte`, `src/overlay/main.ts`, `src/overlay/Overlay.svelte`, `src/lib/theme.css`
- Modify: `vite.config.ts` (multi-page), `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`

**Interfaces:**
- Produces: Vite inputs `index.html` → `src/main/main.ts`, `overlay.html` → `src/overlay/main.ts`; CSS variables in `src/lib/theme.css`: `--bg --bg-deep --card --line --muted --dim --text --accent --accent-hi --accent-ink --violet --overlay-bg --font`; Tauri identifier `com.eyeguard.app`, product name `EyeGuard`; main window label `main`.

- [ ] **Step 1: Init git** — in `D:\_SmartLife\systems\Helpers\tt`: `git init -b main`. `.gitignore`: `node_modules/`, `dist/`, `src-tauri/target/`, `.superpowers/`, `*.log`.
- [ ] **Step 2: Scaffold** — `pnpm create tauri-app@latest --template svelte-ts --manager pnpm --identifier com.eyeguard.app --yes` targeting the repo root. If it refuses a non-empty folder, scaffold into `eyeguard-tmp/`, move everything up to the root, delete `eyeguard-tmp/`. Keep the existing `docs/`. Set `productName` "EyeGuard", main window title "EyeGuard", size 900×620, min 760×520, `"visible": false` (shown from Rust in Task 9).
- [ ] **Step 3: Multi-page + Vitest** — `pnpm add -D vitest`; add `"test": "vitest run"` script. In `vite.config.ts` set `build.rollupOptions.input = { main: 'index.html', overlay: 'overlay.html' }`. Create `overlay.html` mounting `src/overlay/main.ts`; move the scaffold's entry to `src/main/main.ts`. Both entries import `src/lib/theme.css`. `App.svelte` and `Overlay.svelte` render a placeholder heading for now.
- [ ] **Step 4: Rust deps** — in `src-tauri/Cargo.toml` add: `tauri` with feature `tray-icon`; `tauri-plugin-single-instance`, `tauri-plugin-autostart`, `tauri-plugin-notification`; `serde` (derive), `serde_json`, `chrono`, `rusqlite` (feature `bundled`), `anyhow`; `[target.'cfg(windows)'.dependencies] windows` with features `Win32_Foundation`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_System_SystemInformation`, `Win32_UI_Shell`, `Win32_System_Registry`; dev-dep `tempfile`. Register the three plugins in `lib.rs` (autostart with arg `--minimized`).
- [ ] **Step 5: Verify** — `pnpm install`, `pnpm test` (passes with "no test files" allowed: add `--passWithNoTests`), `cd src-tauri && cargo test` → PASS, `pnpm tauri dev` builds without errors (window is hidden for now; that's expected).
- [ ] **Step 6: Commit** — `git add -A && git commit -m "chore: scaffold EyeGuard (Tauri 2 + Svelte)"` (include spec, mockups and this plan).

---

### Task 2: Settings (load, sanitize, save)

**Files:**
- Create: `src-tauri/src/settings.rs` (tests in-module, `#[cfg(test)] mod tests`)
- Modify: `src-tauri/src/lib.rs` (`mod settings;`)

**Interfaces:**
- Produces:
  - `#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] #[serde(rename_all = "camelCase", default)] pub struct Settings { short_interval_min: u32, short_duration_sec: u32, long_interval_min: u32, long_duration_min: u32, postpone_limit: u8, postpone_minutes: u32, pause_when_away: bool, respect_fullscreen: bool, heads_up: bool, sounds: bool, start_with_windows: bool }` (all fields `pub`), `impl Default` with the Global Constraints defaults (`pause_when_away`, `respect_fullscreen` = true).
  - `impl Settings { pub fn sanitized(self) -> Settings }`
  - `pub fn load(path: &Path) -> Settings`
  - `pub fn save(path: &Path, s: &Settings) -> anyhow::Result<()>`

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn defaults_match_spec() {
    let s = Settings::default();
    assert_eq!((s.short_interval_min, s.short_duration_sec, s.long_interval_min, s.long_duration_min), (20, 20, 60, 5));
    assert_eq!((s.postpone_limit, s.postpone_minutes), (2, 5));
    assert!(s.pause_when_away && s.respect_fullscreen && s.heads_up && s.sounds && s.start_with_windows);
}
#[test] fn sanitize_clamps_out_of_range() {
    let s = Settings { short_interval_min: 0, short_duration_sec: 999, long_interval_min: 1000,
                       long_duration_min: 0, postpone_limit: 9, postpone_minutes: 0, ..Default::default() }.sanitized();
    assert_eq!((s.short_interval_min, s.short_duration_sec, s.long_interval_min, s.long_duration_min), (5, 60, 180, 1));
    assert_eq!((s.postpone_limit, s.postpone_minutes), (3, 1));
}
#[test] fn sanitize_keeps_long_interval_above_short() {
    let s = Settings { short_interval_min: 60, long_interval_min: 30, ..Default::default() }.sanitized();
    assert!(s.long_interval_min > s.short_interval_min);
}
#[test] fn missing_file_gives_defaults() { /* load(tmp/"nope.json") == Settings::default() */ }
#[test] fn partial_file_fills_defaults() { /* file `{"shortIntervalMin": 25}` → 25, everything else default */ }
#[test] fn corrupt_file_falls_back_and_backs_up() {
    // write "{not json" to settings.json; load → Settings::default(); settings.json.bak exists with "{not json"
}
#[test] fn save_then_load_roundtrips() { /* custom values survive save/load */ }
```

- [ ] **Step 2: Run** `cargo test settings` → FAIL (module missing).
- [ ] **Step 3: Implement** — clamp ranges: short interval 5–60 min, short duration 10–60 s, long interval 30–180 min, long duration 1–15 min, postpone limit 0–3, postpone minutes 1–15; if `long_interval_min <= short_interval_min` set it to `short_interval_min + 10` (then clamp to 180; if short is 60 set short to 50). `load` always returns `sanitized()`. On parse error rename the file to `settings.json.bak` (overwrite) and return defaults. `save` writes pretty JSON via a temp file + rename, creating parent dirs.
- [ ] **Step 4: Run** `cargo test settings` → PASS.
- [ ] **Step 5: Commit** — `feat: settings load/sanitize/save`.

---

### Task 3: Break engine — timing, idle, completion

**Files:**
- Create: `src-tauri/src/engine.rs` (tests in-module)
- Modify: `src-tauri/src/lib.rs` (`mod engine;`)

**Interfaces:**
- Consumes: `Settings` (Task 2).
- Produces (all `pub`, times are unix seconds `u64`):
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)] #[serde(rename_all = "lowercase")] enum BreakKind { Short, Long }`
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)] #[serde(rename_all = "snake_case")] enum Outcome { Taken, Postponed, Skipped, EmergencyExit }`
  - `#[derive(Clone, Debug, PartialEq)] struct EngineConfig { short_interval: u64, short_duration: u64, long_interval: u64, long_duration: u64, postpone_limit: u8, postpone_secs: u64, idle_counts_as_break: bool, respect_suppression: bool, heads_up_secs: u64 }` + `impl From<&Settings> for EngineConfig` (minutes→seconds, `heads_up_secs` = 30 if `heads_up` else 0).
  - `#[derive(Clone, Debug, PartialEq)] enum EngineEvent { HeadsUp(BreakKind), BreakStarted { kind: BreakKind, ends_at: u64 }, BreakEnded { kind: BreakKind, outcome: Outcome }, IdleBreak(BreakKind) }`
  - `struct Engine` with `fn new(cfg: EngineConfig, now: u64) -> Engine`, `fn tick(&mut self, now: u64, idle_secs: u64, suppressed: bool) -> Vec<EngineEvent>`, `fn set_config(&mut self, cfg: EngineConfig)`.
  - consts `IDLE_SHORT_SECS: u64 = 120`, `GAP_SECS: u64 = 5`, `LONG_MERGE_SECS: u64 = 300`.

Rules (the part signatures don't determine):
- Each tick: `gap = now - last_tick`. Effective idle `eff = if gap > GAP_SECS { max(idle_secs, gap) } else if cfg.idle_counts_as_break { idle_secs } else { 0 }` (a sleep/lock gap always counts as away, even when "pause when away" is off).
- While not breaking: if `eff < IDLE_SHORT_SECS`, add `gap` to both `short_active` and `long_active`. Otherwise add nothing; credit once per idle stretch: when `eff >= long_duration` → reset both counters, emit `IdleBreak(Long)` (no separate Short); else when `eff >= IDLE_SHORT_SECS` → reset `short_active`, emit `IdleBreak(Short)`. An idle credit resets the dodge count and the heads-up flag. Remember what was credited so a continuing idle stretch doesn't re-emit; clear it when `eff < IDLE_SHORT_SECS`.
- Due: long when `long_active >= long_interval`; short when `short_active >= short_interval` — but if long would be due within `LONG_MERGE_SECS` (`long_interval - long_active <= 300`), start the long break instead.
- Starting a break emits `BreakStarted { kind, ends_at: now + duration }`; no accrual while breaking; idle is ignored while breaking. When `now >= ends_at`: emit `BreakEnded { kind, outcome: Taken }`, reset `short_active` (and `long_active` for Long), dodges = 0, heads-up flag cleared.
- Heads-up: when not suppressed, `heads_up_secs > 0`, and seconds to the next due break `<= heads_up_secs`, emit `HeadsUp(kind)` once per cycle.
- `set_config` while breaking keeps the current break's `ends_at`; counters are kept (saturating maths everywhere).

Test helpers (in the test module): `fn cfg() -> EngineConfig` (= `From<&Settings::default()>`), `fn run(e: &mut Engine, t: &mut u64, secs: u64, idle: u64) -> Vec<EngineEvent>` ticks once per second with constant `idle`, `fn run_idle(e, t, secs)` ticks once per second with idle growing 1,2,3… (simulates walking away).

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn short_break_starts_after_20_active_minutes() {
    // t=0; run 1199 s → no BreakStarted; run 1 s → BreakStarted{Short, ends_at: t+20}
}
#[test] fn heads_up_once_30s_before() {
    // run 1169 s → no HeadsUp; run 1 s → exactly one HeadsUp(Short); run 29 s → no more HeadsUp
}
#[test] fn short_break_completes_after_20s() {
    // trigger short break, run 20 s → contains BreakEnded{Short, Taken}; next break due again after 1200 s
}
#[test] fn third_break_is_long() {
    // default cfg, take breaks as they come: kinds sequence == [Short, Short, Long]
}
#[test] fn long_replaces_short_when_within_5_min() {
    // cfg long_interval = 1200+240 (long due 4 min after short) → first break is Long
}
#[test] fn idle_under_2_min_keeps_counting() {
    // run 1000 s active, run_idle 90 s, run active → BreakStarted still at t=1200
}
#[test] fn idle_2_min_counts_as_short_break() {
    // run 600 s, run_idle 120 s → exactly one IdleBreak(Short); short timer restarted (next short 1200 active-s later), long_active unchanged
}
#[test] fn idle_5_min_counts_as_long_break() {
    // run_idle 300 s → events contain IdleBreak(Short) at 120 s then IdleBreak(Long) at 300 s; both timers reset
}
#[test] fn idle_ignored_when_pause_when_away_off() {
    // cfg.idle_counts_as_break = false; run 1080 s, run_idle 120 s → BreakStarted{Short} at t=1200, no IdleBreak
}
#[test] fn sleep_gap_counts_as_long_break() {
    // run 1000 s; single tick at t+3600 with idle_secs=0 → [IdleBreak(Long)] only, no BreakStarted
}
```

- [ ] **Step 2: Run** `cargo test engine` → FAIL.
- [ ] **Step 3: Implement** `Engine` per the rules above.
- [ ] **Step 4: Run** `cargo test engine` → PASS.
- [ ] **Step 5: Commit** — `feat: break engine timing and idle rules`.

---

### Task 4: Break engine — dodges, suppression, pause, snapshot

**Files:**
- Modify: `src-tauri/src/engine.rs` (+ tests)

**Interfaces:**
- Consumes: Task 3 types.
- Produces:
  - `#[derive(Debug, PartialEq)] pub enum EngineError { NotBreaking, DodgeLimitReached, Breaking }`
  - `impl Engine { pub fn postpone(&mut self, now: u64) -> Result<Vec<EngineEvent>, EngineError>; pub fn skip(&mut self, now: u64) -> Result<Vec<EngineEvent>, EngineError>; pub fn emergency_exit(&mut self, now: u64) -> Result<Vec<EngineEvent>, EngineError>; pub fn take_break_now(&mut self, now: u64) -> Result<Vec<EngineEvent>, EngineError>; pub fn pause_until(&mut self, until: u64) -> Result<(), EngineError>; pub fn resume(&mut self); pub fn snapshot(&self, now: u64) -> Snapshot }`
  - `#[derive(Clone, Copy, Debug, PartialEq, Serialize)] #[serde(rename_all = "lowercase")] pub enum Phase { Running, Paused, Held, Breaking }`
  - `#[derive(Clone, Debug, PartialEq, Serialize)] #[serde(rename_all = "camelCase")] pub struct Snapshot { phase: Phase, next_kind: BreakKind, secs_to_next: u64, next_interval: u64, break_kind: Option<BreakKind>, break_secs_left: Option<u64>, break_total: Option<u64>, can_dodge: bool, postpone_minutes: u64, paused_until: Option<u64> }` (fields `pub`)

Rules:
- A **dodge** = postpone, skip or emergency exit; `can_dodge = dodges < postpone_limit`. Postpone/skip return `DodgeLimitReached` when `!can_dodge`, `NotBreaking` when no break. Emergency exit is allowed regardless of the limit (only `NotBreaking` can fail) and still increments dodges.
- Postpone: end break with `BreakEnded{kind, Postponed}`; set that kind's counter to `interval - postpone_secs` (long: `long_active`; short: `short_active`) so it returns after 5 more active minutes.
- Skip / emergency exit: `BreakEnded{kind, Skipped | EmergencyExit}`; reset counters as if taken (so the next one comes after a full interval) — but dodges increment and are **not** reset.
- Suppression: if `respect_suppression && suppressed` when a break comes due, enter `Held` (no `BreakStarted`, no heads-up); the first tick with `suppressed == false` starts it. Accrual continues while held; only one break is pending. An idle credit while held clears the held break.
- Pause: `pause_until` returns `Breaking` during a break; while paused no accrual, no events; `tick` with `now >= until` resumes automatically; `resume()` resumes immediately. `secs_to_next` is frozen while paused.
- `take_break_now`: starts a Short break immediately (`Breaking` error if one is showing).

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn postpone_brings_break_back_after_5_active_min() {
    // start short break, postpone(t) → [BreakEnded{Short, Postponed}]; run 299 s → none; run 1 s → BreakStarted{Short}
}
#[test] fn dodge_limit_hides_postpone_and_skip() {
    // postpone, (break returns) postpone → snapshot().can_dodge == false while third break shows;
    // postpone() == Err(DodgeLimitReached); skip() == Err(DodgeLimitReached)
}
#[test] fn skip_counts_as_dodge() {
    // skip, then break returns: postpone ok; next time postpone == Err(DodgeLimitReached)
}
#[test] fn emergency_exit_always_allowed_and_counts() {
    // limit reached; emergency_exit(t) == Ok([BreakEnded{_, EmergencyExit}]); next break: can_dodge == false
}
#[test] fn limit_zero_means_no_dodges() {
    // cfg.postpone_limit = 0 → first break: can_dodge == false; postpone() == Err(DodgeLimitReached)
}
#[test] fn full_break_resets_dodges() {
    // postpone twice, take the third break fully → next break can_dodge == true
}
#[test] fn dodge_without_break_errors() { /* postpone(t) == Err(NotBreaking) */ }
#[test] fn held_break_shows_once_after_suppression() {
    // run 1200 s with suppressed=true → no BreakStarted, snapshot.phase == Held; run 600 s more suppressed → still none;
    // one tick suppressed=false → exactly one BreakStarted
}
#[test] fn no_heads_up_while_suppressed() { /* suppressed through the 30-s window → no HeadsUp */ }
#[test] fn suppression_ignored_when_setting_off() { /* cfg.respect_suppression=false → BreakStarted at 1200 despite suppressed */ }
#[test] fn pause_stops_breaks_and_auto_resumes() {
    // run 600; pause_until(t+3600); run 3599 → no events, secs_to_next unchanged; run 2 → phase Running; break 600 s later
}
#[test] fn pause_during_break_errors() { /* pause_until(..) == Err(Breaking) */ }
#[test] fn take_break_now_starts_short() { /* take_break_now(t) == Ok([BreakStarted{Short, ends_at: t+20}]) */ }
#[test] fn config_change_during_break_keeps_current_break() {
    // break showing, set_config(short_duration=60) → break still ends at original ends_at
}
#[test] fn lowering_interval_below_accrued_makes_break_due() {
    // run 900; set_config(short_interval=600) → next tick BreakStarted{Short}
}
#[test] fn snapshot_while_running() {
    // after 200 s: phase Running, next_kind Short, secs_to_next 1000, next_interval 1200, break_kind None, can_dodge true, postpone_minutes 5
}
```

- [ ] **Step 2: Run** `cargo test engine` → new tests FAIL.
- [ ] **Step 3: Implement** the methods and `snapshot` per the rules (`secs_to_next`/`next_kind` follow the same long-merge rule as Task 3; `next_interval` is that kind's interval).
- [ ] **Step 4: Run** `cargo test engine` → all PASS.
- [ ] **Step 5: Commit** — `feat: engine dodges, suppression, pause and snapshot`.

---

### Task 5: History store and today's stats

**Files:**
- Create: `src-tauri/src/history.rs` (tests in-module)
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `BreakKind`, `Outcome` (Task 3).
- Produces:
  - `pub struct History` with `pub fn open(path: &Path) -> anyhow::Result<History>`, `pub fn open_in_memory() -> anyhow::Result<History>`, `pub fn record(&self, at: i64, kind: BreakKind, outcome: Outcome) -> anyhow::Result<()>`, `pub fn summary(&self, from: i64, to: i64) -> anyhow::Result<DaySummary>`
  - `#[derive(Clone, Debug, Default, PartialEq, Serialize)] #[serde(rename_all = "camelCase")] pub struct DaySummary { taken: u32, postponed: u32, skipped: u32, emergency_exits: u32 }` (fields `pub`)
  - `pub fn eye_score(s: &DaySummary) -> u8`
  - `pub fn local_day_bounds(now: i64) -> (i64, i64)` (local midnight to next local midnight, via `chrono::Local`)

Table: `breaks(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, kind TEXT NOT NULL, outcome TEXT NOT NULL)`, index on `at`; `kind` ∈ `short|long`, `outcome` ∈ `taken|postponed|skipped|emergency_exit`. Created on open (`CREATE TABLE IF NOT EXISTS`).

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn summary_counts_outcomes_in_range() {
    // record taken×3, postponed×1, skipped×1, emergency_exit×1 inside [100,200), taken×1 at 250
    // summary(100,200) == DaySummary{taken:3, postponed:1, skipped:1, emergency_exits:1}
}
#[test] fn eye_score_is_share_of_breaks_taken() {
    // {taken:9, skipped:1, emergency_exits:0, postponed:4} → 90; all zero → 100; {taken:0, skipped:2} → 0
}
#[test] fn file_db_persists() { /* open(tmp), record, drop, reopen → summary sees it */ }
#[test] fn day_bounds_span_24h_and_contain_now() { /* from <= now < to, to - from in 82800..=90000 (DST) */ }
```

- [ ] **Step 2: Run** `cargo test history` → FAIL.
- [ ] **Step 3: Implement.** `eye_score` = `round(100 * taken / (taken + skipped + emergency_exits))`, 100 when the denominator is 0 (postpones are not final outcomes). Plan 4 replaces this formula.
- [ ] **Step 4: Run** `cargo test history` → PASS.
- [ ] **Step 5: Commit** — `feat: local break history and eye score`.

---

### Task 6: Windows system probe

**Files:**
- Create: `src-tauri/src/probe.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Produces: `pub trait SystemProbe: Send + Sync { fn idle_secs(&self) -> u64; fn suppressed(&self) -> bool; }`, `pub struct WindowsProbe;` implementing it (on non-Windows a stub returning `0` / `false`).

Approach: `idle_secs` from `GetLastInputInfo` vs `GetTickCount64` (handle 32-bit tick wrap with `wrapping_sub`). `suppressed` = full-screen/presentation **or** microphone in use. Full-screen via `SHQueryUserNotificationState` → true for `QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN`, `QUNS_PRESENTATION_MODE`. Mic in use: under `HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone` (and its `NonPackaged` subkey), any app subkey whose `LastUsedTimeStop` QWORD is `0` and `LastUsedTimeStart` is non-zero. Any API failure → treat as `false` / `0`, never panic. (Spec §8 allows this fallback; if mic detection turns out unreliable on the dev machine, leave it in and note it in the commit message.)

- [ ] **Step 1: Write the smoke test**

```rust
#[cfg(windows)] #[test] fn probe_reads_without_panicking() {
    let p = WindowsProbe; let idle = p.idle_secs(); let _ = p.suppressed();
    assert!(idle < 60 * 60 * 24 * 365);
}
```

- [ ] **Step 2: Run** `cargo test probe` → FAIL (missing).
- [ ] **Step 3: Implement** as above.
- [ ] **Step 4: Run** `cargo test probe` → PASS. Manual: temporarily log `suppressed()` each second in a debug build; start a full-screen video and a voice call (e.g. Windows Voice Recorder) → prints `true`.
- [ ] **Step 5: Commit** — `feat: Windows idle, full-screen and mic-in-use probe`.

---

### Task 7: App state, runtime loop and commands

**Files:**
- Create: `src-tauri/src/state.rs`, `src-tauri/src/runtime.rs`, `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`
- Create: `src/lib/types.ts`, `src/lib/api.ts`

**Interfaces:**
- Consumes: Tasks 2–6.
- Produces (Rust):
  - `pub struct AppState { pub engine: Mutex<Engine>, pub settings: Mutex<Settings>, pub history: Mutex<History>, pub settings_path: PathBuf, pub probe: Box<dyn SystemProbe> }`, managed via `app.manage(Arc<AppState>)`.
  - `pub fn runtime::spawn(app: AppHandle)` — thread, 1 s loop.
  - `pub fn runtime::apply_events(app: &AppHandle, events: Vec<EngineEvent>)` — the single place events take effect.
  - `pub const SNAPSHOT_EVENT: &str = "eyeguard://snapshot"`.
  - Commands (all `#[tauri::command]`, errors as `String`): `get_snapshot() -> Snapshot`, `get_settings() -> Settings`, `save_settings(settings: Settings) -> Settings`, `postpone() -> Result<(), String>`, `skip() -> Result<(), String>`, `emergency_exit() -> Result<(), String>`, `take_break_now() -> Result<(), String>`, `pause(minutes: Option<u32>) -> Result<(), String>`, `resume()`, `get_today() -> TodayStats`.
  - `#[derive(Serialize)] #[serde(rename_all = "camelCase")] pub struct TodayStats { pub summary: DaySummary, pub eye_score: u8 }`
- Produces (TS, `src/lib/types.ts`): `Snapshot`, `Settings`, `DaySummary`, `TodayStats`, `BreakKind = 'short' | 'long'`, `Phase = 'running' | 'paused' | 'held' | 'breaking'` mirroring the camelCase Rust fields exactly.
- Produces (TS, `src/lib/api.ts`): one async wrapper per command with the same name in camelCase (`getSnapshot`, `saveSettings`, `pause(minutes?: number)`, …) and `onSnapshot(cb: (s: Snapshot) => void): Promise<() => void>`.

Behaviour:
- Setup: app-config dir → `settings.json`; app-data dir → `history.db`. If the DB can't be opened, log and fall back to `open_in_memory()` (app must still run).
- Loop: each second take `now`, `probe.idle_secs()`, `probe.suppressed()`, call `engine.tick`, `apply_events`, emit `SNAPSHOT_EVENT` with `engine.snapshot(now)` to all windows, call `tray::update` (Task 9 — leave a no-op stub until then). Never hold two locks across an `emit`.
- `apply_events`: `BreakStarted` → `overlay::open_all` (Task 8 — stub until then); `BreakEnded` → `overlay::close_all` + `history.record(now, kind, outcome)`; `IdleBreak(kind)` → `history.record(now, kind, Taken)`; `HeadsUp` → notification "Break in 30 seconds" if `settings.heads_up`. Commands that return events pass them to `apply_events` and emit a fresh snapshot immediately.
- `save_settings`: sanitize, save, `engine.set_config(EngineConfig::from(&s))`, enable/disable autostart to match `start_with_windows`, return the sanitized value.
- `pause(None)` = until the next local 06:00 after now.
- `get_today` uses `local_day_bounds` + `eye_score`.

- [ ] **Step 1: Write a failing test** for the one piece of pure logic here, in `runtime.rs`:

```rust
#[test] fn pause_until_tomorrow_is_next_6am() {
    // next_six_am(local 2026-12-19 23:00) == local 2026-12-20 06:00; next_six_am(local 05:00) == same day 06:00
}
```
  with `pub fn next_six_am(now: chrono::DateTime<chrono::Local>) -> chrono::DateTime<chrono::Local>`.
- [ ] **Step 2: Run** `cargo test runtime` → FAIL.
- [ ] **Step 3: Implement** state, loop, `apply_events`, commands, register commands in `lib.rs`; write `types.ts` and `api.ts`.
- [ ] **Step 4: Verify** — `cargo test` → all PASS; `pnpm tauri dev` builds. Temporary check: from the devtools console of the (temporarily shown) main window, `await window.__TAURI__.core.invoke('get_snapshot')` returns a snapshot whose `secsToNext` counts down each second. Remove any temporary code.
- [ ] **Step 5: Commit** — `feat: runtime loop, app state and commands`.

---

### Task 8: Break overlay (windows + UI)

**Files:**
- Create: `src-tauri/src/overlay.rs`
- Modify: `src/overlay/Overlay.svelte`, `src/overlay/main.ts`
- Create: `src/lib/format.ts`, `src/lib/holdKey.ts`, `src/lib/chime.ts`, tests `src/lib/format.test.ts`, `src/lib/holdKey.test.ts`

**Interfaces:**
- Consumes: `SNAPSHOT_EVENT`, `Snapshot`, commands `postpone`/`skip`/`emergency_exit` (Task 7).
- Produces: `pub fn overlay::open_all(app: &AppHandle)`, `pub fn overlay::close_all(app: &AppHandle)`; TS `formatClock(secs: number): string` (`"06:12"`, `"1:00:00"` for ≥ 1 h), `createHold(ms: number, onFire: () => void): { press(): void; release(): void }`, `playChime(kind: 'start' | 'end'): void`.

Behaviour:
- `open_all`: one window per monitor (`app.available_monitors()`), label `overlay-{index}`, URL `overlay.html`, positioned/sized to the monitor (convert physical → logical with each monitor's scale factor), `decorations(false)`, `always_on_top(true)`, `skip_taskbar(true)`, `resizable(false)`, `focused(true)` for the primary monitor's window. No-op if overlays are already open.
- Focus retake: on `WindowEvent::Focused(false)` while the engine is `Breaking`, call `set_always_on_top(true)` and `set_focus()` on that window.
- Alt+F4: on `CloseRequested` call `api.prevent_close()`. `close_all` uses `destroy()` (not `close()`).
- UI (Calm Night, centred, matching mockup card A bottom): glowing teal dot, title + subtitle per Global Constraints copy, big countdown `formatClock(breakSecsLeft)`, progress bar `1 - left/total`, buttons "Postpone N min" / "Skip" shown only when `canDodge`, small dim hint "Hold Esc for 3 s to exit" always. Fade in 400 ms. If `settings.sounds`, `playChime('start')` on mount and `'end'` when the countdown hits 0 (Web Audio, soft sine ~660 Hz, 300 ms, gentle envelope — no audio files).
- Esc: `keydown` Escape → `hold.press()` (ignore key repeat), `keyup` → `hold.release()`; `createHold(3000, () => emergencyExit())`. Show a thin ring filling while held.

- [ ] **Step 1: Write failing tests**

```ts
// format.test.ts
expect(formatClock(0)).toBe('00:00'); expect(formatClock(20)).toBe('00:20');
expect(formatClock(372)).toBe('06:12'); expect(formatClock(3600)).toBe('1:00:00');
// holdKey.test.ts (vi.useFakeTimers)
// press, advance 2999 → not fired; advance 1 → fired once
// press, advance 2000, release, advance 5000 → not fired
// press, press again (repeat) at 1000, advance 2000 → fired once (repeat doesn't restart)
```

- [ ] **Step 2: Run** `pnpm test` → FAIL.
- [ ] **Step 3: Implement** `format.ts`, `holdKey.ts`, `chime.ts`, `overlay.rs`, `Overlay.svelte`; replace the Task 7 overlay stubs.
- [ ] **Step 4: Verify** — `pnpm test` → PASS; `cargo test` → PASS. Manual with dev settings (`settings.json`: `shortIntervalMin` 5 — the minimum; or call `take_break_now` from the console):
  - overlay covers **every** monitor fully, including one with different scaling;
  - countdown runs, bar fills, break closes by itself after 20 s;
  - Postpone / Skip work; after two dodges in a row both buttons are gone;
  - Alt+F4 does nothing; Alt+Tab or clicking the other monitor → overlay comes back on top;
  - holding Esc 3 s closes it; releasing at 2 s doesn't;
  - with a full-screen video playing, the break waits and appears once you exit full screen.
- [ ] **Step 5: Commit** — `feat: full-screen break overlay on all monitors`.

---

### Task 9: Tray, single instance, autostart, window lifecycle

**Files:**
- Create: `src-tauri/src/tray.rs`, `src-tauri/icons/tray-paused.png`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: commands' underlying functions (call engine + `apply_events` directly, not via IPC), `Snapshot`.
- Produces: `pub fn tray::build(app: &AppHandle) -> tauri::Result<()>`, `pub fn tray::update(app: &AppHandle, snap: &Snapshot)`; `pub fn show_main(app: &AppHandle)` in `lib.rs`.

Behaviour:
- Menu ids/labels: `status` (disabled; "Next break in N min" / "Paused until HH:MM" / "Break in progress" / "Waiting for your call/full screen to end"), separator, `break_now` "Take break now", submenu "Pause" with `pause_30` "30 minutes", `pause_60` "1 hour", `pause_tomorrow` "Until tomorrow", `resume` "Resume" (enabled only when paused), separator, `open` "Open EyeGuard", `quit` "Quit". Left-click on the icon = `open`.
- `update` changes the status label and tooltip only when the text changes (avoid rebuilding the menu every second), and swaps the icon to `tray-paused.png` (greyscale copy of the app icon) when paused.
- Single instance: second launch → `show_main`.
- Startup: show the main window unless launched with `--minimized` (autostart). On first run (no `settings.json` yet) always show it. Apply `start_with_windows` to autostart on launch.
- Main window `CloseRequested` → `prevent_close()` + `hide()`. Only "Quit" exits.

- [ ] **Step 1: Verify manually** (UI glue, no unit test): `pnpm tauri dev` →
  - tray icon appears; status counts down each minute;
  - Pause ▸ 30 minutes → icon turns grey, status "Paused until …", Resume works;
  - Take break now → overlay;
  - closing the window keeps the app in the tray; Open brings it back; launching the exe a second time focuses the existing window;
  - `pnpm tauri build`, install, enable start with Windows, sign out/in → app starts hidden in the tray.
- [ ] **Step 2: Commit** — `feat: tray menu, single instance and autostart`.

---

### Task 10: Main window — Overview and settings (Breaks, General)

**Files:**
- Modify: `src/main/App.svelte`
- Create: `src/main/Sidebar.svelte`, `src/main/pages/Overview.svelte`, `src/main/pages/Breaks.svelte`, `src/main/pages/General.svelte`, `src/lib/components/{Ring,Card,Slider,Toggle,Segmented}.svelte`, `src/lib/debounce.ts`, `src/lib/debounce.test.ts`

**Interfaces:**
- Consumes: `api.ts`, `types.ts`, `formatClock` (Tasks 7–8).
- Produces: `debounce<T extends unknown[]>(fn: (...a: T) => void, ms: number): (...a: T) => void`; components with props — `Ring { progress: number; label: string; sub: string }`, `Slider { value: number; min: number; max: number; step: number; unit: string; onchange }`, `Toggle { checked: boolean; onchange }`, `Segmented { options: {label: string; value: T}[]; value: T; onchange }`, `Card { label: string }` (slot). Plans 2–4 reuse these and add sidebar sections.

Layout (match `mockups/settings-layout.html` option 1 and `mockups/visual-style.html` card A):
- Sidebar (150 px, `--bg-deep`): 👁 EyeGuard header; items **Overview**, **Breaks**, **General** only (later plans add Eye training, Dry eye, Screen & light, Workspace, Eye health, Appearance). Active item teal on `#134e4a55`.
- **Overview**: `Ring` (progress = `1 - secsToNext/nextInterval`, label `formatClock(secsToNext)`, sub "next break" / "next long break" / "paused" / "on break"); stat cards "Breaks today" `taken / (taken+skipped+emergencyExits)` in teal and "Eye score" in violet (refresh `getToday()` on mount and after each `BreakEnded`, i.e. when the snapshot phase leaves `breaking`); buttons "Take break now" (teal, primary) and "Pause 1h". Footer copy from Global Constraints.
- **Breaks**: cards "Short break · 20-20-20" (Every 5–60 min step 5; Lasts 10–60 s step 5), "Long break" (Every 30–180 min step 10; Lasts 1–15 min step 1), "Overlay" (Postpones allowed in a row: Segmented 0/1/2/3; Toggle "Pause when I'm away" with sub "2 min away counts as a break"; Toggle "Don't interrupt full-screen apps & calls"; Toggle "Heads-up 30 s before a break").
- **General**: Toggle "Start with Windows"; Toggle "Sounds"; text "Version x.y.z".
- Every change: update local state immediately, `debounce(saveSettings, 300)`, then replace local state with the sanitized value returned.

- [ ] **Step 1: Write failing test**

```ts
// debounce.test.ts (fake timers): three calls within 300 ms → fn called once with the last args, 300 ms after the last call
```

- [ ] **Step 2: Run** `pnpm test` → FAIL.
- [ ] **Step 3: Implement** `debounce.ts`, components, pages, sidebar.
- [ ] **Step 4: Verify** — `pnpm test` PASS; `pnpm tauri dev`: Overview ring counts down live; change "Every" to 5 min → ring and tray update within a second, value survives an app restart; set Postpones to 0 → next break has no buttons; take and skip a few breaks → "Breaks today" and eye score update; the look matches the mockups (dark navy, teal glow, slate cards, uppercase card labels).
- [ ] **Step 5: Commit** — `feat: overview and break settings UI`.

---

## Done when

- `cargo test` and `pnpm test` pass.
- Installed build runs from the tray all day: breaks arrive on schedule, idle/sleep count as breaks, calls and full-screen apps are respected, the overlay covers all monitors and can't be dismissed except by its buttons (within the limit) or Esc-hold, history and Overview stats are correct.
