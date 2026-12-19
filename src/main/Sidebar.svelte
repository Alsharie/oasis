<script lang="ts">
  export type Page = 'overview' | 'breaks' | 'training' | 'dryeye' | 'screen' | 'workspace' | 'health' | 'appearance' | 'general';
  let { page, onselect }: { page: Page; onselect: (p: Page) => void } = $props();
  const items: { id: Page; icon: string; label: string }[] = [
    { id: 'overview', icon: '🏠', label: 'Overview' },
    { id: 'breaks', icon: '⏱', label: 'Breaks' },
    { id: 'training', icon: '🎯', label: 'Eye training' },
    { id: 'dryeye', icon: '💧', label: 'Dry eye' },
    { id: 'screen', icon: '🌙', label: 'Screen & light' },
    { id: 'workspace', icon: '🪑', label: 'Workspace' },
    { id: 'health', icon: '🩺', label: 'Eye health' },
    { id: 'appearance', icon: '🎨', label: 'Appearance' },
    { id: 'general', icon: '⚙', label: 'General' },
  ];
</script>

<nav>
  <div class="brand">✦ Blinkwell</div>
  {#each items as it (it.id)}
    <button class:on={page === it.id} onclick={() => onselect(it.id)}>
      <span>{it.icon}</span>{it.label}
    </button>
  {/each}
</nav>

<style>
  nav {
    width: 170px;
    background: var(--bg-deep);
    border-right: 1px solid var(--line);
    padding: 14px 10px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .brand {
    font-weight: 600;
    font-size: 14px;
    padding: 4px 10px 16px;
  }
  button {
    background: none;
    text-align: left;
    padding: 8px 12px;
    border-radius: 9px;
    color: var(--muted);
    display: flex;
    gap: 10px;
    align-items: center;
  }
  button:hover {
    background: #1e293b80;
  }
  button.on {
    background: #134e4a55;
    color: var(--accent-hi);
  }
</style>
