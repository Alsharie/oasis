import { describe, expect, it } from 'vitest';
import { average } from './checkin';

describe('average', () => {
  it('ignores empty days and rounds to one decimal', () => {
    expect(average([4, null, 3, 3])).toBe(3.3);
    expect(average([null, null])).toBeNull();
    expect(average([])).toBeNull();
  });
});
