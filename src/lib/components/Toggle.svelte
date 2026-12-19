<script lang="ts">
  let { checked, onchange, label = 'Toggle' }: { checked: boolean; onchange: (v: boolean) => void; label?: string } =
    $props();
</script>

<button class="toggle" class:on={checked} role="switch" aria-checked={checked} aria-label={label} onclick={() => onchange(!checked)}>
  <i></i>
</button>

<style>
  .toggle {
    width: 36px;
    height: 20px;
    border-radius: 10px;
    background: #334155;
    position: relative;
    flex-shrink: 0;
    transition: background 150ms;
  }
  .toggle i {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--muted);
    transition: transform 150ms, background 150ms;
  }
  .toggle.on {
    background: var(--accent);
  }
  .toggle.on i {
    transform: translateX(16px);
    background: var(--accent-ink);
  }
</style>
