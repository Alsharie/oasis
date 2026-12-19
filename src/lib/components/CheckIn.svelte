<script lang="ts">
  import { submitCheckin } from '../api';
  import { SCORES, SYMPTOMS, WARNING_SIGNS, hasWarningSign } from '../checkin';
  import DoctorNotice from './DoctorNotice.svelte';

  let { ondone, compact = false }: { ondone?: (redFlag: boolean) => void; compact?: boolean } = $props();

  let score = $state<number | null>(null);
  let picked = $state<string[]>([]);
  let result = $state<'ok' | 'doctor' | 'error' | null>(null);
  let busy = $state(false);

  function toggle(id: string) {
    picked = picked.includes(id) ? picked.filter((p) => p !== id) : [...picked, id];
  }

  const hasWarning = $derived(hasWarningSign(picked));

  async function submit() {
    // The doctor message comes from the answers themselves, before and whatever the save does.
    const red = hasWarning;
    if (red) result = 'doctor';
    busy = true;
    try {
      // A warning sign alone is enough to submit — never block the doctor message on a missing score.
      await submitCheckin(score ?? 3, picked);
      if (!red) result = 'ok';
      ondone?.(red);
    } catch {
      if (!red) result = 'error';
    } finally {
      busy = false;
    }
  }
</script>

{#if result === 'doctor'}
  <DoctorNotice />
{:else if result === 'error'}
  <p class="thanks">Couldn't save your check-in — please try again later.</p>
{:else if result === 'ok'}
  <p class="thanks">Thanks — saved for today.</p>
{:else}
  <div class="form" class:compact>
    <p class="q">How do your eyes feel?</p>
    <div class="scores">
      {#each SCORES as label, i (label)}
        <button class:on={score === i + 1} onclick={() => (score = i + 1)}>
          <b>{i + 1}</b><span>{label}</span>
        </button>
      {/each}
    </div>
    <div class="group">
      <span class="lbl">Anything else? (optional)</span>
      <div class="chips">
        {#each SYMPTOMS as s (s.id)}
          <button class:on={picked.includes(s.id)} onclick={() => toggle(s.id)}>{s.label}</button>
        {/each}
      </div>
    </div>
    <div class="group">
      <span class="lbl">Warning signs</span>
      <div class="chips warn">
        {#each WARNING_SIGNS as s (s.id)}
          <button class:on={picked.includes(s.id)} onclick={() => toggle(s.id)}>{s.label}</button>
        {/each}
      </div>
    </div>
    <button class="submit" disabled={busy || (score === null && !hasWarning)} onclick={submit}>Save</button>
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
  .scores b {
    font-size: 18px;
    color: var(--text);
  }
  .scores span {
    font-size: 10.5px;
  }
  .scores button.on {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .scores button.on b {
    color: var(--accent-ink);
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .lbl {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--dim);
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
