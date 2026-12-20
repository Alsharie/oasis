<script lang="ts" generics="const T">
  let {
    options,
    value,
    onchange,
  }: { options: { label: string; value: T }[]; value: T; onchange: (v: T) => void } = $props();
</script>

<div class="seg">
  {#each options as o (o.label)}
    <button aria-pressed={o.value === value} class:on={o.value === value} onclick={() => onchange(o.value)}>{o.label}</button>
  {/each}
</div>

<style>
  .seg {
    display: flex;
    background: var(--bg);
    border-radius: 9px;
    padding: 3px;
  }
  button {
    background: none;
    padding: 5px 12px;
    border-radius: 7px;
    color: var(--muted);
    font-size: 12px;
  }
  button.on {
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }
</style>
