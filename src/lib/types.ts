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
  protectCalls: boolean;
  overFullscreen: boolean;
  reminders: ReminderSettings;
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
  breakGuide: 'rest' | 'breathe' | 'blink' | 'relax' | 'stretch';
  dimBreaks: boolean;
  wellness: Preferences;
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


export interface Preferences {
  workHours: boolean;
  workDays: number;
  startHour: number;
  endHour: number;
  adaptive: boolean;
  hydration: boolean;
  goal: number;
  waterEvery: number;
  focusMinutes: number;
  restMinutes: number;
  scene: 'lake' | 'aurora' | 'rain';
  ambient: 'off' | 'waves' | 'rain';
  tone: 'bell' | 'soft' | 'wood' | 'custom';
  theme: 'mint' | 'iris' | 'contrast';
  intensity: number;
  compact: boolean;
  tracking: boolean;
}

export interface Wellness {
  focusLeft: number;
  focusTotal: number;
  recovery: boolean;
  paused: boolean;
  waiting: boolean;
  outside: boolean;
  meeting: boolean;
  adapted: boolean;
  dry: boolean;
  glasses: number;
  sessions: number;
}

export interface ReportDay {
  day: number;
  summary: DaySummary;
  active: number;
  glasses: number;
  sessions: number;
  training: number;
}


export type ReminderKind = 'blink'|'water'|'posture'|'move'|'breathe'|'heads'|'training'|'checkin'|'focus'|'recovery'|'night';
export interface ReminderStyle {
  seconds: number;
  corner: string;
  sound: boolean;
}
export interface ReminderSettings {
  styles: Partial<Record<ReminderKind,ReminderStyle>>;
  posture:boolean; postureMin:number;
  movement:boolean; movementMin:number;
  breathing:boolean; breathingMin:number;
  checkin:boolean; checkinHour:number;
  focus:boolean; lead:number;
  quiet:boolean; quietStart:number; quietEnd:number;
  spacing:number; snooze:number;
}
