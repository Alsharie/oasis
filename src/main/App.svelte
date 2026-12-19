<script lang="ts">
  import { onMount } from 'svelte';
  import { getSettings, getSnapshot, getToday, onSnapshot, onTodayChanged, saveSettings } from '$lib/api';
  import { debounce } from '$lib/debounce';
  import type { Settings, Snapshot, TodayStats } from '$lib/types';
  import Sidebar, { type Page } from './Sidebar.svelte';
  import Breaks from './pages/Breaks.svelte';
  import General from './pages/General.svelte';
  import Overview from './pages/Overview.svelte';
  import Training from './pages/Training.svelte';
  import DryEye from './pages/DryEye.svelte';
  import Screen from './pages/Screen.svelte';
  import Workspace from './pages/Workspace.svelte';
  import EyeHealth from './pages/EyeHealth.svelte';
  import Appearance from './pages/Appearance.svelte';
  import { applyReduceMotion } from '$lib/motion';

  let page = $state<Page>('overview');
  let snap = $state<Snapshot | null>(null);
  let settings = $state<Settings | null>(null);
  let today = $state<TodayStats | null>(null);

  const save = debounce(async (s: Settings) => {
    settings = await saveSettings(s);
  }, 300);

  function update(patch: Partial<Settings>) {
    if (!settings) return;
    settings = { ...settings, ...patch };
    applyReduceMotion(settings.reduceMotion);
    save($state.snapshot(settings));
  }

  async function refreshToday() {
    today = await getToday();
  }

  onMount(() => {
    const unlisten: (() => void)[] = [];
    (async () => {
      [snap, settings] = await Promise.all([getSnapshot(), getSettings()]);
      // First run: start with the workspace checkup.
      if (!settings.workspaceDone) page = 'workspace';
      await refreshToday();
      unlisten.push(await onSnapshot((s) => (snap = s)));
      unlisten.push(await onTodayChanged(refreshToday));
    })();
    // Also catch midnight rolling over.
    const midnight = setInterval(refreshToday, 60_000);
    return () => {
      unlisten.forEach((u) => u());
      clearInterval(midnight);
    };
  });
</script>

<div class="shell">
  <Sidebar {page} onselect={(p) => (page = p)} />
  <main>
    <div class="content">
      {#if page === 'overview'}
        <Overview {snap} {today} />
      {:else if settings && page === 'breaks'}
        <Breaks {settings} {update} />
      {:else if settings && page === 'training'}
        <Training {settings} {update} />
      {:else if settings && page === 'dryeye'}
        <DryEye {settings} {update} />
      {:else if settings && page === 'screen'}
        <Screen {settings} {update} />
      {:else if settings && page === 'workspace'}
        <Workspace {settings} {update} />
      {:else if page === 'health'}
        <EyeHealth />
      {:else if settings && page === 'appearance'}
        <Appearance {settings} {update} />
      {:else if settings && page === 'general'}
        <General {settings} {update} onreset={(s) => { settings = s; applyReduceMotion(s.reduceMotion); refreshToday(); }} />
      {/if}
    </div>
    <footer>Blinkwell gives general guidance and is not a medical device.</footer>
  </main>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
  }
  main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .content {
    flex: 1;
    padding: 24px 28px;
    overflow-y: auto;
  }
  footer {
    padding: 10px 28px;
    border-top: 1px solid var(--line);
    color: var(--dim);
    font-size: 11px;
  }
</style>
