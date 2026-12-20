import { Eye, GlassWater, Armchair, Footprints, Wind, Timer, ScanEye, HeartPulse, Goal, Coffee, Moon } from '@lucide/svelte';
import type { ReminderKind, ReminderStyle, Settings, Snapshot } from './types';
import { formatClock } from './format';

export const topics = {
  blink: ['Blink',Eye,'#78edd2'], water: ['Water',GlassWater,'#80d9ff'],
  posture: ['Posture',Armchair,'#c5b1ff'], move: ['Movement',Footprints,'#ffbd87'],
  breathe: ['Breathing',Wind,'#8fd6ff'], heads: ['Break warning',Timer,'#ffe09e'],
  training: ['Eye training',ScanEye,'#bfaaff'], checkin: ['Daily check-in',HeartPulse,'#ffa6be'],
  focus: ['Focus complete',Goal,'#84ebbe'], recovery: ['Rest complete',Coffee,'#ffd28b'],
  night: ['Screen warmth',Moon,'#ffc49c']
} as const;

export const kinds = Object.keys(topics) as ReminderKind[];
export const defaultStyle: ReminderStyle = { seconds:12, corner:'bottom-right',sound:false };
export type Response = 'primary' | 'dismiss' | 'snooze';
export interface Notice {
  id:number; kind:ReminderKind; style:ReminderStyle; preview:boolean;
  glasses:number; sessions:number; recoveryLeft:number;
}

export function reminderText(card:Notice, s:Settings, snap:Snapshot | null, elapsed:number) {
  const long = snap?.nextKind === 'long';
  const duration = long ? s.longDurationMin + ' min' : s.shortDurationSec + ' sec';
  const countdown = card.preview ? Math.max(0,s.reminders.lead - elapsed) : snap?.secsToNext ?? s.reminders.lead;
  switch (card.kind) {
    case 'blink': return ['Try a slow blink', 'Gently close your eyes, then open them again. Repeat at your own pace.', 'Done'];
    case 'water': return ['Time for some water', card.glasses + ' of ' + s.wellness.goal + ' glasses logged today. Had a drink? Add it to your total.', 'Log a glass'];
    case 'posture': return ['Check your posture','Sit back, let your shoulders drop and rest your feet on the floor.', 'Done'];
    case 'move': return ['Change position','Stand up or take a short walk if you can. A seated stretch works too.', 'Done'];
    case 'breathe': return [elapsed%10 < 4 ? 'Breathe in' : 'Breathe out','Follow the circle if comfortable, or breathe at your own pace.', 'Done'];
    case 'training': return ['Ready for eye training?', 'You haven’t trained today. Review the six exercises before starting.', 'View session'];
    case 'heads': return [(long ? 'Long' : 'Short') + ' break in ' + formatClock(countdown), duration + (long ? ' to move, stretch or rest your eyes.' : ' to look away from your screen.'), 'Start now'];
    case 'checkin': return ['How do your eyes feel?', 'Record today’s comfort score and see how your week is going.', 'Check in'];
    case 'focus': return ['Focus session complete', card.sessions + ' completed today. Enjoy ' + formatClock(card.recoveryLeft || s.wellness.restMinutes * 60) + ' of recovery time.', 'View timer'];
    case 'recovery': return ['Your rest is complete','Start another focus session whenever you’re ready.', 'Open focus'];
    case 'night': return ['Two screen filters are on','Windows Night Light and Oasis are both warming your screen.', 'Review settings'];
  }
}
