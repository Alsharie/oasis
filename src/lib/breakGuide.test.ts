import { expect, it } from 'vitest';
import { guideCue } from './breakGuide';

it('guides four seconds in and six seconds out', () => {
  expect([0, 3, 4, 9, 10].map(t => guideCue('breathe', t, false).rising))
    .toEqual([true, true, false, false, true]);
});

it('switches blink cues every two seconds even after a missed tick', () => {
  expect([0, 2, 4, 18].map(t => guideCue('blink', t, true).rising))
    .toEqual([false, true, false, true]);
});

it('keeps quiet rest free of rhythm cues', () => {
  expect(guideCue('rest', 0, false).rising).toBeNull();
  expect(guideCue('rest', 100, true).rising).toBeNull();
});


it('walks through the four desk stretches then repeats', () => {
  expect([0,12,24,36,48].map(t => guideCue('stretch',t,true).title))
    .toEqual(['Shoulders','Neck','Wrists','Upper back','Shoulders']);
});
it('guides a full relaxation sequence in a short break', () => {
  expect(new Set([0,5,10,15].map(t => guideCue('relax',t,false).title)).size).toBe(4);
});
