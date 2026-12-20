<script lang="ts">
  import { onMount } from 'svelte';
  import { markExerciseSeen } from '../api';
  import { playChime } from '../chime';
  import type { Exercise, Preferences, Step } from '../types';
  import { EXERCISES } from './copy';
  import { jumpTargets, pursuitPoint, type Pattern } from './paths';

  let {
    prefs,
    step,
    stepElapsed,
    seen,
    sounds = false,
    reduceMotion = false,
  }: { prefs?:Preferences; step: Step; stepElapsed: number; seen: Exercise[]; sounds?: boolean; reduceMotion?: boolean } = $props();

  // Smooth local clock for this step, anchored to the coarse elapsed time we were given.
  let local = $state(0);
  let t0 = 0;
  let anchoredFor: Step | null = null;
  $effect(() => {
    if (anchoredFor !== step) {
      anchoredFor = step;
      local = stepElapsed;
      t0 = performance.now() - stepElapsed * 1000;
    }
  });
  onMount(() => {
    let raf = 0;
    const loop = (now: number) => {
      local = Math.max(0, (now - t0) / 1000);
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  });

  const copy = $derived(EXERCISES[step.exercise]);
  const firstTime = $derived(!seen.includes(step.exercise) && local < 5);
  let markedFor: Exercise | null = null;
  $effect(() => {
    if (!seen.includes(step.exercise) && markedFor !== step.exercise) {
      markedFor = step.exercise;
      markExerciseSeen(step.exercise);
    }
  });

  const remaining = $derived(Math.max(0, Math.ceil(step.secs - local)));

  // Follow the dot: line → circle → figure-eight, one third of the step each, 8 s per loop.
  const pattern = $derived<Pattern>((['line', 'circle', 'eight'] as const)[Math.min(2, Math.floor((local / step.secs) * 3))]);
  const followAt = $derived(pursuitPoint(pattern, ((local * step.speed) / 8) % 1));

  // Jump the dot: a new target every 1.2 s (faster at higher levels).
  const targets = jumpTargets(7, 400);
  const jumpAt = $derived(targets[Math.floor((local * step.speed) / 1.2) % targets.length]);

  // Near and far: switch every 6 s, with a soft chime on each switch.
  const nearPhase = $derived(Math.floor(local / 6) % 2);
  let lastPhase = -1;
  $effect(() => {
    if (step.exercise === 'near-far' && nearPhase !== lastPhase) {
      if (lastPhase !== -1 && sounds) playChime(nearPhase === 0 ? 'start' : 'end',prefs?.tone,prefs?.intensity);
      lastPhase = nearPhase;
    }
  });

  const fingerCycle = $derived((local % 10) / 10);
  // Drive both lids from the session clock so resuming keeps the same phase.
  const blinkPhase = $derived((local * step.speed / 4) % 1);
  const opening = $derived(Math.min(1, Math.max(.03, (Math.abs(blinkPhase - .5) - .08) * 4)));
</script>

<div class="player" class:reduce={reduceMotion} class:dark={step.exercise === 'palming'}>
  <header>
    <h2>{copy.title}</h2>
    <p>{copy.instruction}</p>
    {#if firstTime}<small>{copy.explain}</small>{/if}
  </header>

  <div class="stage">
    {#if step.exercise === 'follow-dot'}
      <div class="dot" style="left: {followAt.x * 100}%; top: {followAt.y * 100}%"></div>
    {:else if step.exercise === 'jump-dot'}
      <div class="dot jump" style="left: {jumpAt.x * 100}%; top: {jumpAt.y * 100}%"></div>
    {:else if step.exercise === 'near-far'}
      <div class="big">{nearPhase === 0 ? 'Look at your thumb, held close' : 'Now look at something far away'}</div>
    {:else if step.exercise === 'finger-to-nose'}
      <svg class="cycle" viewBox="0 0 100 100">
        <circle cx="50" cy="50" r="44" class="track" />
        <circle cx="50" cy="50" r="44" class="fill" stroke-dasharray="276.5" stroke-dashoffset={276.5 * (1 - fingerCycle)} />
      </svg>
      <div class="big small">{fingerCycle < 0.7 ? 'Slowly closer…' : 'Back to arm’s length'}</div>
    {:else if step.exercise === 'slow-blinks'}
      <svg class="eye" viewBox="0 0 200 100" style="--opening: {opening}">
        <g class="lids"><path d="M10 50 C 60 5, 140 5, 190 50 C 140 95, 60 95, 10 50 Z" class="white" />
        <circle cx="100" cy="50" r="22" class="iris" />
        <circle cx="100" cy="50" r="9" fill="#0b1220"/></g>
      </svg>
    {:else if step.exercise === 'palming'}
      <div class="big soft">Palms over your eyes · breathe slowly</div>
    {/if}
  </div>

  <footer>{remaining}s</footer>
</div>

<style>
  .player {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    color: #ccfbf1;
    transition: background 1.5s;
  }
  .player.dark {
    background: #000;
    color: #5eead4aa;
  }
  header {
    text-align: center;
    max-width: 640px;
    padding: 0 24px;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 26px;
    font-weight: 600;
  }
  header p {
    margin: 0;
    font-size: 15px;
    opacity: 0.8;
    min-height: 2.6em;
  }
  .stage {
    position: relative;
    flex: 1;
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
  }
  .dot {
    position: absolute;
    width: 26px;
    height: 26px;
    margin: -13px 0 0 -13px;
    border-radius: 50%;
    background: var(--accent-hi);
    box-shadow: 0 0 28px var(--accent), 0 0 70px #2dd4bf55;
  }
  header small { display:block; color:var(--muted); font-size:12px; margin-bottom:6px; }
  .dot::after { content:''; position:absolute; inset:-7px; border-radius:50%; border:1px solid #98ffda75; }
  @media(max-height:650px) { header small { display:none; } header p { min-height:0; } h2 { font-size:22px; } }
  .dot.jump {
    transition: left 90ms ease-out, top 90ms ease-out;
  }
  .big {
    font-size: 30px;
    font-weight: 300;
    text-align: center;
  }
  .big.small {
    font-size: 20px;
  }
  .big.soft {
    font-size: 20px;
  }
  .cycle {
    width: min(140px, 25vh);
    height: min(140px, 25vh);
    transform: rotate(-90deg);
  }
  .cycle circle {
    fill: none;
    stroke-width: 6;
  }
  .cycle .track {
    stroke: #134e4a;
  }
  .cycle .fill {
    stroke: var(--accent);
    stroke-linecap: round;
  }
  .eye {
    width: 260px;
  }
  .eye .white {
    fill: #0b1220;
    stroke: var(--accent);
    stroke-width: 4;
  }
  .eye .iris {
    fill: var(--accent);
  }
  .lids {
    transform-origin: 100px 50px;
    transform: scaleY(var(--opening));
  }
  footer {
    padding: 8px;
    font-variant-numeric: tabular-nums;
    opacity: 0.6;
  }
  .reduce .dot {
    box-shadow: none;
  }
  .reduce .dot.jump {
    transition: none;
  }
</style>
