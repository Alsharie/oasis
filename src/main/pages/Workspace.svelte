<script lang="ts">
  import { untrack } from 'svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Settings } from '$lib/types';

  let { settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void } = $props();

  const STEPS = [
    { title: 'Screen at arm’s length', why: 'About 50–70 cm away. Closer than that keeps your focusing muscle working hard all day.' },
    { title: 'Top of the screen at or slightly below eye level', why: 'Looking slightly down keeps more of your eye covered by the lid, so it dries out less — and it’s easier on your neck.' },
    { title: 'No bright window behind or in front of the screen', why: 'Glare and big brightness differences make your eyes keep re-adjusting. Put windows to the side.' },
    { title: 'Room light roughly as bright as the screen', why: 'A bright screen in a dark room is tiring. Add a lamp in the evening.' },
    { title: 'Editor font big enough that you don’t lean in', why: 'If you lean toward the screen to read, bump the font size up one or two steps.' },
    { title: 'No fan or air-conditioning blowing at your face', why: 'Moving air dries your eyes quickly, especially when you blink less.' },
  ];

  let i = $state(0);
  let notYet = $state<number[]>([]);
  // Start the checkup only if it was never finished (read once, on open).
  let running = $state(untrack(() => !settings.workspaceDone));

  function answer(done: boolean) {
    if (!done && !notYet.includes(i)) notYet = [...notYet, i];
    if (done) notYet = notYet.filter((n) => n !== i);
    if (i < STEPS.length - 1) {
      i++;
    } else {
      running = false;
      update({ workspaceDone: true });
    }
  }

  function restart() {
    i = 0;
    notYet = [];
    running = true;
  }
</script>

<h2>Workspace</h2>
<div class="cards">
  {#if running}
    <Card label={`Workspace checkup · ${i + 1} of ${STEPS.length}`}>
      <div class="dots">{#each STEPS as _, n (n)}<i class:on={n === i} class:done={n < i}></i>{/each}</div>
      <h3>{STEPS[i].title}</h3>
      <p class="why">{STEPS[i].why}</p>
      <div class="acts">
        <button class="primary" onclick={() => answer(true)}>Done</button>
        <button onclick={() => answer(false)}>Not yet</button>
      </div>
    </Card>
  {:else}
    <Card label="Workspace checkup">
      {#if notYet.length}
        <p>Still to fix:</p>
        <div class="chips">{#each notYet as n (n)}<span>{STEPS[n].title}</span>{/each}</div>
      {:else}
        <p class="good">Your setup looks good. Run the checkup again whenever you move desks.</p>
      {/if}
      <button class="primary self" onclick={restart}>Run the checkup again</button>
    </Card>
  {/if}
  <Card label="Posture">
    <div class="row">
      <div>Posture tips in breaks<div class="sub">Every third short break adds a one-line reminder</div></div>
      <Toggle label="Posture tips" checked={settings.postureNudges} onchange={(v) => update({ postureNudges: v })} />
    </div>
  </Card>
</div>

<style>
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
  h3 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .why,
  p {
    margin: 0;
    color: var(--muted);
  }
  .good {
    color: var(--accent-hi);
  }
  .dots {
    display: flex;
    gap: 6px;
  }
  .dots i {
    width: 28px;
    height: 4px;
    border-radius: 4px;
    background: #334155;
  }
  .dots i.done {
    background: #2dd4bf88;
  }
  .dots i.on {
    background: var(--accent);
  }
  .acts {
    display: flex;
    gap: 10px;
  }
  .acts button,
  .self {
    padding: 9px 18px;
    border-radius: 9px;
    background: var(--bg);
  }
  .primary {
    background: var(--accent) !important;
    color: var(--accent-ink);
    font-weight: 600;
  }
  .self {
    align-self: flex-start;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chips span {
    background: #7c2d1240;
    color: #fdba74;
    padding: 4px 10px;
    border-radius: 999px;
    font-size: 12px;
  }
</style>
