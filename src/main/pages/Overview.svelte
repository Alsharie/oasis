<script lang="ts">
  import { Coffee, Play, Pause, ChevronDown, Flame, CircleCheck, HeartPulse, ScanEye, Timer, CalendarDays } from '@lucide/svelte';
  import CheckIn from '$lib/components/CheckIn.svelte';
  import DoctorNotice from '$lib/components/DoctorNotice.svelte';
  import { checkinView, SCORES } from '$lib/checkin';
  import { pause, resume, startTraining, takeBreakNow, type Checkin } from '$lib/api';
  import { formatClock } from '$lib/format';
  import type { Snapshot, TodayStats } from '$lib/types';

  let { snap, today, checkin, date }: {
    snap: Snapshot | null; today: TodayStats | null; checkin: Checkin | null | undefined; date: Date
  } = $props();
  const resting = $derived(snap?.phase === 'breaking');
  const paused = $derived(snap?.phase === 'paused');
  const seconds = $derived(resting ? snap?.breakSecsLeft : snap?.secsToNext);
  const duration = $derived(resting ? snap?.breakTotal : snap?.nextInterval);
  const summary = $derived(today?.summary);
  const finished = $derived(summary ? summary.taken + summary.skipped + summary.emergencyExits : 0);
  const label = $derived.by(() => {
    if (!snap) return 'Loading timer…';
    if (resting) return snap.breakKind === 'long' ? 'Long break remaining' : 'Short break remaining';
    if (paused) return snap.pausedUntil ? 'Paused until ' + new Date(snap.pausedUntil * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) : 'Paused';
    if (snap.phase === 'held') return 'Waiting for call or full screen to end';
    return snap.nextKind === 'long' ? 'Next long break in' : 'Next short break in';
  });
  let busy = $state(false);
  let error = $state(false);
  async function run(action: () => Promise<void>) {
    busy = true;
    error = false;
    try { await action(); } catch { error = true; } finally { busy = false; }
  }
</script>

<header>
  <h2>Overview</h2>
  <span><CalendarDays size={15}/>{date.toLocaleDateString(undefined, { weekday: 'long', month: 'short', day: 'numeric' })}</span>
</header>
<section class="scene">
  <div class="label"><Timer size={17}/>{label}</div>
  <div class="clock" role="timer">{seconds == null ? '––:––' : formatClock(seconds)}</div>
  <div class="track"><div style:width={duration ? Math.max(0, 100 - (seconds ?? 0) * 100 / duration) + '%' : '0%'}></div></div>
  <div class="actions">
    {#if paused}
      <button class="action primary" disabled={busy} onclick={() => run(resume)}><Play size={16}/>Resume breaks</button>
    {:else}
      <button class="action primary" disabled={busy || !snap || resting} onclick={() => run(takeBreakNow)}><Coffee size={16}/>{resting ? 'On break' : 'Take break now'}</button>
      <label class="action"><Pause size={15}/>Pause <ChevronDown size={14}/>
        <select aria-label="Pause breaks" disabled={busy || !snap || resting} onchange={(e) => {
          const value = Number(e.currentTarget.value);
          e.currentTarget.selectedIndex = 0;
          run(() => pause(value || undefined));
        }}>
          <option disabled selected>Pause breaks</option>
          <option value="15">15 minutes</option>
          <option value="30">30 minutes</option>
          <option value="60">1 hour</option>
          <option value="120">2 hours</option>
          <option value="0">Until 6 AM</option>
        </select>
      </label>
    {/if}
  </div>
</section>
{#if error}<p role="alert">Couldn’t complete that action. Try again.</p>{/if}
<div class="heading">
  <h3>Today</h3>
  <button class="train" disabled={busy || resting || !snap} onclick={() => run(startTraining)}><ScanEye size={16}/>Train now</button>
</div>
<div class="stats">
  <div><span><CircleCheck size={17} color="var(--accent)"/>Breaks taken</span>
    <b>{summary?.taken ?? '–'}</b> / {finished}
  </div>
  <div title="60% breaks taken · 20% training today · 20% how your eyes feel">
    <span><HeartPulse size={17} color="var(--violet)"/>Eye score</span>
    <b>{today?.eyeScore ?? '–'}</b> / 100
  </div>
  <div><span><Flame size={17} color="#ffb880"/>Training streak</span>
    <b>{today?.streak ?? '–'}</b> {today?.streak === 1 ? 'day' : 'days'}{#if today?.trainedToday} ✓{/if}
  </div>
</div>

<section class="checkin">
  {#if checkinView(checkin) === 'doctor'}
    <DoctorNotice />
  {:else if checkin}
    <span><CircleCheck size={18} color="var(--accent)"/>Daily check-in saved · {SCORES[checkin.score - 1]}</span>
  {:else if checkin === null}
    <CheckIn compact />
  {:else}
    Loading daily check-in…
  {/if}
</section>

<style>
  header, .heading, span, .actions, .label, .train { display: flex; align-items: center; gap: 8px; }
  header, .heading { justify-content: space-between; margin-bottom: 16px; }
  h2, h3 { margin: 0; }
  h3 { font-size: 17px; font-weight: 600; }
  span { color: var(--muted); font-size: 13px; }
  .label { font-weight: 500; color: #dee6ff; }
  .clock { font-size: 52px; line-height: 1.28; font-weight: 600; font-variant-numeric: tabular-nums; letter-spacing: -2px; }
  .track { height: 4px; border-radius: 4px; background: #ffffff30; width: 215px; margin: 4px 0 20px; }
  .track div { background: var(--accent); height: 100%; border-radius: inherit; }
  label { position: relative; }
  label:has(select:disabled) { opacity: .55; }
  label:has(select:enabled):hover { background: #415175; }
  label:focus-within { outline: 2px solid var(--accent); outline-offset: 3px; }
  select { position: absolute; inset: 0; width: 100%; opacity: 0; cursor: pointer; }
  .heading { margin: 17px 0 10px; }
  .train { font-size: 13px; font-weight: 600; background: transparent; color: var(--accent-hi); padding: 5px 0; }
  .stats, .checkin { background: var(--card); border: 1px solid var(--line); border-radius: 14px; padding: 16px 20px; }
  .stats { display: grid; grid-template-columns: repeat(3, 1fr); color: var(--dim); font-size: 13px; }
  .stats div + div { border-left: 1px solid var(--line); padding-left: 14%; }
  .stats span { margin-bottom: 5px; }
  b { font-size: 24px; color: var(--text); font-weight: 600; }
  .checkin { margin-top: 16px; }
</style>
