<script lang="ts">
  import { onMount } from 'svelte';
  import { type Checkin, focusAction, logWater, onWellness, getCheckinToday, getSettings, getSnapshot, getToday, onSnapshot, onTodayChanged, saveSettings } from '$lib/api';
  import { debounce } from '$lib/debounce';
  import type { Preferences, Wellness, Settings, Snapshot, TodayStats } from '$lib/types';
  import Sidebar, { type Page } from './Sidebar.svelte';
  import Reminders from './pages/Reminders.svelte';
  import { listen } from '@tauri-apps/api/event';
  import Focus from './pages/Focus.svelte';
  import Reports from './pages/Reports.svelte';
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

  let live = $state<Wellness>({focusLeft:0, focusTotal:0, recovery:false, paused:false, waiting:false,
    outside:false, meeting:false, adapted:false, dry:false, glasses:0, sessions:0});
  let feedback = $state('');
  let feedbackTimer: ReturnType<typeof setTimeout>;
  function notify(text:string) {
    feedback = text;
    clearTimeout(feedbackTimer);
    feedbackTimer = setTimeout(() => feedback = '', 2600);
  }
  function change(patch:Partial<Preferences>) {
    if (settings) update({wellness:{...settings.wellness,...patch}});
  }
  async function water(delta:1|-1) {
    try {
      live = await logWater(delta);
      notify('Water today · ' + live.glasses + ' glasses');
    } catch { notify('Couldn’t update water log.'); }
  }
  async function run(action:Parameters<typeof focusAction>[0]) {
    try {
      if (action === 'start' && settings) {
        const version = ++revision;
        const data = $state.snapshot(settings);
        const flush = writes.then(() => saveSettings(data));
        writes = flush.then(() => {}, () => {});
        const saved = await flush;
        if (revision === version) { settings = saved; failed = false; }
      }
      live = await focusAction(action);
    } catch { notify('Couldn’t update focus timer. Try again.'); }
  }
  function select(p:Page) {
    page = p;
    content.scrollTop = 0;
  }
  function shortcut(e:KeyboardEvent) {
    if (!settings || !e.altKey || e.ctrlKey || e.repeat || document.querySelector('dialog[open]')) return;
    const keys:Record<string, Page> = { Digit1:'overview', Digit2:'focus', Digit3:'reports' };
    if (keys[e.code]) select(keys[e.code]);
    else if (e.code === 'KeyW') water(1);
    else return;
    e.preventDefault();
  }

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
      unlisten.push(await listen<Page>('oasis://navigate',e => {
        document.querySelector<HTMLDialogElement>('dialog[open]')?.close();
        select(e.payload);
      }));
      unlisten.push(await onWellness(data => live = data));
    })().catch(() => { startupError = true; });
    // Also catch midnight rolling over.
    const midnight = setInterval(refreshToday, 60_000);
    return () => {
      unlisten.forEach((u) => u());
      clearInterval(midnight);
      clearTimeout(feedbackTimer);
    };
  });
</script>

<svelte:window onkeydown={shortcut}/>
<div class="shell" data-theme={settings?.wellness.theme}>
  <Sidebar {page} {snap} outside={live.outside} onselect={select} />
  <main>
    <div class="content" bind:this={content}>
      {#if loadError}<p role="alert">Couldn’t load today’s history. <button class="action" onclick={refreshToday}>Retry</button></p>{/if}
      {#if failed}<p role="alert">Settings couldn’t be saved. <button class="action" onclick={() => update({})}>Retry</button></p>{/if}
      {#if startupError}
        <h2>Couldn’t connect to Oasis</h2>
        <p>Open Oasis from the Windows app or retry the connection.</p>
        <button class="action primary" onclick={() => location.reload()}>Retry</button>
      {:else if page === 'overview'}
        <Overview {live} {water} openFocus={() => select('focus')} {settings} {snap} {today} {checkin} {date} />
      {:else if settings && page === 'focus'}
        <Focus prefs={settings.wellness} {change} {live} {water} {run}/>
      {:else if settings && page === 'reports'}
        <Reports {date} tracking={settings.wellness.tracking} change={tracking => change({tracking})}/>
      {:else if settings && page === 'reminders'}
        <Reminders {settings} {live} {snap} {update}/>
      {:else if settings && page === 'breaks'}
        <Breaks {settings} {update} {change} {live}/>
      {:else if settings && page === 'training'}
        <Training {settings} {update} />
      {:else if settings && page === 'dryeye'}
        <DryEye {settings} {update} />
      {:else if settings && page === 'screen'}
        <Screen {settings} {update} />
      {:else if settings && page === 'workspace'}
        <Workspace {settings} {update} overview={() => select('overview')} customize={() => select('appearance')} />
      {:else if page === 'health'}
        <EyeHealth today={checkin} {date} />
      {:else if settings && page === 'appearance'}
        <Appearance {settings} {update} {change} />
      {:else if settings && page === 'general'}
        <General {settings} {update} onreset={(s) => { revision++; failed = false; settings = s; applyReduceMotion(s.reduceMotion); refreshToday(); }} />
      {/if}
    </div>
    {#if feedback}<div class="toast" role="status">{feedback}</div>{/if}
    <footer>Oasis gives general guidance and is not a medical device.</footer>
  </main>
</div>

<style>
  .toast { position:fixed; bottom:42px; left:50%; transform:translateX(-50%); background:var(--accent); color:var(--accent-ink); border-radius:10px; padding:10px 18px; font-weight:600; pointer-events:none; }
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
