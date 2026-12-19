export const WARNING_SIGNS = [
  { id: 'vision-loss', label: 'Sudden vision loss' },
  { id: 'flashes', label: 'Flashes of light' },
  { id: 'floaters', label: 'A shower of new floaters' },
  { id: 'eye-pain', label: 'Eye pain' },
  { id: 'double-vision', label: 'Double vision' },
] as const;

export const SYMPTOMS = [
  { id: 'tired', label: 'Tired' },
  { id: 'dry', label: 'Dry' },
  { id: 'burning', label: 'Burning' },
  { id: 'blurry', label: 'Blurry' },
  { id: 'headache', label: 'Headache' },
] as const;

export const SCORES = ['Very sore', 'Strained', 'Okay', 'Good', 'Great'] as const;

export const DOCTOR_TITLE = 'Please see an eye doctor or urgent care now';
export const DOCTOR_BODY = "These symptoms can be signs of a problem that needs a doctor today. Blinkwell can't assess them.";

/** Mean of the days that have a score, rounded to one decimal; null if none. */
export function average(series: (number | null)[]): number | null {
  const xs = series.filter((x): x is number => x !== null);
  if (!xs.length) return null;
  return Math.round((xs.reduce((a, b) => a + b, 0) / xs.length) * 10) / 10;
}

export function hasWarningSign(symptoms: readonly string[]): boolean {
  return symptoms.some((s) => WARNING_SIGNS.some((w) => w.id === s));
}

/** What to show for today's check-in. A stored warning sign always means the doctor message. */
export function checkinView(c: { score: number; symptoms: string[] } | null | undefined): 'loading' | 'form' | 'doctor' | 'summary' {
  if (c === undefined) return 'loading';
  if (c === null) return 'form';
  return hasWarningSign(c.symptoms) ? 'doctor' : 'summary';
}
