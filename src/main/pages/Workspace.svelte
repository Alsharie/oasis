<script lang="ts">
  import { Check, ArrowLeft, ArrowRight, Circle, ListChecks } from '@lucide/svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Settings } from '$lib/types';

  let { settings, update, overview, customize }: { customize: () => void; overview: () => void; settings: Settings; update: (p: Partial<Settings>) => void } = $props();

  const STEPS = [
    { title: 'Screen at arm’s length', why: 'About 50–70 cm away. Closer than that keeps your focusing muscle working hard all day.' },
    { title: 'Top of the screen at or slightly below eye level', why: 'Looking slightly down keeps more of your eye covered by the lid, so it dries out less — and it’s easier on your neck.' },
    { title: 'No bright window behind or in front of the screen', why: 'Glare and big brightness differences make your eyes keep re-adjusting. Put windows to the side.' },
    { title: 'Room light roughly as bright as the screen', why: 'A bright screen in a dark room is tiring. Add a lamp in the evening.' },
    { title: 'Editor font big enough that you don’t lean in', why: 'If you lean toward the screen to read, bump the font size up one or two steps.' },
    { title: 'No fan or air-conditioning blowing at your face', why: 'Moving air dries your eyes quickly, especially when you blink less.' },
  ];

  const i = $derived(settings.workspaceStep);
  const pending = $derived(settings.workspacePending);
  function answer(done: boolean) {
    const rest = pending.filter(n => n !== i);
    const last = i === STEPS.length - 1;
    update({
      workspacePending: done ? rest : [...rest, i],
      workspaceStep: last ? 0 : i + 1,
      workspaceDone: last
    });
  }
</script>

<header>
  <h2>Workspace</h2>
  <button class="link" onclick={overview}>{settings.workspaceDone ? 'Go to overview' : 'Continue later'} <ArrowRight size={16}/></button>
</header>
{#if !settings.workspaceDone}
  <section class="setup">
    <div class="caption"><ListChecks size={18}/> Workspace checkup <span>{i + 1} of {STEPS.length}</span></div>
    <div class="steps">{#each STEPS as _, n (n)}<i class:on={n <= i}></i>{/each}</div>
    <div class="detail">
      <div aria-live="polite">
        <h3>{STEPS[i].title}</h3>
        <p>{STEPS[i].why}</p>
      </div>
      <div class="desk" aria-hidden="true">
        <div class="monitor"></div>
        <div class="cup"></div>
      </div>
    </div>
    <div class="actions">
      <button class="action primary" onclick={() => answer(true)}><Check size={16}/>Done</button>
      <button class="action" onclick={() => answer(false)}>Not yet</button>
      {#if i > 0}<button class="link" onclick={() => update({ workspaceStep: i - 1 })}><ArrowLeft size={15}/>Back</button>{/if}
    </div>
  </section>
{:else}
  <section class="setup">
    <div class="caption"><ListChecks size={18}/> Checkup complete</div>
    {#if pending.length}
      <h3>Still to fix</h3>
      <p>Select an item when you’ve fixed it.</p>
      {#each pending as n (n)}
        <button class="link task" onclick={() => update({ workspacePending: pending.filter(x => x !== n) })}>
          <Circle size={16}/>{STEPS[n].title}
        </button>
      {/each}
    {:else}
      <h3>Your setup looks good</h3>
      <p>Run the checkup again whenever you move desks.</p>
    {/if}
    <button class="action" onclick={() => update({ workspaceDone: false, workspaceStep: 0 })}>Run checkup again</button>
  </section>
{/if}
{#if settings.workspaceDone || i === 0}
  <div class="onboarding">
    <Card label={settings.workspaceDone ? 'Choose your routine' : 'Getting started'}>
      <div class="row">
        <div>Preview a break<div class="sub">Try the guides and sounds in Appearance. You can close the preview at any time.</div></div>
        <button class="action" onclick={customize}>Try it</button>
      </div>
      <div class="row">
        <div>Water reminders<div class="sub">Set a personal goal in Focus &amp; water.</div></div>
        <Toggle label="Water reminders" checked={settings.wellness.hydration} onchange={hydration => update({wellness:{...settings.wellness,hydration}})}/>
      </div>
      <div class="row">
        <div>Estimate active screen time<div class="sub">Reports keep daily totals on this computer. No app names or typed content are saved.</div></div>
        <Toggle label="Estimate active screen time" checked={settings.wellness.tracking} onchange={tracking => update({wellness:{...settings.wellness,tracking}})}/>
      </div>
    </Card>
  </div>
{/if}
<Card label="Posture">
  <div class="row">
    <div>Posture tips in breaks<div class="sub">Every third short break adds a one-line reminder</div></div>
    <Toggle label="Posture tips" checked={settings.postureNudges} onchange={(v) => update({ postureNudges: v })} />
  </div>
</Card>

<style>
  .onboarding { margin-bottom:16px; }
  header, .actions, .caption, .link, .detail { display: flex; align-items: center; gap: 10px; }
  header, .detail { justify-content: space-between; margin-bottom: 18px; }
  h2, p { margin: 0; }
  .setup { background: linear-gradient(115deg,#1c263b,#242842); border: 1px solid #353e5d; padding: 24px; border-radius: 18px; margin-bottom: 16px; }
  .caption { color: var(--accent-hi); font-weight: 600; }
  span, .actions .link { margin-left: auto; }
  .steps { display: flex; gap: 6px; margin: 16px 0 8px; }
  i { height: 4px; border-radius: 5px; flex: 1; background: #414b67; }
  .on { background: var(--accent); }
  h3 { margin: 18px 0 10px; font-size: 21px; letter-spacing: -.4px; line-height: 1.25; }
  p { color: var(--muted); line-height: 1.55; margin-bottom: 16px; max-width: 45ch; }
  .link { background: none; color: var(--muted); padding: 7px 0; font-size: 13px; }
  .task { text-align: left; color: var(--text); }
  .task:hover { color: var(--accent); }
  .task + .action { margin-top: 16px; }
  .desk { flex: 0 0 36%; position: relative; border-bottom: 4px solid #707cb0; border-radius: 3px; margin: 25px 0; }
  .monitor { position: relative; margin: auto auto 26px; width: 76%; aspect-ratio: 1.6; background: url(/dusk.svg) right center / cover; border: 6px solid #10162b; border-radius: 8px; box-shadow: 0 0 0 2px #606797, 0 0 45px #8286f738; }
  .monitor::before,.monitor::after,.cup::after { content:''; position: absolute; left: 42%; width: 16%; height: 22px; bottom: -30px; background: #606797; }
  .monitor::after { left: 30%; width: 40%; bottom: -32px; height: 5px; border-radius: 4px; background: #9eaada; }
  .cup { position: absolute; bottom: 0; right: 3%; width: 26px; height: 26px; border-radius: 2px 2px 7px 7px; background: #70d5c6; }
  .cup::after { left: 80%; bottom: 5px; background: none; border: 4px solid #70d5c6; width: 10px; height: 10px; border-radius: 50%; }
</style>
