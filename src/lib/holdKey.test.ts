import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createHold } from './holdKey';

describe('createHold', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('fires once after being held for the full time', () => {
    const fire = vi.fn();
    const h = createHold(3000, fire);
    h.press();
    vi.advanceTimersByTime(2999);
    expect(fire).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(fire).toHaveBeenCalledTimes(1);
  });

  it('does not fire when released early', () => {
    const fire = vi.fn();
    const h = createHold(3000, fire);
    h.press();
    vi.advanceTimersByTime(2000);
    h.release();
    vi.advanceTimersByTime(5000);
    expect(fire).not.toHaveBeenCalled();
  });

  it('ignores key repeat while held', () => {
    const fire = vi.fn();
    const h = createHold(3000, fire);
    h.press();
    vi.advanceTimersByTime(1000);
    h.press();
    vi.advanceTimersByTime(2000);
    expect(fire).toHaveBeenCalledTimes(1);
  });
});
