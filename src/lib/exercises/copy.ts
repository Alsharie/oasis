import type { Exercise } from '../types';

export interface ExerciseCopy {
  title: string;
  instruction: string;
  /** Shown the first time the exercise appears. */
  explain: string;
}

export const EXERCISES: Record<Exercise, ExerciseCopy> = {
  'follow-dot': {
    title: 'Follow the dot',
    instruction: 'Keep your head still and follow the dot smoothly with your eyes.',
    explain: 'This works the six muscles that move your eyes, which barely move while you read code. Smooth, slow tracking loosens them up.',
  },
  'jump-dot': {
    title: 'Jump the dot',
    instruction: 'Let your eyes jump to the dot each time it moves.',
    explain: 'Quick, accurate jumps train the movements you use when scanning text. Keep your head still and let only your eyes move.',
  },
  'near-far': {
    title: 'Near and far',
    instruction: 'Switch your focus between your thumb and something far away.',
    explain: 'The focusing muscle inside your eye stays tensed at screen distance all day. Shifting between near and far relaxes it — the most useful exercise for coders.',
  },
  'finger-to-nose': {
    title: 'Finger to nose',
    instruction: 'Hold a finger at arm’s length and slowly bring it toward your nose, keeping it as one clear finger.',
    explain: 'This trains both eyes to turn inward together for close work. Stop moving closer if the finger splits in two.',
  },
  'slow-blinks': {
    title: 'Slow blinks',
    instruction: 'Close your eyes fully, hold, and open slowly — follow the eye.',
    explain: 'You blink far less while staring at a screen. Full, slow blinks spread fresh tears and ease dryness.',
  },
  palming: {
    title: 'Palming',
    instruction: 'Rub your palms warm, cup them over your closed eyes and relax.',
    explain: 'Darkness and warmth let your eyes fully rest. Don’t press on your eyes — just let your palms cover them.',
  },
};

export const DISCLAIMER = "Exercises relieve eye strain. They don't change your glasses prescription.";
