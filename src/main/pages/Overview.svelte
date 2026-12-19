<script lang="ts">
  import { onMount } from 'svelte';
  import Ring from '$lib/components/Ring.svelte';
  import CheckIn from '$lib/components/CheckIn.svelte';
  import DoctorNotice from '$lib/components/DoctorNotice.svelte';
  import { checkinView } from '$lib/checkin';
  import { getCheckinToday, onTodayChanged, pause, resume, startTraining, takeBreakNow } from '$lib/api';
  import { formatClock } from '$lib/format';
  import type { Snapshot, TodayStats } from '$lib/types';

  let { snap, today }: { snap: Snapshot | null; today: TodayStats | null } = $props();

  const sub = $derived.by(() => {
    if (!snap) return '';
    if (snap.phase === 'breaking') return 'on break';
    if (snap.phase === 'paused') return 'paused';
    if (snap.phase === 'held') return 'waiting for call to end';
    return snap.nextKind === 'long' ? 'next long break' : 'next break';
  });
  const progress = $derived(snap ? 1 - snap.secsToNext / snap.nextInterval : 0);
  let checkin = $state<'loading' | 'form' | 'doctor' | 'summary'>('loading');
  // Refreshed whenever today changes (also from a check-in in a break overlay),
  // so a stale form can't overwrite a warning-sign answer.
  async function loadCheckin() {
    checkin = checkinView(await getCheckinToday());
  }
  onMount(() => {
    loadCheckin();
    const off = onTodayChanged(loadCheckin);
    return () => off.then((f) => f());
  });

  const finished = $derived(
    today ? today.summary.taken + today.summary.skipped + today.summary.emergencyExits : 0,
  );
</script>

<h2>Overview</h2>
<div class="hero">
  <Ring {progress} label={formatClock(snap?.secsToNext ?? 0)} {sub} />
  <div class="stats">
    <div class="stat">
      <span>Breaks today</span>
      <b class="teal">{today?.summary.taken ?? 0} / {finished}</b>
    </div>
    <div class="stat" title="60% breaks taken · 20% training today · 20% how your eyes feel">
      <span>Eye score</span>
      <b class="violet">{today?.eyeScore ?? 100}</b>
    </div>
    <div class="stat">
      <span>Training streak</span>
      <b>{today?.streak ?? 0} <small>{today?.streak === 1 ? 'day' : 'days'}</small>{#if today?.trainedToday}<em> · done today</em>{/if}</b>
    </div>
  </div>
</div>
<div class="actions">
  <button class="primary" onclick={() => startTraining()}>Train now</button>
  <button disabled={snap?.phase === 'breaking'} onclick={() => takeBreakNow()}>Take break now</button>
  {#if snap?.phase === 'paused'}
    <button onclick={() => resume()}>Resume</button>
  {:else}
    <button disabled={snap?.phase === 'breaking'} onclick={() => pause(60)}>Pause 1h</button>
  {/if}
</div>

{#if checkin === 'doctor'}
  <section class="checkin"><DoctorNotice /></section>
{:else if checkin === 'form'}
  <section class="checkin">
    <div class="label">Daily check-in</div>
    <CheckIn compact />
  </section>
{/if}

<style>
  .checkin {
    margin-top: 22px;
    background: var(--card);
    border-radius: 12px;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .checkin .label {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--dim);
  }
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
  .hero {
    display: flex;
    gap: 22px;
    align-items: center;
  }
  .stats {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .stat {
    background: var(--card);
    border-radius: 12px;
    padding: 12px 16px;
    color: var(--muted);
    font-size: 12px;
  }
  .stat b {
    display: block;
    font-size: 26px;
    margin-top: 4px;
    font-variant-numeric: tabular-nums;
  }
  .stat small {
    font-size: 13px;
    color: var(--muted);
    font-weight: 400;
  }
  .stat em {
    font-size: 12px;
    font-style: normal;
    color: var(--accent);
    font-weight: 400;
  }
  .teal {
    color: var(--accent);
  }
  .violet {
    color: var(--violet);
  }
  .actions {
    display: flex;
    gap: 12px;
    margin-top: 22px;
  }
  .actions button {
    flex: 1;
    padding: 11px;
    border-radius: 10px;
    background: var(--card);
  }
  .actions .primary {
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
    box-shadow: 0 0 18px #2dd4bf40;
  }
  .actions button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
