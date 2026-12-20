<script lang="ts">
  import Card from '$lib/components/Card.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { startTraining } from '$lib/api';
  import { DISCLAIMER, EXERCISES } from '$lib/exercises/copy';
  import type { Difficulty, Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();
  const levels: { label: string; value: Difficulty }[] = [
    { label: 'Easy', value: 'easy' },
    { label: 'Auto', value: 'auto' },
    { label: 'Hard', value: 'hard' },
  ];
</script>

<h2>Eye training</h2>
<div class="cards">
  <Card label="Routines">
    <div class="row">
      <div>Mini routine in long breaks<div class="sub">Guided exercises first, then time to rest</div></div>
      <Toggle label="Mini routine in long breaks" checked={settings.trainingInLongBreaks} onchange={(v) => update({ trainingInLongBreaks: v })} />
    </div>
    <div class="row">
      <div>Daily training reminder<div class="sub">An Oasis reminder if you haven’t trained yet</div></div>
      <Toggle label="Daily training reminder" checked={settings.trainingReminder} onchange={(v) => update({ trainingReminder: v })} />
    </div>
    {#if settings.trainingReminder}
      <div class="row"><span>Remind me at</span><Slider label="training reminder hour" value={settings.trainingReminderHour} min={8} max={22} step={1} unit=":00" onchange={(v) => update({ trainingReminderHour: v })} /></div>
    {/if}
    <div class="row">
      <div>Difficulty<div class="sub">Auto gets a little longer as your streak grows</div></div>
      <Segmented options={levels} value={settings.difficulty} onchange={(v) => update({ difficulty: v })} />
    </div>
  </Card>
  <Card label="The exercises">
    {#each Object.values(EXERCISES) as e (e.title)}
      <div class="ex"><b>{e.title}</b><span>{e.explain}</span></div>
    {/each}
    <button class="primary" onclick={() => startTraining()}>Review exercises and start</button>
  </Card>
  <p class="disclaimer">{DISCLAIMER}</p>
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
  .ex {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .ex span {
    color: var(--muted);
    font-size: 12px;
  }
  .primary {
    align-self: flex-start;
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
    padding: 9px 18px;
    border-radius: 9px;
  }
  .disclaimer {
    color: var(--dim);
    font-size: 11px;
    margin: 0;
  }
</style>
