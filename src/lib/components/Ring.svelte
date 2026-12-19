<script lang="ts">
  let { progress, label, sub }: { progress: number; label: string; sub: string } = $props();
  const R = 66;
  const C = 2 * Math.PI * R;
  const p = $derived(Math.min(1, Math.max(0, progress)));
</script>

<div class="ring">
  <svg viewBox="0 0 160 160">
    <circle cx="80" cy="80" r={R} class="track" />
    <circle cx="80" cy="80" r={R} class="fill" stroke-dasharray={C} stroke-dashoffset={C * (1 - p)} />
  </svg>
  <div class="text">
    <b>{label}</b>
    <small>{sub}</small>
  </div>
</div>

<style>
  .ring {
    position: relative;
    width: 168px;
    height: 168px;
    flex-shrink: 0;
  }
  svg {
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 10;
  }
  .track {
    stroke: var(--card);
  }
  .fill {
    stroke: var(--accent);
    stroke-linecap: round;
    filter: drop-shadow(0 0 6px #2dd4bf99);
    transition: stroke-dashoffset 1s linear;
  }
  .text {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
  b {
    font-size: 32px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  small {
    color: var(--muted);
    font-size: 11px;
    margin-top: 4px;
  }
</style>
