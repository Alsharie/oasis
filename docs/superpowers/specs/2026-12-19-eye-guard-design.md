# EyeGuard — Design

Date: 2026-12-19
Status: draft, awaiting owner approval
Working name: **EyeGuard**

## 1. Intent and why

The owner codes for long hours and their eyes get tired. They want a desktop app
that "fully guards" their eyes: break reminders first, plus everything else that
genuinely helps eyes during heavy screen use — eye-muscle training, dry-eye
protection, screen comfort, a good desk setup, and a way to notice when something
is wrong. It should follow what eye-care professionals actually recommend for
screen workers, and it must look beautiful.

Primary user: the owner (a developer, on Windows 11, usually in a dark code editor).

Success looks like: the owner keeps it running every day, actually takes most
breaks, does the training, and their eyes feel less tired by the end of the day.

## 2. Goals, non-goals, anti-goals

**Goals**
- Reliable break reminders that are hard to ignore but don't trap the user.
- Guided, animated eye-training exercises.
- Dry-eye, screen-comfort, workspace and eye-health features based on
  mainstream eye-care advice.
- A polished, calm UI (the chosen "Calm Night" style) with a well-organised
  settings area.

**Non-goals (v1)**
- macOS / Linux builds (Tauri keeps the door open; not tested or shipped in v1).
- Mobile app, accounts, cloud sync.
- Medical diagnosis. The app gives general guidance and tells the user to see a
  doctor when warning signs appear; it never diagnoses.
- Languages other than English.

**Anti-goals (failure even if it "works")**
- So annoying the owner uninstalls it — e.g. a break overlay popping up during a
  call, a screen share, or a full-screen game/video.
- An overlay that can trap the user with no way out in an emergency.
- Any data leaving the machine. No telemetry, no network calls needed to work.
- Claims that exercises cure eyesight or change a glasses prescription.
- Noticeable resource use: it runs all day, so it must stay light (idle CPU near
  zero, modest RAM).

## 3. Constraints

- Language: **Rust** (owner's choice).
- Platform: Windows 11 first.
- Works fully offline; all data stored locally in the user's app-data folder.

## 4. Approaches considered

| Approach | Trade-off |
|---|---|
| **Tauri 2** — Rust core, web UI (HTML/CSS/TS) | Easiest path to the polished, animated look in the mockups; tray, multi-window, autostart built in; small binary via the system WebView2. UI code is TypeScript/CSS, not Rust. |
| Slint — all Rust, own declarative UI language | Native and very light; glows, blur and custom animations take much more effort; tray and per-monitor overlays need extra wiring. |
| egui / iced — pure Rust immediate/Elm-style UI | All Rust, but hardest to make look polished; egui tends to look like a dev tool, working against the "beautiful UI" goal. |

**Picked: Tauri 2** (owner chose it). Reason: the beautiful UI and animated
training are top priorities, and this is the only option where they come easily,
while all the eye-care logic stays in Rust.

## 5. Decisions made by the owner

- Feature set: breaks, eye training, dry eye, screen & light, workspace, eye
  health (as listed in §6), built in two rounds (v1 / v2). The split in §6 was
  proposed and not objected to.
- Breaks use a **full-screen overlay** with **Postpone** and **Skip**.
- Visual style: **A · Calm Night** — dark navy (`#0f172a`/`#0b1220`), slate cards
  (`#1e293b`), soft teal accent with glow (`#2dd4bf` / `#5eead4`), violet
  secondary (`#a78bfa`). See `mockups/visual-style.html`, card A.
- Settings layout: **sidebar sections** like Windows Settings. See
  `mockups/settings-layout.html`, option 1.
- Toolkit: **Tauri**.
- Overlay strength: covers all screens and retakes focus; no keyboard lock.

## 6. What it does

### 6.1 Version 1

**A. Breaks**
- **Short break** (20-20-20): default every 20 min of active use, lasting 20 s.
  Instruction: look at something ~6 m / 20 ft away.
- **Long break**: default every 60 min, lasting 5 min. Contains a 1–2 min mini
  training routine (§B), then rest guidance (stand up, look out a window).
  A long break replaces a short break that would fall at the same time.
- All intervals and durations are adjustable in Settings → Breaks.
- Timers count **active** time. Short idle gaps (under 2 min — e.g. reading code
  or a diff without touching anything) do **not** pause or reset anything: the
  eyes are still on the screen. Idle of **2 min or more** counts as a short break
  (short timer resets); idle of at least the **long-break length** (default 5 min)
  counts as a long break too (both timers reset). Lock/sleep is treated as idle.
  *(my call — avoids short breaks never firing while reading)*
- **Heads-up**: ~30 s before a break, a small, non-blocking toast near the tray
  ("Break in 30 s") so the user can finish a line. *(my call)*
- **Overlay**: full-screen on **every monitor**, Calm Night style, showing the
  instruction, a countdown, a progress bar, and buttons **Postpone 5 min** and
  **Skip**. Gentle fade in/out; an optional soft chime at start/end.
- **Postpone limit**: after N dodges in a row (default 2, options 0–3),
  Postpone and Skip disappear and the break must be taken. *(rules below: my call)*
  - A Postpone, a Skip and an Esc emergency exit each count as one dodge.
  - The count resets to 0 only when a break is taken in full (or idle counts as
    one). It does not reset at midnight.
  - Short and long breaks share one count.
  - Limit 0 means no Postpone or Skip at all: every break is taken.
  - History records each break as taken, postponed, skipped, or emergency-exited.
- **How firmly it holds** *(owner's choice)*: the overlay covers every monitor,
  always on top, and takes focus back whenever it loses it (Alt+Tab, clicking
  another window). **No low-level keyboard hook** and no attempt to block system
  key combos — it is a strong nudge, not a lock.
- **Emergency exit**: holding Esc for 3 s always closes the overlay, even past
  the limit; it is recorded as skipped. Prevents trapping. *(my call)*
- **Don't interrupt**: while a full-screen app, presentation, or call/screen-share
  is active, the break is held and shown as soon as it ends. *(how to detect calls
  is left to the builder; see §8.)*
- A **Take break now** action is available from the tray and the Overview page.

**B. Eye training**
Exercises (each with a short on-screen explanation the first time):
1. **Follow the dot** — dot moves slowly in lines, circles, figure-8s (smooth pursuit).
2. **Jump the dot** — dot jumps between points (saccades).
3. **Near–far focus** — timed prompts: look at thumb, then a far object, alternate.
   The most important for coders.
4. **Finger to nose** — slowly bring a finger toward the nose keeping it single
   (convergence).
5. **Slow blinks** — a few full, slow blinks, paced by an animation.
6. **Palming** — screen dims to near-black, calm 30 s countdown, palms over eyes.

- Exercises 3, 4, 6 happen off-screen: the app shows the instruction, a timer, and
  an optional soft chime to switch steps.
- **In long breaks**: a 1–2 min mini routine, rotating exercises so it doesn't
  repeat.
- **Full session**: a 5-min session startable any time from the tray or Overview
  ("Train now"). Optional daily reminder (off by default).
- **Progression**: durations/speed rise gently with consecutive training days;
  Difficulty setting Easy / Auto (default) / Hard. **Streak** counter.
- One line in the app (first run + training page): exercises relieve strain;
  they don't change a glasses prescription.

**C. Dry eye**
- **Blink reminders**: a small, soft teal pulse in a screen corner, every ~10 min
  by default (adjustable, can be turned off). Click-through, never steals focus.

**D. Screen & light**
- **Warmth and dimming by time of day**: the user sets day/evening times; the
  screen warms and dims gradually (over ~30 min) toward evening values, and back
  in the morning. Adjustable strength; on/off.
- If Windows Night Light is on, the app tells the user once and suggests using
  only one of the two. *(my call)*

**E. Workspace**
- **Workspace checkup**: a guided step-by-step check on first run, re-runnable
  from Settings → Workspace. Covers: screen at arm's length (50–70 cm); top of
  screen at or slightly below eye level; no bright window behind or in front of
  the screen; room light roughly matching screen brightness; editor font large
  enough not to lean in; air from fans/AC not blowing at the face.
- **Posture nudges**: some short breaks add a one-line reminder ("sit back,
  shoulders down"). On by default, can be turned off.

**F. Eye health**
- **Daily check-in**: once a day (first long break, or on open), "How do your eyes
  feel? 1–5" plus optional symptom checkboxes (tired, dry, burning, blurry,
  headache, and the warning signs below).
- **Warning signs**: sudden vision loss, flashes of light, a shower of new
  floaters, eye pain, double vision. If any is ticked, a clear, prominent message:
  *see an eye doctor or urgent care now.* No other advice is given in that case.
- **Trend**: a simple weekly/monthly chart of check-in scores on the Eye health page.
- Footer note: "EyeGuard gives general guidance and is not a medical device."

**G. Main window — Overview** (see `mockups/visual-style.html`, card A)
- Ring countdown to the next break, breaks taken today (e.g. 9 / 11), eye score,
  training streak.
- Buttons: **Train now**, **Pause** (30 min / 1 h / until tomorrow), **Take break now**.
- **Eye score** (0–100): a simple daily score from breaks taken vs due, training
  done, and the check-in. Exact formula left to the builder; it must be
  explainable in one tooltip.

**H. Settings** — sidebar sections (see `mockups/settings-layout.html`, option 1):
Overview · Breaks · Eye training · Dry eye · Screen & light · Workspace ·
Eye health · Appearance · General.
- Controls in the mockup style: sliders with a teal value label, segmented
  buttons, toggles, grouped in slate cards with small uppercase labels.
- **General**: start with Windows (on by default), sounds on/off, reset all data,
  export stats (CSV).
- **Appearance**: Calm Night only in v1; reduce-motion toggle (disables glow and
  non-essential animation, keeps the training dot). *(my call)*

**I. Tray**
- Lives in the system tray; closing the main window keeps it running.
- Icon reflects state (running / paused).
- Menu: "Next break in 6 min", Take break now, Pause ▸ (30 min / 1 h / until
  tomorrow), Train now, Open EyeGuard, Quit.
- Only one instance can run.

### 6.2 Version 2 (later)
- Webcam (optional, processed entirely on the machine, never stored/sent):
  screen-distance warning and real blink-rate tracking.
- Detailed stats and history.
- Water reminder; eye-drops reminder (opt-in); contact-lens wear-time timer.
- Evening "stop coding" reminder; daily outdoor-daylight reminder.
- Yearly eye-exam reminder; computer-glasses hint for users over 40.
- Light variant of the theme following Windows light/dark mode.

## 7. Data

- Settings: one local file in the app-data folder.
- History (breaks taken/skipped/postponed with timestamps, training sessions,
  check-ins): local database in the app-data folder.
- Nothing is sent anywhere.

## 8. Left to the builder

- Frontend framework inside Tauri (suggestion: Svelte + TypeScript + Vite) and
  charting library.
- Storage choices (suggestion: JSON for settings, SQLite for history).
- How to detect idle, full-screen apps/presentations, and active calls or screen
  sharing on Windows (e.g. Windows "user notification state", microphone/camera
  in-use status). If reliable call detection isn't feasible, fall back to
  full-screen detection plus a quick "Pause 1 h" and say so.
- How to apply warmth/dimming (e.g. display gamma ramp vs a click-through tinted
  overlay window), given Windows limits on gamma range.
- Exact animation paths/timings for exercises, eye-score formula, tray icon art,
  sounds — within the Calm Night style.
- Behaviour across sleep/lock: a lock or sleep longer than a break counts as that
  break.
- Project structure, testing approach, packaging (an installer for Windows).
