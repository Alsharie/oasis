import { describe, expect, it } from 'vitest';
import { POSTURE_TIPS, postureTip } from './posture';

describe('postureTip', () => {
  it('shows a tip on every third break, cycling through all tips', () => {
    expect(postureTip(1)).toBeNull();
    expect(postureTip(2)).toBeNull();
    expect(postureTip(0)).toBe(POSTURE_TIPS[0]);
    expect(postureTip(3)).toBe(POSTURE_TIPS[1]);
    expect(postureTip(6)).toBe(POSTURE_TIPS[2]);
    expect(postureTip(9)).toBe(POSTURE_TIPS[0]);
  });
  it('uses the exact tips', () => {
    expect(POSTURE_TIPS).toEqual([
      'Sit back and let your shoulders drop',
      'Feet flat, back against the chair',
      "Bring the screen to arm's length",
    ]);
  });
});
