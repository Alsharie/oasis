<script lang="ts">
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();
</script>

<h2>Appearance</h2>
<Card label="Motion">
  <div class="row">
    <div>Reduce motion<div class="sub">Turns off glows, pulses and transitions everywhere. Exercise dots still move — the exercises need it.</div></div>
    <Toggle label="Reduce motion" checked={settings.reduceMotion} onchange={(v) => update({ reduceMotion: v })} />
  </div>
</Card>

<style>
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
</style>
