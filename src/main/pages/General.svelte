<script lang="ts">
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();
  let version = $state('');
  onMount(async () => (version = await getVersion()));
</script>

<h2>General</h2>
<Card label="App">
  <div class="row"><span>Start with Windows</span><Toggle label="Start with Windows" checked={settings.startWithWindows} onchange={(v) => update({ startWithWindows: v })} /></div>
  <div class="row"><span>Sounds</span><Toggle label="Sounds" checked={settings.sounds} onchange={(v) => update({ sounds: v })} /></div>
</Card>
<p class="version">Version {version}</p>

<style>
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
  .version {
    color: var(--dim);
    font-size: 11px;
    margin-top: 14px;
  }
</style>
