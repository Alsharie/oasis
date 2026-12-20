<script lang="ts">
  import { submitCheckin } from '../api';
  import { SCORES, SYMPTOMS, WARNING_SIGNS, hasWarningSign } from '../checkin';
  import DoctorNotice from './DoctorNotice.svelte';

  let { ondone, compact = false }: { ondone?: (redFlag: boolean) => void; compact?: boolean } = $props();

  let score = $state<number | null>(null);
  let picked = $state<string[]>([]);
  let result = $state<'ok' | 'doctor' | null>(null);
  let failed = $state(false);
  let busy = $state(false);

  let form = $state<HTMLDivElement>();
  function rate(value: number) {
    if (score === null) form?.scrollIntoView({ block: 'nearest' });
    score = value;
  }

  function reveal(node: HTMLElement) {
    node.scrollIntoView({ block: 'nearest' });
  }

  function toggle(id: string) {
    picked = picked.includes(id) ? picked.filter((p) => p !== id) : [...picked, id];
  }

  const hasWarning = $derived(hasWarningSign(picked));

  async function submit() {
    // The doctor message comes from the answers themselves, before and whatever the save does.
    const red = hasWarning;
    if (red) result = 'doctor';
    failed = false;
    busy = true;
    try {
      // A warning sign alone is enough to submit — never block the doctor message on a missing score.
      await submitCheckin(score ?? 3, picked);
      if (!red) result = 'ok';
      ondone?.(red);
    } catch {
      failed = true;
    } finally {
      busy = false;
    }
  }
</script>

{#if result === 'doctor'}
  <DoctorNotice />
  {#if failed}<button class="submit" disabled={busy} onclick={submit}>Retry saving check-in</button>{/if}
{:else if result === 'ok'}
  <p class="thanks">Thanks — saved for today.</p>
{:else}
  <div class="form" class:compact bind:this={form}>
    <div class="question"><p class="q">How do your eyes feel?</p>{#if compact}<span>Daily check-in</span>{/if}</div>
    <div class="scores">
      {#each SCORES as label, i (label)}
        <button disabled={busy} aria-pressed={score === i + 1} class:on={score === i + 1} onclick={() => rate(i + 1)}>
          <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" aria-hidden="true">
            <circle cx="12" cy="12" r="10"/>
            <path d={i === 4 ? 'M7 10q1.5-3 3 0m4 0q1.5-3 3 0' : 'M8.5 9v1m7-1v1'}/>
            <path d={`M8 ${16-i*.75} q4 ${(i-2)*2} 8 0`}/>
          </svg>
          <span>{i + 1} · {label}</span>
        </button>
      {/each}
    </div>
    <div class="group">
      <span class="lbl">Anything else? (optional)</span>
      <div class="chips">
        {#each SYMPTOMS as s (s.id)}
          <button disabled={busy} aria-pressed={picked.includes(s.id)} class:on={picked.includes(s.id)} onclick={() => toggle(s.id)}>{s.label}</button>
        {/each}
      </div>
    </div>
    <div class="group">
      <span class="lbl">Warning signs</span>
      <div class="chips warn">
        {#each WARNING_SIGNS as s (s.id)}
          <button disabled={busy} aria-pressed={picked.includes(s.id)} class:on={picked.includes(s.id)} onclick={() => toggle(s.id)}>{s.label}</button>
        {/each}
      </div>
    </div>
    {#if hasWarning}<div use:reveal><DoctorNotice /></div>{/if}
    {#if failed}<p role="alert">Couldn’t save your check-in. Try again.</p>{/if}
    <button class="submit" disabled={busy || (score === null && !hasWarning)} onclick={submit}>{busy ? 'Saving…' : 'Save check-in'}</button>
  </div>
{/if}

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .q {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }
  .scores {
    display: flex;
    gap: 6px;
  }
  .scores button {
    flex: 1;
    background: var(--bg);
    border-radius: 10px;
    padding: 8px 4px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    color: var(--muted);
  }
  .question { display: flex; align-items: center; justify-content: space-between; color: var(--dim); font-size: 12px; }
  .q { color: var(--text); }
  .scores span { font-size: 12px; }
  .scores button { gap: 5px; background: #242e44; }
  .scores button:nth-child(1) svg { color: #ffa2a6; }
  .scores button:nth-child(2) svg { color: #ffb885; }
  .scores button:nth-child(3) svg { color: #edd18a; }
  .scores button:nth-child(4) svg { color: #91d9d5; }
  .scores button:nth-child(5) svg { color: #6ee7b7; }
  .scores button.on {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .scores button.on svg {
    color: var(--accent-ink);
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .lbl {
    font-size: 12px;
    color: var(--muted);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chips button {
    background: var(--bg);
    color: var(--muted);
    padding: 5px 11px;
    border-radius: 999px;
    font-size: 12px;
  }
  .chips button.on {
    background: #134e4a;
    color: var(--accent-hi);
  }
  .chips.warn button.on {
    background: #7f1d1d;
    color: #fecaca;
  }
  .submit {
    align-self: flex-start;
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
    padding: 9px 22px;
    border-radius: 9px;
  }
  .submit:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .compact .scores button {
    padding: 6px 2px;
  }
  .thanks {
    margin: 0;
    color: var(--accent-hi);
  }
</style>
