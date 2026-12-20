<script lang="ts">
  import { onMount } from 'svelte';
  import { Play, Pause, RotateCcw, ScanEye, CircleCheck, Volume2, VolumeX } from '@lucide/svelte';
  import { finishTraining, getFullSession, getSettings, getToday, onSnapshot, getSnapshot } from '$lib/api';
  import { playChime } from '$lib/chime';
  import ExercisePlayer from '$lib/exercises/ExercisePlayer.svelte';
  import { EXERCISES } from '$lib/exercises/copy';
  import { stepAt } from '$lib/exercises/paths';
  import { formatClock } from '$lib/format';
  import type { Exercise, Preferences, Snapshot, Step } from '$lib/types';

  type Stage = 'intro' | 'running' | 'paused' | 'saving' | 'done' | 'failed';
  let stage = $state<Stage>('intro');
  let steps = $state<Step[]>([]);
  let prefs = $state<Preferences>();
  let seen = $state<Exercise[]>([]);
  let sounds = $state(false);
  let reduceMotion = $state(false);
  let streak = $state(0);
  let elapsed = $state(0);
  let blocked = $state(false);
  let timer: ReturnType<typeof setInterval> | undefined;
  const total = $derived(steps.reduce((a, s) => a + s.secs, 0));
  const current = $derived(stepAt(steps, elapsed));

  function pause() {
    clearInterval(timer);
    stage = 'paused';
  }

  function observe(s: Snapshot) {
    blocked = s.phase === 'breaking';
    if (blocked && stage === 'running') pause();
  }

  onMount(() => {
    const off = onSnapshot(observe);
    Promise.all([getFullSession(), getSettings(), getToday(), getSnapshot()]).then(([session, settings, today, snap]) => {
      steps = session;
      prefs = settings.wellness;
      seen = settings.seenExercises;
      sounds = settings.sounds;
      reduceMotion = settings.reduceMotion;
      streak = today.streak;
      observe(snap);
    }).catch(() => stage = 'failed');
    return () => { clearInterval(timer); off.then(fn => fn()); };
  });

  function start() {
    if (blocked || !steps.length) return;
    stage = 'running';
    const t0 = performance.now() - elapsed * 1000;
    if (sounds) playChime('start',prefs?.tone,prefs?.intensity);
    timer = setInterval(async () => {
      elapsed = (performance.now() - t0) / 1000;
      if (elapsed >= total) {
        clearInterval(timer);
        stage = 'saving';
        if (sounds) playChime('end',prefs?.tone,prefs?.intensity);
        try {
          streak = await finishTraining('full');
          stage = 'done';
        } catch {
          stage = 'failed';
        }
      }
    }, 200);
  }
</script>

<main data-theme={prefs?.theme}>
  <header>
    <span><ScanEye size={22} color="var(--accent)"/>Eye training</span>
    <button aria-label="Sound cues" aria-pressed={sounds} onclick={() => sounds = !sounds}>
      {#if sounds}<Volume2 size={18}/>{:else}<VolumeX size={18}/>{/if}
    </button>
  </header>
  {#if stage === 'intro'}
    <section>
      <h1>Guided session</h1>
      <p>{steps.length ? steps.length + ' exercises · ' + formatClock(total) : 'Loading exercises…'}</p>
      <ol>
        {#each steps as s, i (s.exercise)}
          <li><span>{i + 1}</span>{EXERCISES[s.exercise].title}<time>{formatClock(s.secs)}</time></li>
        {/each}
      </ol>
      <button class="primary" disabled={blocked || !steps.length} onclick={start}><Play size={16}/>{blocked ? 'Break in progress' : 'Start session'}</button>
      <p>Training streak · {streak} {streak === 1 ? 'day' : 'days'}</p>
    </section>
  {:else if (stage === 'running' || stage === 'paused') && current}
    <div class="progress">
      {#each steps as s, i (s.exercise)}
        <div><i style:width={(i < current.index ? 100 : i === current.index ? current.stepElapsed / s.secs * 100 : 0) + '%'}></i></div>
      {/each}
    </div>
    {#if stage === 'paused'}
      <section>
        <h1>Session paused</h1>
        <p>{EXERCISES[steps[current.index].exercise].title} · {Math.ceil(steps[current.index].secs - current.stepElapsed)} seconds left</p>
        <button class="primary" disabled={blocked} onclick={start}><Play size={16}/>{blocked ? 'Break in progress' : 'Resume session'}</button>
        <button onclick={() => { elapsed = 0; stage = 'intro'; }}><RotateCcw size={16}/>Start over</button>
      </section>
    {:else}
      <div class="stage">
        <ExercisePlayer {prefs} step={steps[current.index]} stepElapsed={current.stepElapsed} {seen} {sounds} {reduceMotion} />
      </div>
    {/if}
    <footer>
      <p>Exercise {current.index + 1} of {steps.length} · {formatClock(Math.ceil(total - elapsed))} left</p>
      {#if stage === 'running'}<button onclick={pause}><Pause size={16}/>Pause</button>{/if}
    </footer>
  {:else if stage === 'done'}
    <section>
      <CircleCheck size={56} color="var(--accent)"/>
      <h1>Session complete</h1>
      <p>{formatClock(total)} of training · {streak} {streak === 1 ? 'day' : 'days'} in a row</p>
      <p>You can close this window now.</p>
    </section>
  {:else if stage === 'saving'}
    <section>Saving session…</section>
  {:else}
    <section role="alert">{steps.length ? 'Session complete. Couldn’t save your progress.' : 'Couldn’t load exercises. Close the window and try again.'}</section>
  {/if}
</main>

<style>
  main { height: 100vh; overflow-y: auto; background: radial-gradient(ellipse at top,#1e334b,#0c1425 80%); display: flex; flex-direction: column; padding: 14px 24px; }
  header, footer, button, span, li { display: flex; align-items: center; gap: 9px; }
  header, footer { justify-content: space-between; font-weight: 600; font-size: 15px; }
  section { margin: auto; width: min(400px,100%); display: flex; flex-direction: column; gap: 12px; align-items: center; }
  button { color: var(--text); background: #ffffff12; border-radius: 10px; padding: 10px 15px; font-weight: 600; }
  button:hover { filter: brightness(1.2); }
  button:disabled { opacity: .55; cursor: default; }
  .primary { background: var(--accent); color: var(--accent-ink); padding: 11px 28px; font-size: 15px; }
  h1, p, ol { margin: 0; }
  p { color: var(--muted); font-size: 14px; font-weight: 400; font-variant-numeric: tabular-nums; }
  ol { padding: 6px 18px; width: 100%; border-radius: 16px; background: #0a122288; }
  li { font-size: 14px; padding: clamp(5px,1.6vh,12px) 2px; }
  li + li { border-top: 1px solid var(--line); }
  li span { width: 18px; color: var(--dim); }
  time { margin-left: auto; color: var(--accent-hi); font-variant-numeric: tabular-nums; }
  .progress { display: flex; gap: 6px; margin: 12px 0 20px; }
  .progress div { flex: 1; height: 4px; background: #ffffff26; border-radius: 5px; overflow: hidden; }
  i { display: block; height: 100%; background: var(--accent); }
  .stage { flex: 1; min-height: 280px; }
</style>
