<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { getSettings, getSnapshot, onSnapshot } from '$lib/api';
  import ReminderCard from '$lib/components/ReminderCard.svelte';
  import type { Notice, Response } from '$lib/reminders';
  import type { Settings, Snapshot } from '$lib/types';
  import { playChime } from '$lib/chime';

  const id = Number(new URLSearchParams(location.search).get('id'));
  let card = $state<Notice>();
  let settings = $state<Settings>();
  let snap = $state<Snapshot|null>(null);
  let busy = $state(false);
  async function answer(action:Response) {
    if (busy) return;
    busy = true;
    try { await invoke('answer_reminder',{id,action}); }
    finally { busy = false; }
  }
  onMount(() => {
    let off: (()=>void) | undefined;
    async function load() {
      [settings,snap] = await Promise.all([getSettings(),getSnapshot()]);
      card = await invoke<Notice>('reminder_ready',{id});
      if (!card.preview && card.style.sound && settings.sounds) playChime('start',settings.wellness.tone,settings.wellness.intensity);
      if (card.kind === 'heads') off = await onSnapshot(s => snap = s);
    }
    load().catch(() => answer('dismiss'));
    return () => off?.();
  });
</script>

{#if settings && card}
  <ReminderCard {settings} {snap} {card} {busy} {answer}/>
{/if}

<style>
  :global(html), :global(body) { background:transparent !important; overflow:hidden; }
  :global(body) { padding:5px; }
</style>
