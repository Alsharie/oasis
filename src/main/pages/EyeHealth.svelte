<script lang="ts">
  import Card from '$lib/components/Card.svelte';
  import CheckIn from '$lib/components/CheckIn.svelte';
  import DoctorNotice from '$lib/components/DoctorNotice.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import TrendChart from '$lib/components/TrendChart.svelte';
  import { getCheckinSeries, type Checkin } from '$lib/api';
  import { SCORES, SYMPTOMS, checkinView } from '$lib/checkin';

  let { today, date }: { today: Checkin | null | undefined; date: Date } = $props();
  let days = $state(7);
  let series = $state<(number | null)[]>([]);

  const labels = $derived(
    series.map((_, i) => {
      const d = new Date(date);
      d.setDate(d.getDate() - (series.length - 1 - i));
      return days <= 7 ? d.toLocaleDateString(undefined, { weekday: 'short' }) : `${d.getDate()}/${d.getMonth() + 1}`;
    }),
  );

  $effect(() => {
    date;
    let stale = false;
    getCheckinSeries(days).then((s) => { if (!stale) series = s; });
    return () => { stale = true; };
  });
</script>

<h2>Eye health</h2>
<div class="cards">
  <Card label="Today's check-in">
    {#if checkinView(today) === 'loading'}
      <p class="muted">Loading…</p>
    {:else if checkinView(today) === 'doctor'}
      <DoctorNotice />
    {:else if today}
      <p>You said your eyes feel <b class="score">{today.score} · {SCORES[today.score - 1]}</b>{today.symptoms.length ? ` — ${today.symptoms.map(id => SYMPTOMS.find(s => s.id === id)?.label ?? id).join(', ')}` : ''}.</p>
    {:else}
      <CheckIn />
    {/if}
  </Card>
  <Card label="How your eyes have felt">
    <div class="row">
      <span class="muted">Daily score, 1 (very sore) to 5 (great)</span>
      <Segmented options={[{ label: '7 days', value: 7 }, { label: '30 days', value: 30 }]} value={days} onchange={(v) => (days = v)} />
    </div>
    <TrendChart {series} {labels} />
  </Card>
  <Card label="Eye exams">
    <p class="muted">Get your eyes checked by an optometrist or eye doctor every year or two — sooner if anything changes. If you're over 40, ask about glasses for computer distance.</p>
  </Card>
</div>

<style>
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  p {
    margin: 0;
  }
  .muted {
    color: var(--muted);
  }
  .score {
    color: var(--accent-hi);
  }
</style>
