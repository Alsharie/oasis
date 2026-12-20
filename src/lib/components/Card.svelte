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
    padding: 18px 20px;
    border: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .label {
    font-size: 15px;
    font-weight: 600;
    color: var(--accent-hi);
  }
  .card :global(.row) {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
  }
  .card :global(.row .sub) {
    color: var(--dim);
    font-size: 12px;
    margin-top: 2px;
  }
</style>
