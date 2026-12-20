<script lang="ts">
  import { clearCustomChime } from '$lib/chime';
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { ask, save as saveDialog } from '@tauri-apps/plugin-dialog';
  import { exportCsv, resetAllData } from '$lib/api';
  import type { Settings } from '$lib/types';

  let {
    settings,
    update,
    onreset,
  }: { settings: Settings; update: (p: Partial<Settings>) => void; onreset: (s: Settings) => void } = $props();
  let note = $state('');

  async function exportHistory() {
    const day = new Date().toISOString().slice(0, 10);
    const path = await saveDialog({ defaultPath: `blinkwell-history-${day}.csv`, filters: [{ name: 'CSV', extensions: ['csv'] }] });
    if (!path) return;
    try {
      await exportCsv(path);
      note = 'History exported.';
    } catch (e) {
      note = `Couldn't export: ${e}`;
    }
  }

  async function reset() {
    const ok = await ask('Delete all history and reset settings?', { title: 'Blinkwell', kind: 'warning', okLabel: 'Delete', cancelLabel: 'Cancel' });
    if (!ok) return;
    try {
      onreset(await resetAllData());
      clearCustomChime();
      note = 'All data deleted and settings reset.';
    } catch (error) {
      note = String(error);
    }
  }
  let version = $state('');
  onMount(async () => (version = await getVersion()));
</script>

<h2>General</h2>
<Card label="App">
  <div class="row"><span>Start with Windows</span><Toggle label="Start with Windows" checked={settings.startWithWindows} onchange={(v) => update({ startWithWindows: v })} /></div>
  <div class="row"><span>Sounds</span><Toggle label="Sounds" checked={settings.sounds} onchange={(v) => update({ sounds: v })} /></div>
</Card>
<div class="gap"></div>
<Card label="Your data">
  <div class="row">
    <div>Export history<div class="sub">Breaks, training, check-ins and daily activity as CSV</div></div>
    <button onclick={exportHistory}>Export history (CSV)</button>
  </div>
  <div class="row">
    <div>Reset<div class="sub">Deletes all history and puts every setting back to default</div></div>
    <button class="danger" onclick={reset}>Delete all data…</button>
  </div>
  {#if note}<p class="note" role="status">{note}</p>{/if}
</Card>
<div class="gap"></div>
<Card label="Keyboard shortcuts">
  <div class="row">Overview · Focus &amp; water · Reports <kbd>Alt + 1 / 2 / 3</kbd></div>
  <div class="row">Log a glass in the main window <kbd>Alt + W</kbd></div>
  <div class="row">Exit a break <kbd>Hold Esc for 3 seconds</kbd></div>
</Card>
<p class="version">Version {version} · Everything stays on this computer.</p>

<style>
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
  .gap {
    height: 12px;
  }
  button {
    background: var(--bg);
    padding: 8px 14px;
    border-radius: 9px;
    white-space: nowrap;
  }
  .danger {
    color: #fca5a5;
  }
  .note {
    margin: 0;
    font-size: 12px;
    color: var(--accent-hi);
  }
  .version {
    color: var(--dim);
    font-size: 11px;
    margin-top: 14px;
  }
</style>
