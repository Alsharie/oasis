<script lang="ts">
  import { onMount } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { getScreenStatus, kelvinRgb, type ScreenStatus } from '$lib/api';
  import type { Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();
  let status = $state<ScreenStatus | null>(null);
  let swatch = $state('rgb(255,255,255)');

  onMount(async () => (status = await getScreenStatus()));
  $effect(() => {
    const k = settings.eveningKelvin;
    const b = settings.eveningBrightness / 100;
    kelvinRgb(k).then(([r, g, bl]) => {
      const c = (v: number) => Math.round(235 * v * b);
      swatch = `rgb(${c(r)}, ${c(g)}, ${c(bl)})`;
    });
  });
</script>

<h2>Screen &amp; light</h2>
<div class="cards">
  {#if status && !status.supported}
    <div class="note warn">Your display didn't accept colour changes, so warmth and dimming are off for now.</div>
  {/if}
  {#if status?.nightLight && settings.screenWarmth}
    <div class="note">Windows Night Light is also on — use one of them so the screen isn't double-warmed.</div>
  {/if}
  <Card label="Evening">
    <div class="row">
      <div>Warmer, dimmer screen in the evening<div class="sub">Mainly protects your sleep; fades over 30 minutes</div></div>
      <Toggle label="Evening warmth" checked={settings.screenWarmth} onchange={(v) => update({ screenWarmth: v })} />
    </div>
    {#if settings.screenWarmth}
      <div class="row"><span>Evening starts</span><Slider label="evening hour" value={settings.eveningHour} min={16} max={23} step={1} unit=":00" onchange={(v) => update({ eveningHour: v })} /></div>
      <div class="row"><span>Morning</span><Slider label="morning hour" value={settings.morningHour} min={4} max={11} step={1} unit=":00" onchange={(v) => update({ morningHour: v })} /></div>
      <div class="row"><span>Evening colour</span><Slider label="evening kelvin" value={settings.eveningKelvin} min={3400} max={6500} step={100} unit="K" onchange={(v) => update({ eveningKelvin: v })} /></div>
      <div class="row"><span>Evening brightness</span><Slider label="evening brightness" value={settings.eveningBrightness} min={70} max={100} step={5} unit="%" onchange={(v) => update({ eveningBrightness: v })} /></div>
      <div class="row">
        <span>Preview</span>
        <div class="preview"><div class="sw day">Day</div><div class="sw" style="background: {swatch}">Evening</div></div>
      </div>
    {/if}
  </Card>
  <Card label="Room light">
    <p class="tip">Keep the room roughly as bright as your screen. A bright screen in a dark room — or a window glaring behind it — makes your eyes work harder.</p>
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
  .note {
    background: #134e4a55;
    color: var(--accent-hi);
    padding: 10px 14px;
    border-radius: 10px;
    font-size: 12px;
  }
  .note.warn {
    background: #7c2d1255;
    color: #fdba74;
  }
  .preview {
    display: flex;
    gap: 8px;
  }
  .sw {
    width: 92px;
    height: 44px;
    border-radius: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11px;
    color: #1e293b;
    font-weight: 600;
  }
  .sw.day {
    background: rgb(235, 235, 235);
  }
  .tip {
    margin: 0;
    color: var(--muted);
  }
</style>
