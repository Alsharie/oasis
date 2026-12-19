import { describe, expect, it } from 'vitest';
import { jumpTargets, pursuitPoint, stepAt } from './paths';
import type { Step } from '../types';

describe('pursuitPoint', () => {
  for (const p of ['line', 'circle', 'eight'] as const) {
    it(`${p} stays in the unit square and loops`, () => {
      for (let i = 0; i <= 100; i++) {
        const { x, y } = pursuitPoint(p, i / 100);
        expect(x).toBeGreaterThanOrEqual(0);
        expect(x).toBeLessThanOrEqual(1);
        expect(y).toBeGreaterThanOrEqual(0);
        expect(y).toBeLessThanOrEqual(1);
      }
      const a = pursuitPoint(p, 0);
      const b = pursuitPoint(p, 1);
      expect(b.x).toBeCloseTo(a.x, 6);
      expect(b.y).toBeCloseTo(a.y, 6);
    });
  }
});

describe('jumpTargets', () => {
  it('is deterministic, in range and spread out', () => {
    const a = jumpTargets(7, 30);
    expect(jumpTargets(7, 30)).toEqual(a);
    expect(a).toHaveLength(30);
    for (const t of a) {
      expect(t.x).toBeGreaterThanOrEqual(0.1);
      expect(t.x).toBeLessThanOrEqual(0.9);
      expect(t.y).toBeGreaterThanOrEqual(0.1);
      expect(t.y).toBeLessThanOrEqual(0.9);
    }
    for (let i = 1; i < a.length; i++) {
      expect(Math.hypot(a[i].x - a[i - 1].x, a[i].y - a[i - 1].y)).toBeGreaterThanOrEqual(0.3);
    }
  });
});

describe('stepAt', () => {
  const steps: Step[] = [
    { exercise: 'follow-dot', secs: 30, speed: 1 },
    { exercise: 'jump-dot', secs: 30, speed: 1 },
    { exercise: 'palming', secs: 30, speed: 1 },
  ];
  it('finds the step and time within it', () => {
    expect(stepAt(steps, 0)).toEqual({ index: 0, stepElapsed: 0 });
    expect(stepAt(steps, 45)).toEqual({ index: 1, stepElapsed: 15 });
    expect(stepAt(steps, 89)).toEqual({ index: 2, stepElapsed: 29 });
    expect(stepAt(steps, 90)).toBeNull();
  });
});
