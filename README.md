# Blinkwell

Eye care for long screen days, for Windows 11. Blinkwell sits in the tray and:

- **Breaks** – a 20-20-20 break every 20 minutes and a longer break every hour, shown as a calm full-screen overlay on every monitor. Postpone or skip (limited in a row), or hold Esc for an emergency exit. Breaks wait while you're in a full-screen app or on a call, and time away from the keyboard counts as a break. Pause from Overview for 15, 30, 60 or 120 minutes or until 6 AM. Adjust postponement length in Breaks.
- **Eye training** – short guided routines in long breaks, and a full session on demand (smooth pursuit, saccades, near–far focus, figure eight, slow blinks, palming), with a daily streak.
- **Blink reminders** – a soft cue in the corner that never takes focus and lets clicks pass through.
- **Screen & light** – a warmer, dimmer screen in the evening, fading in and out over 30 minutes.
- **Workspace checkup** – a six-step setup check (distance, height, glare, room light, font size, airflow) and posture tips in breaks. Progress and items marked “Not yet” are saved locally. Select an item after fixing it to clear it from your list.
- **Eye health** – a 10-second daily check-in with a 7/30-day trend. Warning signs (sudden vision loss, flashes, a shower of floaters, eye pain, double vision) always show a "see a doctor now" message.
- **Eye score** – 60 % breaks taken · 20 % training today · 20 % how your eyes feel.

Blinkwell is a comfort and habit tool. It does not diagnose or treat anything; see an eye doctor for regular exams.

## Privacy

Everything stays on this computer. There is no account, no network calls and no telemetry. You can export your history as CSV or delete it all from **General**.

Data lives in `%APPDATA%\com.blinkwell.app\`:

| File | What |
|---|---|
| `settings.json` | your settings |
| `history.db` | breaks, training sessions and check-ins (SQLite) |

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

Produces `src-tauri/target/release/bundle/nsis/Blinkwell_0.1.0_x64-setup.exe`, a per-user installer (no admin rights needed).

## Stack

Tauri 2 · Rust · SvelteKit (Svelte 5) · SQLite. The break engine is a pure, clock-injected state machine in `src-tauri/src/engine.rs`; Windows specifics (idle time, full-screen and microphone detection, gamma ramp, Night Light) live in `probe.rs` and `screen.rs`.
