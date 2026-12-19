import { describe, expect, it } from 'vitest';
import { formatClock } from './format';

describe('formatClock', () => {
  it('formats minutes and seconds with padding', () => {
    expect(formatClock(0)).toBe('00:00');
    expect(formatClock(20)).toBe('00:20');
    expect(formatClock(372)).toBe('06:12');
  });
  it('adds hours from one hour up', () => {
    expect(formatClock(3600)).toBe('1:00:00');
    expect(formatClock(3725)).toBe('1:02:05');
  });
  it('never shows negatives', () => {
    expect(formatClock(-5)).toBe('00:00');
  });
});
