/** Fires `onFire` once a key has been held for `ms`; key repeat doesn't restart the timer. */
export function createHold(ms: number, onFire: () => void): { press(): void; release(): void } {
  let timer: ReturnType<typeof setTimeout> | null = null;
  return {
    press() {
      if (timer !== null) return;
      timer = setTimeout(() => {
        timer = null;
        onFire();
      }, ms);
    },
    release() {
      if (timer !== null) clearTimeout(timer);
      timer = null;
    },
  };
}
