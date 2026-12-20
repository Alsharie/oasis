<script lang="ts">
  import { onMount } from 'svelte';
  import { type Checkin, getCheckinToday, getSettings, getSnapshot, getToday, onSnapshot, onTodayChanged, saveSettings } from '$lib/api';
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

  let content: HTMLDivElement;
  let failed = $state(false);
  let startupError = $state(false);
  let revision = 0;
  let writes = Promise.resolve();
  const save = debounce((s: Settings, version: number) => {
    writes = writes.then(async () => {
      if (version !== revision) return;
      try {
        const saved = await saveSettings(s);
        if (version === revision) settings = saved;
      } catch {
        if (version === revision) failed = true;
      }
    });
  }, 300);

  function update(patch: Partial<Settings>) {
    if (!settings) return;
    settings = { ...settings, ...patch };
    applyReduceMotion(settings.reduceMotion);
    failed = false;
    save($state.snapshot(settings), ++revision);
  }

  let date = $state(new Date());
  let checkin = $state<Checkin | null | undefined>();
  let request = 0;
  let loadError = $state(false);
  async function refreshToday() {
    const id = ++request;
    try {
      const [stats, entry] = await Promise.all([getToday(), getCheckinToday()]);
      if (id !== request) return;
      today = stats;
      date = new Date();
      checkin = entry;
      loadError = false;
    } catch {
      if (id === request) loadError = true;
    }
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
    })().catch(() => { startupError = true; });
    // Also catch midnight rolling over.
    const midnight = setInterval(refreshToday, 60_000);
    return () => {
      unlisten.forEach((u) => u());
      clearInterval(midnight);
    };
  });
</script>

<div class="shell">
  <Sidebar {page} {snap} onselect={(p) => { page = p; content.scrollTop = 0; }} />
  <main>
    <div class="content" bind:this={content}>
      {#if loadError}<p role="alert">Couldn’t load today’s history. <button class="action" onclick={refreshToday}>Retry</button></p>{/if}
      {#if failed}<p role="alert">Settings couldn’t be saved. <button class="action" onclick={() => update({})}>Retry</button></p>{/if}
      {#if startupError}
        <h2>Couldn’t connect to Blinkwell</h2>
        <p>Open Blinkwell from the Windows app or retry the connection.</p>
        <button class="action primary" onclick={() => location.reload()}>Retry</button>
      {:else if page === 'overview'}
        <Overview {snap} {today} {checkin} {date} />
      {:else if settings && page === 'breaks'}
        <Breaks {settings} {update} />
      {:else if settings && page === 'training'}
        <Training {settings} {update} />
      {:else if settings && page === 'dryeye'}
        <DryEye {settings} {update} />
      {:else if settings && page === 'screen'}
        <Screen {settings} {update} />
      {:else if settings && page === 'workspace'}
        <Workspace {settings} {update} overview={() => (page = "overview")} />
      {:else if page === 'health'}
        <EyeHealth today={checkin} {date} />
      {:else if settings && page === 'appearance'}
        <Appearance {settings} {update} />
      {:else if settings && page === 'general'}
        <General {settings} {update} onreset={(s) => { revision++; failed = false; settings = s; applyReduceMotion(s.reduceMotion); refreshToday(); }} />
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
    width: 100%;
    max-width: 980px;
    margin-inline: auto;
    padding: 22px clamp(18px, 3vw, 36px);
    overflow-y: auto;
  }
  footer {
    text-align: center;
    padding: 9px;
    border-top: 1px solid var(--line);
    color: var(--dim);
    font-size: 11px;
  }
</style>
