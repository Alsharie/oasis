import { describe, expect, it } from 'vitest';
import { average } from './checkin';

describe('average', () => {
  it('ignores empty days and rounds to one decimal', () => {
    expect(average([4, null, 3, 3])).toBe(3.3);
    expect(average([null, null])).toBeNull();
    expect(average([])).toBeNull();
  });
});

import { checkinView, hasWarningSign } from './checkin';

describe('checkin display', () => {
  it('detects warning signs', () => {
    expect(hasWarningSign(['dry', 'flashes'])).toBe(true);
    expect(hasWarningSign(['dry', 'tired'])).toBe(false);
    expect(hasWarningSign([])).toBe(false);
  });
  it('a stored warning sign always shows the doctor message, never the score', () => {
    expect(checkinView(undefined)).toBe('loading');
    expect(checkinView(null)).toBe('form');
    expect(checkinView({ score: 3, symptoms: ['vision-loss'] })).toBe('doctor');
    expect(checkinView({ score: 4, symptoms: ['dry'] })).toBe('summary');
  });
});
