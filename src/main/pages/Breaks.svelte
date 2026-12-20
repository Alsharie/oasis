<script lang="ts">
  import Card from '$lib/components/Card.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();
  const limits = [0, 1, 2, 3].map((n) => ({ label: String(n), value: n }));
</script>

<h2>Breaks</h2>
<div class="cards">
  <Card label="Short break · 20-20-20">
    <div class="row"><span>Every</span><Slider label="short interval" value={settings.shortIntervalMin} min={5} max={60} step={5} unit="min" onchange={(v) => update({ shortIntervalMin: v })} /></div>
    <div class="row"><span>Lasts</span><Slider label="short duration" value={settings.shortDurationSec} min={10} max={60} step={5} unit="sec" onchange={(v) => update({ shortDurationSec: v })} /></div>
  </Card>
  <Card label="Long break">
    <div class="row"><span>Every</span><Slider label="long interval" value={settings.longIntervalMin} min={30} max={180} step={10} unit="min" onchange={(v) => update({ longIntervalMin: v })} /></div>
    <div class="row"><span>Lasts</span><Slider label="long duration" value={settings.longDurationMin} min={1} max={15} step={1} unit="min" onchange={(v) => update({ longDurationMin: v })} /></div>
  </Card>
  <Card label="Overlay">
    <div class="row"><span>Skips or postponements in a row</span><Segmented options={limits} value={settings.postponeLimit} onchange={(v) => update({ postponeLimit: v })} /></div>
    {#if settings.postponeLimit > 0}
      <div class="row"><span>Postpone for</span><Slider label="Postpone for" value={settings.postponeMinutes} min={1} max={Math.min(15, settings.shortIntervalMin)} step={1} unit="min" onchange={(v) => update({ postponeMinutes: v })} /></div>
    {/if}
    <div class="row">
      <div>Pause when I'm away<div class="sub">2 min away counts as a break</div></div>
      <Toggle label="Pause when away" checked={settings.pauseWhenAway} onchange={(v) => update({ pauseWhenAway: v })} />
    </div>
    <div class="row"><span>Don't interrupt full-screen apps &amp; calls</span><Toggle label="Don't interrupt full-screen apps and calls" checked={settings.respectFullscreen} onchange={(v) => update({ respectFullscreen: v })} /></div>
    <div class="row"><span>Heads-up 30 s before a break</span><Toggle label="Heads-up before a break" checked={settings.headsUp} onchange={(v) => update({ headsUp: v })} /></div>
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
</style>
