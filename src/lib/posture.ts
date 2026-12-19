export const POSTURE_TIPS = [
  'Sit back and let your shoulders drop',
  'Feet flat, back against the chair',
  "Bring the screen to arm's length",
] as const;

/** A posture tip for every third short break (`n` = breaks taken today), else null. */
export function postureTip(n: number): string | null {
  if (n % 3 !== 0) return null;
  return POSTURE_TIPS[(n / 3) % POSTURE_TIPS.length];
}
