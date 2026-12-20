<script lang="ts">
  import { onMount } from 'svelte';
  import {
    emergencyExit,
    finishTraining,
    getLongBreakRoutine,
    getSettings,
    getSnapshot,
    getToday,
    getCheckinToday,
    onSnapshot,
    postpone,
    skip,
  } from '$lib/api';
  import ExercisePlayer from '$lib/exercises/ExercisePlayer.svelte';
  import CheckIn from '$lib/components/CheckIn.svelte';
  import { DISCLAIMER } from '$lib/exercises/copy';
  import { stepAt } from '$lib/exercises/paths';
  import { playChime } from '$lib/chime';
  import { formatClock } from '$lib/format';
  import { postureTip } from '$lib/posture';
  import { createHold } from '$lib/holdKey';
  import type { Exercise, Snapshot, Step } from '$lib/types';

  const COPY = {
    short: { title: 'Look at something far away', sub: 'About 6 metres (20 feet) away — relax your focus' },
    long: { title: 'Time for a longer break', sub: 'Stand up, stretch, and look out a window' },
  } as const;

  // Only the primary monitor's overlay plays sounds, so chimes don't stack.
  const primary = new URLSearchParams(location.search).has('primary');

  let snap = $state<Snapshot | null>(null);
  let holding = $state(false);
  let sounds = $state(false);
  let reduceMotion = $state(false);
  let seen = $state<Exercise[]>([]);
  let routine = $state<Step[]>([]);
  let tip = $state<string | null>(null);
  let askCheckin = $state(false);
  let routineDone = false;
  let endChimed = false;

  const hold = createHold(3000, () => {
    holding = false;
    emergencyExit();
  });

  const copy = $derived(COPY[snap?.breakKind ?? 'short']);
  const left = $derived(snap?.breakSecsLeft ?? 0);
  const total = $derived(snap?.breakTotal ?? 1);
  const progress = $derived(Math.min(1, Math.max(0, 1 - left / total)));
  const elapsed = $derived(total - left);
  const current = $derived(snap?.breakKind === 'long' && routine.length ? stepAt(routine, elapsed) : null);

  $effect(() => {
    // Routine finished inside the long break: count it as training (once, primary only).
    if (primary && routine.length && !current && elapsed > 0 && !routineDone) {
      routineDone = true;
      finishTraining('mini');
    }
  });

  function onSnap(s: Snapshot) {
    snap = s;
    // The window closes the moment the break ends, so chime just before.
    if (sounds && primary && !endChimed && s.breakSecsLeft === 1) {
      endChimed = true;
      playChime('end');
    }
  }

  function keydown(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.repeat) return;
    holding = true;
    hold.press();
  }

  function keyup(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    holding = false;
    hold.release();
  }

  onMount(() => {
    let unlisten: (() => void) | undefined;
    (async () => {
      onSnap(await getSnapshot());
      const settings = await getSettings();
      sounds = settings.sounds;
      reduceMotion = settings.reduceMotion;
      seen = settings.seenExercises;
      if (snap?.breakKind === 'long') {
        routine = await getLongBreakRoutine();
        askCheckin = primary && (await getCheckinToday()) === null;
      }
      if (snap?.breakKind === 'short' && settings.postureNudges) tip = postureTip((await getToday()).summary.taken);
      if (sounds && primary) playChime('start');
      unlisten = await onSnapshot(onSnap);
    })();
    window.addEventListener('keydown', keydown);
    window.addEventListener('keyup', keyup);
    return () => {
      unlisten?.();
      window.removeEventListener('keydown', keydown);
      window.removeEventListener('keyup', keyup);
    };
  });
</script>

<main>
  {#if current}
    <div class="routine">
      <ExercisePlayer step={routine[current.index]} stepElapsed={current.stepElapsed} {seen} sounds={sounds && primary} {reduceMotion} />
    </div>
    <p class="step-count">Exercise {current.index + 1} of {routine.length} · {DISCLAIMER}</p>
  {:else}
    <div class="dot"></div>
    <h1>{copy.title}</h1>
    <p class="sub">{copy.sub}</p>
    {#if tip}<p class="tip">{tip}</p>{/if}
    {#if askCheckin}
      <div class="checkin"><CheckIn compact /></div>
    {/if}
  {/if}
  <div class="clock" class:compact={!!current}>{formatClock(left)}</div>
  <div class="bar"><i style="width: {progress * 100}%"></i></div>

  {#if snap?.phase === 'breaking' && snap.canDodge}
    <div class="acts">
      <button onclick={() => postpone()}>Postpone {snap.postponeMinutes} min</button>
      <button onclick={() => skip()}>Skip</button>
    </div>
  {/if}

  <div class="esc">
    <span>Hold Esc for 3 s to exit</span>
    <div class="esc-bar"><i class:filling={holding}></i></div>
  </div>
</main>

<style>
  :global(html, body) {
    background: #020617;
    overflow: hidden;
  }
  main {
    position: fixed;
    inset: 0;
    background: var(--overlay-bg);
    color: #ccfbf1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    animation: fade 400ms ease-out;
  }
  @keyframes fade {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  .dot {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--accent-hi);
    box-shadow: 0 0 36px var(--accent), 0 0 80px #2dd4bf55;
    margin-bottom: 18px;
    animation: breathe 4s ease-in-out infinite;
  }
  @keyframes breathe {
    50% { transform: scale(1.25); box-shadow: 0 0 48px var(--accent), 0 0 110px #2dd4bf66; }
  }
  h1 {
    margin: 0;
    font-size: 34px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .sub {
    margin: 0;
    font-size: 16px;
    opacity: 0.75;
  }
  .routine {
    width: min(1100px, 90vw);
    height: 58vh;
  }
  main:has(.checkin) {
    padding: 16px 0 68px;
    gap: 8px;
  }
  main:has(.checkin) :is(.clock, .acts, .dot) { margin: 0; }
  main:has(.checkin) .esc { bottom: 18px; }
  @media (max-height: 740px) {
    main:has(.checkin) .dot { display: none; }
    main:has(.checkin) .clock { font-size: 36px; }
    main:has(.checkin) h1 { font-size: 22px; }
  }
  .checkin {
    overflow-y: auto;
    width: min(560px, 90vw);
    background: #0f172acc;
    border-radius: 14px;
    padding: 16px 18px;
    margin-top: 10px;
  }
  .tip {
    margin: 4px 0 0;
    font-size: 14px;
    color: var(--accent-hi);
    opacity: 0.85;
  }
  .step-count {
    margin: 0;
    font-size: 12px;
    color: var(--dim);
  }
  .clock.compact {
    font-size: 28px;
    margin-top: 4px;
  }
  .clock {
    font-size: 72px;
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    margin-top: 18px;
  }
  .bar {
    width: min(480px, 60vw);
    height: 5px;
    border-radius: 5px;
    background: #134e4a;
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent);
    box-shadow: 0 0 12px var(--accent);
    transition: width 1s linear;
  }
  .acts {
    display: flex;
    gap: 12px;
    margin-top: 26px;
  }
  .acts button {
    background: #ffffff14;
    padding: 10px 20px;
    border-radius: 10px;
    font-size: 14px;
    color: #ccfbf1;
    transition: background 150ms;
  }
  .acts button:hover {
    background: #ffffff24;
  }
  .esc {
    position: absolute;
    bottom: 36px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--dim);
  }
  .esc-bar {
    width: 120px;
    height: 3px;
    border-radius: 3px;
    background: #ffffff10;
    overflow: hidden;
  }
  .esc-bar i {
    display: block;
    height: 100%;
    width: 0;
    background: var(--muted);
  }
  .esc-bar i.filling {
    width: 100%;
    transition: width 3s linear;
  }
</style>
