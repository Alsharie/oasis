import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Settings, Snapshot, TodayStats } from './types';

export const SNAPSHOT_EVENT = 'blinkwell://snapshot';

export const getSnapshot = () => invoke<Snapshot>('get_snapshot');
export const getSettings = () => invoke<Settings>('get_settings');
export const saveSettings = (settings: Settings) => invoke<Settings>('save_settings', { settings });
export const postpone = () => invoke<void>('postpone');
export const skip = () => invoke<void>('skip');
export const emergencyExit = () => invoke<void>('emergency_exit');
export const takeBreakNow = () => invoke<void>('take_break_now');
/** Omit `minutes` to pause until tomorrow 06:00. */
export const pause = (minutes?: number) => invoke<void>('pause', { minutes: minutes ?? null });
export const resume = () => invoke<void>('resume');
export const getToday = () => invoke<TodayStats>('get_today');

export function onSnapshot(cb: (s: Snapshot) => void): Promise<() => void> {
  return listen<Snapshot>(SNAPSHOT_EVENT, (e) => cb(e.payload));
}
