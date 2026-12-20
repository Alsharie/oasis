<script lang="ts">
  import Card from '$lib/components/Card.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();
</script>

<h2>Dry eye</h2>
<div class="cards">
  <Card label="Blink reminders">
    <div class="row">
      <div>Blink reminders<div class="sub">A soft cue in the corner — it never takes focus and clicks pass through it</div></div>
      <Toggle label="Blink reminders" checked={settings.blinkReminders} onchange={(v) => update({ blinkReminders: v })} />
    </div>
    {#if settings.blinkReminders}
      <div class="row"><span>Every</span><Slider label="blink every" value={settings.blinkEveryMin} min={5} max={30} step={1} unit="min" onchange={(v) => update({ blinkEveryMin: v })} /></div>
    {/if}
  </Card>
  <Card label="Tips">
    <ul>
      <li>You blink up to half as often while staring at a screen — that's the main cause of dry, tired eyes.</li>
      <li>Keep fans and air-conditioning from blowing at your face.</li>
      <li>If the air is dry, a humidifier near your desk helps.</li>
      <li>Drink water through the day.</li>
    </ul>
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
  ul {
    margin: 0;
    padding-left: 18px;
    color: var(--muted);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
</style>
