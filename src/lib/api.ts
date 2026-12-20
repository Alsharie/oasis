import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { ReportDay, Wellness, Exercise, Settings, Snapshot, Step, TodayStats } from './types';

export const SNAPSHOT_EVENT = 'blinkwell://snapshot';
export const TODAY_EVENT = 'blinkwell://today';

export const getSnapshot = () => invoke<Snapshot>('get_snapshot');
export const getSettings = () => invoke<Settings>('get_settings');
export const saveSettings = (settings: Settings) => invoke<Settings>('save_settings', { settings });
export const postpone = () => invoke<void>('postpone');
export const skip = () => invoke<void>('skip');
export const emergencyExit = () => invoke<void>('emergency_exit');
export const takeLongBreak = () => invoke<void>('take_long_break');
export const takeBreakNow = () => invoke<void>('take_break_now');
/** Omit `minutes` to pause until tomorrow 06:00. */
export const pause = (minutes?: number) => invoke<void>('pause', { minutes: minutes ?? null });
export const resume = () => invoke<void>('resume');
export const getToday = () => invoke<TodayStats>('get_today');

export function onSnapshot(cb: (s: Snapshot) => void): Promise<() => void> {
  return listen<Snapshot>(SNAPSHOT_EVENT, (e) => cb(e.payload));
}

export const getLongBreakRoutine = () => invoke<Step[]>('get_long_break_routine');
export const getFullSession = () => invoke<Step[]>('get_full_session');
export const startTraining = () => invoke<void>('start_training');
export const finishTraining = (kind: 'mini' | 'full') => invoke<number>('finish_training', { kind });
export const markExerciseSeen = (exercise: Exercise) => invoke<void>('mark_exercise_seen', { exercise });

/** Fires when today's numbers change (break ended, idle credit, training, check-in). */
export function onTodayChanged(cb: () => void): Promise<() => void> {
  return listen(TODAY_EVENT, () => cb());
}

export interface ScreenStatus {
  supported: boolean;
  nightLight: boolean;
}
export const getScreenStatus = () => invoke<ScreenStatus>('get_screen_status');
export const kelvinRgb = (kelvin: number) => invoke<[number, number, number]>('kelvin_rgb', { kelvin });

export interface Checkin {
  score: number;
  symptoms: string[];
}
export const submitCheckin = (score: number, symptoms: string[]) =>
  invoke<{ redFlag: boolean }>('submit_checkin', { score, symptoms });
export const getCheckinToday = () => invoke<Checkin | null>('get_checkin_today');
export const getCheckinSeries = (days: number) => invoke<(number | null)[]>('get_checkin_series', { days });

export const exportCsv = (path: string) => invoke<void>('export_csv', { path });
export const resetAllData = () => invoke<Settings>('reset_all_data');


export const onWellness = (cb: (s: Wellness) => void) =>
  listen<Wellness>('blinkwell://wellness', e => cb(e.payload));
export const focusAction = (action: 'start' | 'pause' | 'resume' | 'stop') =>
  invoke<Wellness>('focus_action', { action });
export const logWater = (delta: 1 | -1) => invoke<Wellness>('log_water', { delta });
export const weekReport = () => invoke<ReportDay[]>('week_report');
