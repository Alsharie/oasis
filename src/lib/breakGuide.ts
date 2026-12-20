import type { Settings } from './types';

export type Guide = Settings['breakGuide'];

// Adapted from CCOHS workstation stretches. Keep movements gentle and optional.
const stretches = [
  ['Shoulders', 'Slowly roll your shoulders back, then forward.'],
  ['Neck', 'Sit tall. Keep your chin level and glide your head gently back, then release.'],
  ['Wrists', 'Palms down, slowly move your hands from side to side.'],
  ['Upper back', 'Interlace your fingers and reach forward gently, keeping your elbows soft.']
];
const relaxation = [
  ['Settle in', 'Let your hands rest and breathe at your own pace.'],
  ['Soften your gaze', 'Look away from the screen or gently close your eyes.'],
  ['Relax your jaw', 'Let your teeth part slightly. Relax your forehead.'],
  ['Release your shoulders', 'Let your shoulders settle and take a quiet moment.']
];

export function guideCue(guide: Guide, elapsed: number, long: boolean) {
  const seconds = Math.max(0, elapsed);
  if (guide === 'relax' || guide === 'stretch') {
    const steps = guide === 'stretch' ? stretches : relaxation;
    const index = Math.floor(seconds / (guide === 'stretch' ? 12 : 5)) % steps.length;
    const [title, detail] = steps[index];
    return { title, detail, rising: null };
  }
  if (guide === 'breathe') {
    const inhale = seconds % 10 < 4;
    return {
      title: inhale ? 'Breathe in' : 'Breathe out',
      detail: 'Follow the rhythm if it feels comfortable, or breathe at your own pace.',
      rising: inhale
    };
  }
  if (guide === 'blink') {
    const close = seconds % 4 < 2;
    return {
      title: close ? 'Gently close your eyes' : 'Slowly open your eyes',
      detail: 'Keep your face relaxed. No need to squeeze.',
      rising: !close
    };
  }
  return {
    title: long ? 'Take a screen break' : 'Look into the distance',
    detail: long ? 'Stand up, stretch or walk away from the screen.' : 'Find something about 6 metres (20 feet) away.',
    rising: null
  };
}
