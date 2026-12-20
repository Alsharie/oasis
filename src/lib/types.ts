// Mirrors the camelCase Rust structs in src-tauri/src (engine.rs, settings.rs, history.rs, commands.rs).

export type BreakKind = 'short' | 'long';
export type Phase = 'running' | 'paused' | 'held' | 'breaking';
export type Exercise = 'follow-dot' | 'jump-dot' | 'near-far' | 'finger-to-nose' | 'slow-blinks' | 'palming';
export type Difficulty = 'easy' | 'auto' | 'hard';

export interface Step {
  exercise: Exercise;
  secs: number;
  speed: number;
}

export interface Snapshot {
  phase: Phase;
  nextKind: BreakKind;
  secsToNext: number;
  nextInterval: number;
  breakKind: BreakKind | null;
  breakSecsLeft: number | null;
  breakTotal: number | null;
  canDodge: boolean;
  postponeMinutes: number;
  pausedUntil: number | null;
}

export interface Settings {
  shortIntervalMin: number;
  shortDurationSec: number;
  longIntervalMin: number;
  longDurationMin: number;
  postponeLimit: number;
  postponeMinutes: number;
  pauseWhenAway: boolean;
  respectFullscreen: boolean;
  headsUp: boolean;
  sounds: boolean;
  startWithWindows: boolean;
  trainingInLongBreaks: boolean;
  trainingReminder: boolean;
  trainingReminderHour: number;
  difficulty: Difficulty;
  seenExercises: Exercise[];
  blinkReminders: boolean;
  blinkEveryMin: number;
  screenWarmth: boolean;
  eveningHour: number;
  morningHour: number;
  eveningKelvin: number;
  eveningBrightness: number;
  postureNudges: boolean;
  reduceMotion: boolean;
  workspaceDone: boolean;
  workspacePending: number[];
  workspaceStep: number;
  nightLightWarned: boolean;
}

export interface DaySummary {
  taken: number;
  postponed: number;
  skipped: number;
  emergencyExits: number;
}

export interface TodayStats {
  summary: DaySummary;
  eyeScore: number;
  trainedToday: boolean;
  streak: number;
}
