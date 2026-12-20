<script lang="ts">
  import '$lib/theme.css';
  import { onMount } from 'svelte';
  import { isTauri } from '@tauri-apps/api/core';
  import { getSettings } from '$lib/api';
  import { applyReduceMotion } from '$lib/motion';
  let { children } = $props();
  // Every window (main, overlays, training, blink cue) applies the setting on open.
  onMount(async () => {
    if (isTauri()) applyReduceMotion((await getSettings()).reduceMotion);
  });
</script>

{@render children()}
