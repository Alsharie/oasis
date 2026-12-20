<script module lang="ts">
  import { LayoutGrid, Timer, ScanEye, Droplet, Moon, Monitor, HeartPulse, Palette, Settings, Eye } from '@lucide/svelte';
  import type { Snapshot } from '$lib/types';
  import { formatClock } from '$lib/format';
  const items = [
    ['overview', LayoutGrid, 'Overview'], ['breaks', Timer, 'Breaks'],
    ['training', ScanEye, 'Eye training'], ['dryeye', Droplet, 'Dry eye'],
    ['screen', Moon, 'Screen & light'], ['workspace', Monitor, 'Workspace'],
    ['health', HeartPulse, 'Eye health'], ['appearance', Palette, 'Appearance'],
    ['general', Settings, 'General']
  ] as const;
  export type Page = typeof items[number][0];
</script>

<script lang="ts">
  let { page, snap, onselect }: { page: Page; snap: Snapshot | null; onselect: (p: Page) => void } = $props();
</script>

<nav aria-label="Main">
  <div class="brand"><Eye size={29} strokeWidth={2.4}/> Blinkwell</div>
  {#each items as [id, Icon, label] (id)}
    {#if id === 'appearance'}<hr/>{/if}
    <button aria-current={page === id ? 'page' : undefined} onclick={() => onselect(id)}>
      <Icon size={18} strokeWidth={1.8}/>{label}
    </button>
  {/each}
  {#if snap}
    <button class="status" onclick={() => onselect('overview')}>
      <i class:idle={snap.phase === 'paused' || snap.phase === 'held'}></i>
      {#if snap.phase === 'paused'}Paused
      {:else if snap.phase === 'held'}On hold
      {:else if snap.phase === 'breaking'}Resting <b>{formatClock(snap.breakSecsLeft ?? 0)}</b>
      {:else}Next break <b>{formatClock(snap.secsToNext)}</b>{/if}
    </button>
  {/if}
</nav>

<style>
  nav { width: clamp(176px, 21vw, 218px); flex-shrink: 0; background: var(--bg-deep); border-right: 1px solid var(--line); padding: 0 12px 14px; display: flex; flex-direction: column; gap: 4px; overflow: auto; }
  .brand, button { display: flex; gap: 12px; align-items: center; }
  .brand { font-weight: 650; font-size: 20px; letter-spacing: -.7px; padding: 23px 10px; gap: 8px; }
  .brand :global(svg) { color: var(--accent); }
  button { background: none; padding: 11px 13px; border-radius: 10px; color: var(--muted); font-weight: 500; }
  button:hover { background: var(--card); color: var(--text); }
  button[aria-current] { background: #193a40; color: var(--accent-hi); font-weight: 600; }
  hr { width: 88%; border: none; border-top: 1px solid var(--line); margin: 10px auto; }
  .status { margin-top: auto; font-size: 12px; padding: 10px 7px; gap: 7px; flex-wrap: wrap; }
  b { margin-left: auto; color: var(--text); font-variant-numeric: tabular-nums; }
  i { width: 7px; height: 7px; background: var(--accent); border-radius: 50%; }
  i.idle { background: #ffbf83; }
  @media(max-height:570px) { button { padding-block: 8px; } .brand { padding-block: 16px; } }
</style>
