# Oasis

Screen breaks, focus sessions and daily wellness tools for Windows 11. Oasis sits in the tray and:

- **Breaks** – a 20-20-20 break every 20 minutes and a longer break every hour, shown as a calm full-screen overlay on every monitor. Postpone or skip (limited in a row), or hold Esc for an emergency exit. Breaks appear over full-screen apps by default. In Breaks, you can turn this off and separately pause during microphone use. For games with exclusive display control, use borderless mode. Pause from Overview for 15, 30, 60 or 120 minutes or until 6 AM. Adjust postponement length in Breaks.
- **Eye training** – short guided routines in long breaks, and a full session on demand (smooth pursuit, saccades, near–far focus, figure eight, slow blinks, palming), with a daily streak.
- **Reminders** – choose blink, water, posture, movement, breathing, training and check-in prompts. Preview each card, set its corner, duration and sound, and adjust quiet hours or spacing. Log a glass, snooze a prompt or start a break directly from a card.
- **Screen & light** – a warmer, dimmer screen in the evening, fading in and out over 30 minutes.
- **Workspace checkup** – a six-step setup check (distance, height, glare, room light, font size, airflow) and posture tips in breaks. Progress and items marked “Not yet” are saved locally. Select an item after fixing it to clear it from your list.
- **Eye health** – a 10-second daily check-in with a 7/30-day trend. Warning signs (sudden vision loss, flashes, a shower of floaters, eye pain, double vision) always show a "see a doctor now" message.
- **Eye score** – 60 % breaks taken · 20 % training today · 20 % how your eyes feel.

Oasis is a comfort and habit tool. It does not diagnose or treat anything; see an eye doctor for regular exams.

## Taking a break

- Use **Take break now** for a short break. The arrow beside it lets you start a long break using your configured duration. Both are also available in the tray.
- In **Appearance**, select your default guide and background. **Preview break** runs the short-break screen without changing your timer or recording history.
- On the primary display, switch between **Rest**, **Breathe** and **Blink** without changing the remaining time. The sound button toggles cues for this break. The moon switches to a dim background.
- During a long break, **Just rest** ends the exercises without ending the break or awarding training credit. Open the daily check-in when you want to use it.
- In the separate training window, pause, resume or start over. The session pauses automatically if a scheduled break begins. Session duration varies with difficulty.

## Daily tools

- **Focus & water** tracks a focus block and then a recovery period. Breaks, calls detected by the app and two minutes away suspend focus time. Scheduled eye breaks continue. Start the next block manually. Closing to the tray keeps the timer running. Quitting discards an unfinished block.
- Log one glass at a time or undo a glass. The daily goal is a personal counter. Optional reminders count active time outside focus and stop at the goal.
- In **Breaks**, set local work days and hours. Overnight shifts belong to their starting day. Matching start and end hours mean the whole selected day. Outside those hours scheduled breaks freeze. Windows microphone and presentation status are used for interruption detection, with no calendar access.
- Optional adaptation shortens the short-break interval for tired eyes or ratings 1–2, and shortens enabled blink intervals for dryness. Each change is five minutes with a five-minute floor and lasts only for that local day. Warning signs override adaptation.
- **Reports** shows seven days of active time, break completion, water and focus. Active time is an estimate from input recency while Oasis is running. It excludes breaks and idle periods after two minutes. Turn this counter off in Reports. Prior days without records cannot be reconstructed.
- **Appearance** offers Lake, Aurora and Rain, a minimal timer, themes, sound levels, [recorded chimes, waves and rain](static/audio/credits.txt), and WAV/MP3 chimes up to two seconds and 512 KB. WebView2 may require a click to enable sound. Relax and Stretch guides are available alongside Rest, Breathe and Blink. The movement prompts draw on [CCOHS workstation stretches](https://www.ccohs.ca/oshanswers/ergonomics/office/stretching.html).
- In the main window, Alt+1, Alt+2 and Alt+3 open Overview, Focus & water and Reports. Alt+W logs a glass.

## Privacy

Everything stays on this computer. There is no account, no network calls and no telemetry. You can export your history as CSV or delete it all from **General**.

Oasis keeps the original Blinkwell application identifier so existing settings and history stay available. Data lives in `%APPDATA%\com.blinkwell.app\`:

| File | What |
|---|---|
| `settings.json` | your settings |
| `history.db` | breaks, training sessions, check-ins and daily activity totals (SQLite) |

An imported chime is stored in local WebView2 storage. Selecting a preset or deleting all data removes that copy. CSV export includes activity totals, without the audio. No application names, keystrokes or screenshots are recorded.

## Develop

Needs Rust (stable), Node 20+ and pnpm.

```sh
pnpm install
pnpm tauri dev        # run the app with hot reload
pnpm test             # frontend unit tests (Vitest)
pnpm check            # Svelte/TypeScript checks
cd src-tauri && cargo test --lib   # Rust tests
```

Debug builds never register themselves to start with Windows.

## Build the installer

```sh
pnpm tauri build
```

Produces `src-tauri/target/release/bundle/nsis/Oasis_0.1.1_x64-setup.exe`, a per-user installer (no admin rights needed).

## Stack

Tauri 2 · Rust · SvelteKit (Svelte 5) · SQLite. The break engine is a pure, clock-injected state machine in `src-tauri/src/engine.rs`; Windows specifics (idle time, full-screen and microphone detection, gamma ramp, Night Light) live in `probe.rs` and `screen.rs`.
