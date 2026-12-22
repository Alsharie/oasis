<script lang="ts">
  import { onMount } from 'svelte';
  import { Leaf, PersonStanding, GlassWater, Eye, EyeClosed, Wind, Mountain, Volume2, VolumeX, Moon, Image, SkipForward, Clock3, HeartPulse, X, CircleCheck } from '@lucide/svelte';
  import {
    logWater, emergencyExit, finishTraining, getLongBreakRoutine, getSettings, getSnapshot,
    getToday, getCheckinToday, onSnapshot, postpone, skip
  } from '$lib/api';
  import ExercisePlayer from '$lib/exercises/ExercisePlayer.svelte';
  import CheckIn from '$lib/components/CheckIn.svelte';
  import { stepAt } from '$lib/exercises/paths';
  import { ambience, playChime } from '$lib/chime';
  import { formatClock } from '$lib/format';
  import { postureTip } from '$lib/posture';
  import { createHold } from '$lib/holdKey';
  import { guideCue, type Guide } from '$lib/breakGuide';
  import type { Settings, Snapshot, Step } from '$lib/types';
  import Lake from './Lake.svelte';

  let { preview, close }: { preview?: Settings; close?: () => void } = $props();
  const primary = new URLSearchParams(location.search).has('primary');
  const modes = [['rest', 'Rest', Mountain], ['breathe', 'Breathe', Wind], ['blink', 'Blink', EyeClosed], ['relax','Relax', Leaf], ['stretch','Stretch',PersonStanding]] as const;
  let snap = $state<Snapshot | null>(null);
  let settings = $state<Settings>();
  let routine = $state<Step[]>([]);
  let tip = $state<string | null>(null);
  let sounds = $state(false);
  let audioBlocked = $state(false);
  let dim = $state(false);
  let holding = $state(false);
  let guide = $state<Guide>('rest');
  let segment = $state(0);
  let started = $state(0);
  let previewElapsed = $state(0);
  let checkin = $state<'hidden' | 'available' | 'open' | 'saved' | 'warning'>('hidden');
  let warned = $state(false);
  let training = $state<'none' | 'active' | 'saving' | 'saved'>('none');
  let error = $state('');
  let waterLogged = $state<number>();
  let pending = $state(false);

  const long = $derived(snap?.breakKind === 'long');
  const total = $derived(preview?.shortDurationSec ?? snap?.breakTotal ?? 1);
  const left = $derived(preview ? total - previewElapsed : snap?.breakSecsLeft ?? total);
  const elapsed = $derived(total - left);
  const current = $derived(training === 'active' ? stepAt(routine, elapsed) : null);
  const cue = $derived(guideCue(guide, elapsed - started + segment, long));
  const formOpen = $derived(checkin === 'open' || checkin === 'warning');
  const interactive = $derived(primary || !!preview);
  const scene = $derived(!dim && !current);

  const prefs = $derived(settings?.wellness);
  function chime(kind:'start'|'end') {
    return playChime(kind,prefs?.tone,prefs?.intensity);
  }
  $effect(() => {
    if (interactive && sounds && prefs) return ambience(prefs.ambient,prefs.intensity);
  });
  async function drink() {
    pending = true;
    try { waterLogged = (await logWater(1)).glasses; }
    catch { error = 'Couldn’t save water log.'; }
    finally { pending = false; }
  }

  function choose(value: Guide) {
    segment = 0;
    guide = value;
    started = elapsed;
    if (training === 'active') training = 'none';
  }

  function nextStretch() {
    segment = (Math.floor((elapsed - started + segment) / 12) + 1) * 12;
    started = elapsed;
  }

  // Each guide uses a different pitch for its two phases so eyes can stay off screen.
  let lastCue: boolean | null = null;
  $effect(() => {
    const next = !current && !formOpen && interactive ? cue.rising : null;
    if (next !== lastCue && lastCue !== null && next !== null && sounds && left > 5) {
      chime(next ? 'end' : 'start');
    }
    lastCue = next;
  });

  function apply(s: Settings) {
    settings = s;
    sounds = s.sounds;
    dim = s.dimBreaks;
    guide = interactive ? s.breakGuide : 'rest';
  }

  // The overlay closes at zero, so the end chime marks the last second.
  let lastSecond: number | undefined;
  $effect(() => {
    if (!interactive || !prefs || (!preview && !snap) || left === lastSecond) return;
    lastSecond = left;
    if (!sounds || left < 1 || left > 5) return;
    if (left === 1) chime('end');
    else playChime('tick', 'wood', prefs.intensity);
  });

  function update(s: Snapshot) {
    if (s.phase !== 'breaking') return;
    snap = s;
    if (training === 'active' && !current) {
      training = 'saving';
      started = elapsed;
      finishTraining('mini').then(() => training = 'saved').catch(() => {
        training = 'none';
        error = 'Couldn’t save the completed routine.';
      });
    }
  }

  async function act(action: () => Promise<void>) {
    if (preview) return;
    pending = true;
    try { await action(); }
    catch { error = 'Couldn’t end this break. Try again or hold Esc.'; }
    finally { pending = false; }
  }

  const hold = createHold(3000, () => {
    holding = false;
    act(emergencyExit);
  });
  function release() {
    holding = false;
    hold.release();
  }
  function keydown(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.repeat) return;
    if (preview) { close?.(); return; }
    holding = true;
    hold.press();
  }

  onMount(() => {
    if (preview) {
      apply(preview);
      const timer = setInterval(() => previewElapsed >= total - 1 ? close?.() : previewElapsed++, 1000);
      return () => clearInterval(timer);
    }
    let disposed = false;
    let unlisten: (() => void) | undefined;
    async function init() {
      // Keep the timer and escape route available even if optional history reads fail.
      unlisten = await onSnapshot(update);
      if (disposed) { unlisten(); return; }
      const [initial, prefs] = await Promise.all([getSnapshot(), getSettings()]);
      if (!snap) update(initial);
      apply(prefs);
      if (!primary) return;
      if (sounds && left > 5 && !chime('start')) {
        sounds = false;
        audioBlocked = true;
      }
      if (long) {
        getCheckinToday().then(entry => { if (entry === null) checkin = 'available'; }).catch(() => {});
        routine = await getLongBreakRoutine();
        if (stepAt(routine, elapsed)) training = 'active';
      } else if (prefs.postureNudges) {
        tip = postureTip((await getToday()).summary.taken);
      }
    }
    init().catch(() => { error = 'Some break features couldn’t load.'; });
    return () => { disposed = true; unlisten?.(); release(); };
  });
</script>

<svelte:window onkeydown={keydown} onkeyup={(e) => e.key === 'Escape' && release()} onblur={release}/>

<main class:dim class:compact={prefs?.compact} data-theme={prefs?.theme}>
  {#if scene}<Lake scene={prefs?.scene}/>{/if}
  <header>
    <div class="brand"><img src="/oasis.svg" width="32" height="32" alt=""/>Oasis</div>
    <span class="kind">{preview ? 'Preview' : long ? 'Long break' : 'Short break'}</span>
    <div class="tools">
      {#if interactive}
        {#if audioBlocked}<small>Click to enable sound</small>{/if}
        <button title={sounds ? 'Mute this break' : 'Enable sound cues'} aria-label="Sound cues" aria-pressed={sounds} onclick={() => {
          sounds = !sounds;
          audioBlocked = sounds && !chime('start');
          if (audioBlocked) sounds = false;
        }}>{#if sounds}<Volume2 size={19}/>{:else}<VolumeX size={19}/>{/if}</button>
      {/if}
      {#if !current}
        <button title={dim ? 'Show landscape' : 'Dim background'} aria-label="Dim background" aria-pressed={dim} onclick={() => dim = !dim}>
          {#if dim}<Image size={18}/>{:else}<Moon size={18}/>{/if}
        </button>
      {/if}
      {#if preview}<button aria-label="Close preview" onclick={close}><X size={20}/></button>{/if}
    </div>
  </header>

  <section>
    {#if current && settings}
      <div class="routine">
        <ExercisePlayer step={routine[current.index]} stepElapsed={current.stepElapsed} seen={settings.seenExercises} {prefs} sounds={sounds && left > 5} reduceMotion={settings.reduceMotion}/>
      </div>
      <div class="row">
        Exercise {current.index + 1} of {routine.length} · {formatClock(left)} left
        <button class="pill" onclick={() => choose('rest')}>Just rest</button>
      </div>
    {:else if formOpen}
      <div class="row">Daily check-in · {formatClock(left)} left
        <button class="pill" onclick={() => checkin = warned ? 'hidden' : 'available'}>Back to break</button>
      </div>
      <div class="checkin"><CheckIn compact ondone={(red) => { warned = red; checkin = red ? 'warning' : 'saved'; }}/></div>
    {:else if snap || preview}
      <div class="dial" role="timer" aria-label="Break time remaining">
        <svg viewBox="0 0 200 200" aria-hidden="true">
          <circle class="ticks" cx="100" cy="100" r="82" pathLength="60" stroke-dasharray=".12 .88"/>
          <circle class="track" cx="100" cy="100" r="94"/>
          <circle class="remaining" cx="100" cy="100" r="94" pathLength="100" stroke-dasharray="100" stroke-dashoffset={100 * elapsed / total}/>
        </svg>
        {#if guide === 'breathe'}
          <i class:expand={cue.rising}></i>
        {:else if guide === 'blink'}
          <div class="eye">{#if cue.rising}<Eye size={26}/>{:else}<EyeClosed size={26}/>{/if}</div>
        {/if}
        <b>{formatClock(left)}</b>
      </div>
      <div aria-live="polite">
        <h1>{cue.title}</h1>
        <p>{cue.detail}</p>
      </div>
      {#if guide === 'stretch'}<div class="tip">Move gently. Stop if it hurts. <button class="next" onclick={nextStretch}>Next stretch</button></div>{/if}
      {#if tip && guide === 'rest'}<div class="tip">{tip}</div>{/if}
      {#if interactive}
        <div class="modes" role="group" aria-label="Break guide">
          {#each modes as [value, label, Icon] (value)}
            <button aria-pressed={guide === value} onclick={() => choose(value)}><Icon size={17}/>{label}</button>
          {/each}
        </div>
      {/if}
      {#if training === 'saved' || checkin === 'saved'}
        <div class="tip"><CircleCheck size={16}/>{training === 'saved' ? 'Routine complete' : ''}{training === 'saved' && checkin === 'saved' ? ' · ' : ''}{checkin === 'saved' ? 'Check-in saved' : ''}</div>
      {/if}
    {/if}
  </section>

  <footer>
    {#if error}<span role="alert">{error}</span>{/if}
    {#if preview}
      <span>Preview only · Your schedule and history stay unchanged</span>
    {:else}
      <div class="actions">
        {#if checkin === 'available' && !current}
          <button class="pill" onclick={() => checkin = 'open'}><HeartPulse size={16}/>Daily check-in</button>
        {/if}
        {#if primary && long && !current && !formOpen && prefs?.hydration}
          <button class="pill" disabled={pending || waterLogged !== undefined} onclick={drink}><GlassWater size={16}/>{waterLogged !== undefined ? 'Logged · ' + waterLogged : 'Log water'}</button>
        {/if}
        {#if snap?.canDodge}
          <button class="pill" disabled={pending} onclick={() => act(postpone)}><Clock3 size={16}/>Postpone {snap.postponeMinutes} min</button>
          <button class="pill" disabled={pending} onclick={() => act(skip)}><SkipForward size={16}/>Skip</button>
        {:else if snap}
          <span>No skips or postponements left</span>
        {/if}
      </div>
      <div class="escape" class:holding>Hold <kbd>Esc</kbd> for 3 seconds to exit</div>
    {/if}
  </footer>
</main>

<style>
  main { position: fixed; inset: 0; display: grid; grid-template-rows: auto minmax(0,1fr) auto; background: #0a1428; color: #f3f8ff; text-align: center; font-size: 14px; overflow: hidden; }
  main.dim { background: #020509; color: #c9d5e2; }
  header, section, footer { position: relative; }
  header, .brand, .tools, .row, .actions, button, .modes, .tip, .escape { display: flex; align-items: center; gap: 9px; }
  header { padding: clamp(12px,3vh,32px) 3vw; }
  .brand { font-size: 18px; font-weight: 650; letter-spacing: -.4px; }
  .tip { color: var(--accent-hi); }
  .kind { border-left: 1px solid #ffffff38; margin-left: 6px; padding-left: 15px; color: #c1cfe5; }
  .tools { margin-left: auto; }
  small { color: var(--muted); }
  button { padding: 10px; border-radius: 30px; background: #ffffff0d; color: #e2ecfc; font-weight: 500; }
  button:hover { background: #ffffff24; }
  button:focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; }
  section, footer { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: clamp(12px,2.3vh,28px); }
  section { overflow-y: auto; justify-content: safe center; padding: 6px 15px; }
  .dial { flex: none; width: clamp(130px,29vmin,315px); aspect-ratio: 1; position: relative; display: grid; place-items: center; }
  .dial svg { position: absolute; width: 100%; transform: rotate(-90deg); fill: none; }
  circle { stroke-width: 3; }
  .ticks { stroke: #d6f8ff70; stroke-width: 4; }
  .track { stroke: #b1dbff2e; }
  .remaining { stroke: var(--accent); stroke-linecap: round; transition: stroke-dashoffset .5s linear; }
  .compact .dial { width:auto; aspect-ratio:auto; }
  .compact .dial svg, .compact .dial i, .compact .eye { display:none; }
  .compact .dial b { font-size:clamp(28px,4vmin,44px); color:var(--accent-hi); }
  .next { padding:4px 10px; font-size:13px; }
  .modes { flex-wrap:wrap; justify-content:center; }
  @media(max-width:840px) { .modes button { padding-inline:11px; } }
  .dial b { position: relative; font-size: clamp(30px,6.5vmin,68px); font-weight: 500; font-variant-numeric: tabular-nums; letter-spacing: -.04em; }
  .eye { position: absolute; top: 18%; color: var(--accent-hi); }
  .dial i { position: absolute; inset: 12%; border-radius: 50%; background: #59dfc02e; box-shadow: inset 0 0 26px #6eedcc55; transform: scale(.45); transition: transform 6s ease-in-out; }
  .dial i.expand { transform: scale(1); transition-duration: 4s; }
  @starting-style { .dial i.expand { transform: scale(.45); } }
  h1 { font-size: clamp(24px,4.5vmin,52px); font-weight: 600; margin: 0; letter-spacing: -.035em; }
  p { margin: 7px 0 0; color: #d4e0f4; font-size: clamp(15px,2vmin,21px); }
  .modes { padding: 5px; border-radius: 36px; border: 1px solid #ffffff25; background: #091429ab; gap: 2px; }
  .modes button { padding: 10px 18px; background: transparent; }
  .modes button:hover { background: #ffffff14; }
  .modes button[aria-pressed=true] { background: var(--accent); color: var(--accent-ink); font-weight: 600; }
  .routine { flex: 1; min-height: 215px; width: min(1100px,90vw); }
  .checkin { width: min(580px,90vw); background: #0f182eee; border: 1px solid var(--line); border-radius: 16px; overflow-y: auto; padding: 18px; text-align: left; }
  footer { padding: 12px 0 clamp(14px,3vh,34px); color: #adbed7; font-size: 13px; gap: 15px; }
  .actions { flex-wrap: wrap; justify-content: center; }
  .pill { padding: 10px 17px; border: 1px solid #ffffff24; }
  .escape { position: relative; gap: 5px; }
  kbd { font: inherit; padding: 1px 6px; border: 1px solid #ffffff40; border-radius: 5px; }
  .holding { color: white; }
  .holding::after { content:''; position: absolute; bottom: -6px; height: 3px; background: var(--accent); width: 100%; transform-origin: left; animation: fill 3s linear; }
  @keyframes fill { from { transform: scaleX(0); } }
  @media(max-height:650px) {
    section, footer { gap: 8px; }
    header { padding-block: 9px; }
    .modes button, .pill { padding-block: 7px; }
    .dial { width: 25vmin; }
    .dial b { font-size: 5.4vmin; }
    .eye { top: 12%; }
    .tip { font-size: 12px; }
  }
</style>
