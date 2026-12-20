<script lang="ts">
  import { Play, Pause, Square, GlassWater, Plus, Minus, Timer } from '@lucide/svelte';
  import { focusAction } from '$lib/api';
  import { formatClock } from '$lib/format';
  import type { Preferences, Wellness } from '$lib/types';
  import Card from '$lib/components/Card.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import Toggle from '$lib/components/Toggle.svelte';

  let { prefs, change, live, water, run }: {
    prefs: Preferences; change: (patch: Partial<Preferences>) => void; live: Wellness;
    water: (delta: 1 | -1) => void; run: (action: Parameters<typeof focusAction>[0]) => void;
  } = $props();
  const active = $derived(live.focusLeft > 0);
  const mode = $derived(live.recovery ? 'Recovery' : 'Focus');
  const state = $derived(live.paused ? 'Paused' : live.waiting ? 'On hold' : active ? 'Running' : 'Ready');
</script>

<h2>Focus & water</h2>
<div class="grid">
  <section class="timer">
    <div class="row"><span><Timer size={18}/>{mode}</span>{state}</div>
    <strong role="timer">{formatClock(active ? live.focusLeft : prefs.focusMinutes * 60)}</strong>
    <progress value={active ? live.focusTotal - live.focusLeft : 0} max={live.focusTotal || 1}></progress>
    <div class="buttons">
      {#if active}
        <button class="action primary" onclick={() => run(live.paused ? 'resume' : 'pause')}>
          {#if live.paused}<Play size={15}/>Resume{:else}<Pause size={15}/>Pause{/if}
        </button>
        <button class="action" onclick={() => run('stop')}><Square size={14}/>End</button>
      {:else}
        <button class="action primary" onclick={() => run('start')}><Play size={15}/>Start focus</button>
      {/if}
    </div>
    <small>{live.sessions} focus {live.sessions === 1 ? 'session' : 'sessions'} today</small>
  </section>
  <section>
    <div class="row"><span><GlassWater size={18}/>Water</span>{live.glasses >= prefs.goal ? 'Goal met' : 'Today'}</div>
    <strong>{live.glasses}<small> / {prefs.goal} glasses</small></strong>
    <div class="meter">{#each Array(prefs.goal) as _, i}<i class:filled={i < live.glasses}></i>{/each}</div>
    <div class="buttons">
      <button class="action primary" onclick={() => water(1)}><Plus size={16}/>Log glass</button>
      <button class="action" disabled={!live.glasses} aria-label="Remove one glass" onclick={() => water(-1)}><Minus size={16}/></button>
    </div>
    <small>Alt + W logs a glass in the main window</small>
  </section>
</div>
<p>{live.waiting && !live.paused ? 'Waiting for you to return or for the interruption to end.' : 'Focus pauses during breaks, detected meetings and time away. Eye breaks stay on. Recovery starts automatically.'}</p>
<Card label="Next Pomodoro session">
  <div class="row">Focus<Slider label="Focus duration" value={prefs.focusMinutes} min={1} max={120} step={1} unit="min" onchange={focusMinutes => change({focusMinutes})}/></div>
  <div class="row">Recovery<Slider label="Recovery duration" value={prefs.restMinutes} min={1} max={30} step={1} unit="min" onchange={restMinutes => change({restMinutes})}/></div>
</Card>
<div class="gap"></div>
<Card label="Hydration">
  <div class="row">Personal goal<Slider label="Daily glasses" value={prefs.goal} min={1} max={20} step={1} unit="glasses" onchange={goal => change({goal})}/></div>
  <div class="row"><div>Water reminders<div class="sub">Only during active time outside focus sessions, until you reach your goal</div></div>
    <Toggle label="Water reminders" checked={prefs.hydration} onchange={hydration => change({hydration})}/></div>
  {#if prefs.hydration}
    <div class="row">Remind every<Slider label="Water reminder interval" value={prefs.waterEvery} min={15} max={180} step={5} unit="min" onchange={waterEvery => change({waterEvery})}/></div>
  {/if}
</Card>

<style>
  h2 { margin: 0 0 16px; }
  .grid { display:grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  section { padding: clamp(14px,2vw,22px); border: 1px solid #334361; border-radius: 16px; background: linear-gradient(145deg,#1e3349,#18233b); }
  .timer { background: linear-gradient(135deg,#183942,#172335); }
  .row, span, .buttons, .meter { display:flex; align-items:center; gap: 8px; }
  .row { justify-content:space-between; }
  section .row { font-size: 12px; color: var(--muted); }
  span { color: var(--accent-hi); font-weight:600; font-size:15px; }
  strong { font-variant-numeric:tabular-nums; display:block; font-size: 40px; letter-spacing:-1px; margin:10px 0; }
  small,p { color:var(--muted); font-size:12px; font-weight:400; letter-spacing:normal; }
  .meter, progress { height: 7px; width:100%; display:flex; gap:4px; border:0; accent-color:var(--accent); }
  progress { appearance:none; border-radius:6px; overflow:hidden; }
  progress::-webkit-progress-bar { background:#38505f; }
  progress::-webkit-progress-value { background:var(--accent); }
  i { flex:1; background:#41536d; height:100%; border-radius:3px; }
  .filled { background:#86d9ff; }
  .buttons { margin:18px 0 10px; }
  p { margin:14px 2px; line-height:1.55; }
  .gap { height:14px; }
</style>
