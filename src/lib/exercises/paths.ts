import type { Step } from '../types';

export type Pattern = 'line' | 'circle' | 'eight';
export interface Point {
  x: number;
  y: number;
}

const TAU = Math.PI * 2;

/** Where the "follow the dot" target is at phase `t` (period 1), in a unit square. */
export function pursuitPoint(pattern: Pattern, t: number): Point {
  const a = TAU * t;
  switch (pattern) {
    case 'line':
      return { x: 0.5 + 0.4 * Math.sin(a), y: 0.5 };
    case 'circle':
      return { x: 0.5 + 0.35 * Math.cos(a), y: 0.5 + 0.35 * Math.sin(a) };
    case 'eight':
      return { x: 0.5 + 0.4 * Math.sin(a), y: 0.5 + 0.3 * Math.sin(2 * a) };
  }
}

/** Small deterministic PRNG (mulberry32), so jump patterns are reproducible. */
function rng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let r = Math.imul(s ^ (s >>> 15), 1 | s);
    r = (r + Math.imul(r ^ (r >>> 7), 61 | r)) ^ r;
    return ((r ^ (r >>> 14)) >>> 0) / 4294967296;
  };
}

/** Targets for "jump the dot": inside 0.1..0.9, each at least 0.3 from the previous. */
export function jumpTargets(seed: number, n: number): Point[] {
  const next = rng(seed);
  const out: Point[] = [];
  while (out.length < n) {
    const p = { x: 0.1 + 0.8 * next(), y: 0.1 + 0.8 * next() };
    const prev = out[out.length - 1];
    if (!prev || Math.hypot(p.x - prev.x, p.y - prev.y) >= 0.3) out.push(p);
  }
  return out;
}

/** Which step is running `elapsed` seconds into a routine, or null when it's over. */
export function stepAt(steps: Step[], elapsed: number): { index: number; stepElapsed: number } | null {
  let start = 0;
  for (let index = 0; index < steps.length; index++) {
    if (elapsed < start + steps[index].secs) return { index, stepElapsed: elapsed - start };
    start += steps[index].secs;
  }
  return null;
}
