<script lang="ts">
  import { weekReport } from '$lib/api';
  import type { ReportDay } from '$lib/types';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import Segmented from '$lib/components/Segmented.svelte';

  let { date, tracking, change }: { date:Date; tracking:boolean; change:(tracking:boolean)=>void } = $props();
  let days = $state<ReportDay[]>([]);
  let selection = $state(6);
  let metric = $state<'active' | 'breaks' | 'glasses' | 'sessions'>('active');
  let failed = $state(false);
  let retry = $state(0);
  $effect(() => {
    date; retry;
    let stale = false;
    weekReport().then(data => {
      if (!stale) { days = data; failed = false; }
    }).catch(() => { if (!stale) failed = true; });
    return () => { stale = true; };
  });
  function time(sec:number) {
    if (!sec) return '—';
    if (sec < 60) return '<1m';
    return (sec >= 3600 ? Math.floor(sec / 3600) + 'h ' : '') + Math.floor(sec % 3600 / 60) + 'm';
  }
  const points = $derived(days.map(d => metric === 'breaks' ? d.summary.taken : d[metric]));
  const max = $derived(Math.max(1,...points));
  const selected = $derived(days[selection]);
  const total = $derived(days.reduce((sum,d) => sum + d.active,0));
  const taken = $derived(days.reduce((sum,d) => sum + d.summary.taken,0));
  const missed = $derived(days.reduce((sum,d) => sum + d.summary.skipped + d.summary.emergencyExits,0));
  const dayLabel = (d:ReportDay) => new Date(d.day*1000).toLocaleDateString(undefined,{month:'short',day:'numeric'});
</script>

<h2>Reports</h2>
{#if failed}
  <p role="alert">Couldn’t read the report. <button class="action" onclick={() => retry++}>Retry</button></p>
{:else if selected}
  <div class="summary">
    <div>Last 7 days<b>{time(total)}</b>Active time</div>
    <div>Breaks taken<b>{taken} / {taken + missed}</b>{taken + missed ? Math.round(100*taken/(taken+missed)) + '% completed' : 'No breaks yet'}</div>
    <div>Focus sessions<b>{days.reduce((sum,d) => sum + d.sessions,0)}</b>{days.reduce((sum,d) => sum + d.training,0)} training sessions</div>
  </div>
  <Card label="Daily activity">
    <Segmented options={[{label:'Screen time',value:'active'},{label:'Breaks',value:'breaks'},{label:'Water',value:'glasses'},{label:'Focus',value:'sessions'}]} value={metric} onchange={v => metric = v}/>
    {#if !points.some(Boolean)}<span class="empty">No entries yet. This chart fills in as you use Blinkwell.</span>{/if}
    <div class="chart">
      {#each days as d,i (d.day)}
        <button aria-pressed={selection === i} onclick={() => selection = i}>
          <span>{metric === 'active' ? time(points[i]) : points[i]}</span>
          <div class="track"><i style:height={points[i]*100/max+'%'}></i></div>
          {i === 6 ? 'Today' : new Date(d.day*1000).toLocaleDateString(undefined,{weekday:'short'})}
        </button>
      {/each}
    </div>
    <div aria-live="polite"><b>{dayLabel(selected)}</b> · {selected.summary.taken} taken · {selected.summary.skipped} skipped · {selected.summary.postponed} postponed · {selected.summary.emergencyExits} early exits
      <p>{time(selected.active)} active · {selected.glasses} glasses · {selected.sessions} focus sessions · {selected.training} training sessions</p>
    </div>
  </Card>
  <p>Break completion includes time-away credits and excludes postponements. Select a day to see its totals.</p>
{:else}<p>Loading activity…</p>{/if}
<Card label="Privacy">
  <div class="row">
    <div>Estimate active screen time<div class="sub">Counts time with input in the last two minutes, excluding breaks. A dash means no recorded activity. Only daily totals are saved.</div></div>
    <Toggle label="Estimate active screen time" checked={tracking} onchange={change}/>
  </div>
</Card>

<style>
  h2 { margin:0 0 16px; }
  .summary { display:grid; grid-template-columns:repeat(3,1fr); margin-bottom:14px; background:var(--card); padding:18px; border-radius:14px; color:var(--muted); font-size:12px; }
  .summary b { display:block; color:var(--text); font-size:23px; margin:4px 0; }
  .empty { font-size:13px; color:var(--muted); }
  .chart { display:grid; grid-template-columns:repeat(7,1fr); gap:4px; }
  .chart button { font-size:12px; background:transparent; color:var(--muted); padding:8px 0; border-radius:9px; }
  .chart button:hover,button[aria-pressed=true] { color:var(--text); background:#ffffff0d; }
  .track { height:92px; display:flex; align-items:flex-end; justify-content:center; margin:6px 0; border-bottom:1px solid #44526b; }
  i { width:52%; background:#667eab; border-radius:6px 6px 0 0; transition:height .24s; }
  [aria-pressed=true] i { background:var(--accent); }
  p { font-size:12px; color:var(--muted); }
  [aria-live] { font-size:13px; }
  [aria-live] p { margin:6px 0 0; }
</style>
