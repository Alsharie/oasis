<script lang="ts">
  import { onMount } from 'svelte';
  import { finishTraining, getFullSession, getSettings, getToday } from '$lib/api';
  import { playChime } from '$lib/chime';
  import ExercisePlayer from '$lib/exercises/ExercisePlayer.svelte';
  import { DISCLAIMER, EXERCISES } from '$lib/exercises/copy';
  import { stepAt } from '$lib/exercises/paths';
  import { formatClock } from '$lib/format';
  import type { Exercise, Step } from '$lib/types';

  type Stage = 'intro' | 'running' | 'done';
  let stage = $state<Stage>('intro');
  let steps = $state<Step[]>([]);
  let seen = $state<Exercise[]>([]);
  let sounds = $state(false);
  let reduceMotion = $state(false);
  let streak = $state(0);
  let elapsed = $state(0);
  let timer: ReturnType<typeof setInterval> | undefined;

  const total = $derived(steps.reduce((a, s) => a + s.secs, 0));
  const current = $derived(stepAt(steps, elapsed));

  onMount(() => {
    (async () => {
      const [session, settings, today] = await Promise.all([getFullSession(), getSettings(), getToday()]);
      steps = session;
      seen = settings.seenExercises;
      sounds = settings.sounds;
      reduceMotion = settings.reduceMotion;
      streak = today.streak;
    })();
    return () => clearInterval(timer);
  });

  function start() {
    stage = 'running';
    const t0 = performance.now();
    if (sounds) playChime('start');
    timer = setInterval(async () => {
      elapsed = (performance.now() - t0) / 1000;
      if (elapsed >= total) {
        clearInterval(timer);
        if (sounds) playChime('end');
        streak = await finishTraining('full');
        stage = 'done';
      }
    }, 250);
  }
</script>

<main class:reduce={reduceMotion}>
  {#if stage === 'intro'}
    <section class="center">
      <div class="glow"></div>
      <h1>5-minute eye training</h1>
      <p class="muted">Six short exercises. Sit back, keep your head still, and follow along.</p>
      <ol>
        {#each steps as s (s.exercise)}
          <li><span>{EXERCISES[s.exercise].title}</span><span class="muted">{s.secs}s</span></li>
        {/each}
      </ol>
      <button class="primary" disabled={!steps.length} onclick={start}>Start</button>
      <p class="streak">Training streak: <b>{streak} {streak === 1 ? 'day' : 'days'}</b></p>
      <p class="disclaimer">{DISCLAIMER}</p>
    </section>
  {:else if stage === 'running' && current}
    <div class="progress">
      {#each steps as s, i (s.exercise)}
        <i class:done={i < current.index} class:on={i === current.index}></i>
      {/each}
    </div>
    <div class="player">
      <ExercisePlayer step={steps[current.index]} stepElapsed={current.stepElapsed} {seen} {sounds} {reduceMotion} />
    </div>
    <p class="muted foot">Exercise {current.index + 1} of {steps.length} · {formatClock(total - elapsed)} left</p>
  {:else if stage === 'done'}
    <section class="center">
      <div class="glow"></div>
      <h1>Done — nice work</h1>
      <p class="streak big">Training streak: <b>{streak} {streak === 1 ? 'day' : 'days'}</b></p>
      <p class="muted">Close this window whenever you like.</p>
    </section>
  {/if}
</main>

<style>
  main {
    position: fixed;
    inset: 0;
    background: var(--overlay-bg);
    color: #ccfbf1;
    display: flex;
    flex-direction: column;
    padding: 22px;
  }
  .center {
    margin: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    text-align: center;
    max-width: 480px;
  }
  .glow {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--accent-hi);
    box-shadow: 0 0 30px var(--accent);
  }
  .reduce .glow {
    box-shadow: none;
  }
  h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 600;
  }
  .muted {
    color: #ccfbf1aa;
    margin: 0;
  }
  ol {
    list-style: none;
    padding: 0;
    margin: 6px 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  li {
    display: flex;
    justify-content: space-between;
    background: #ffffff0d;
    padding: 7px 12px;
    border-radius: 8px;
  }
  .primary {
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
    padding: 11px 36px;
    border-radius: 10px;
    font-size: 15px;
    box-shadow: 0 0 18px #2dd4bf55;
  }
  .primary:disabled {
    opacity: 0.5;
  }
  .streak b {
    color: var(--violet);
  }
  .streak.big {
    font-size: 18px;
  }
  .disclaimer {
    font-size: 11px;
    color: var(--dim);
  }
  .progress {
    display: flex;
    gap: 6px;
    justify-content: center;
    margin-bottom: 10px;
  }
  .progress i {
    width: 44px;
    height: 4px;
    border-radius: 4px;
    background: #ffffff1a;
  }
  .progress i.done {
    background: #2dd4bf88;
  }
  .progress i.on {
    background: var(--accent);
  }
  .player {
    flex: 1;
  }
  .foot {
    text-align: center;
    font-size: 12px;
  }
</style>
