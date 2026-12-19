<script lang="ts">
  import type { Snippet } from 'svelte';
  let { label, children }: { label: string; children: Snippet } = $props();
</script>

<section class="card">
  <div class="label">{label}</div>
  {@render children()}
</section>

<style>
  .card {
    background: var(--card);
    border-radius: 12px;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .label {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--dim);
  }
  .card :global(.row) {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
  }
  .card :global(.row .sub) {
    color: var(--dim);
    font-size: 11px;
    margin-top: 2px;
  }
</style>
