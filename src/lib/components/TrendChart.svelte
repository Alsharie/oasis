<script lang="ts">
  import { average } from '../checkin';

  /** One score (1–5) or null per day, oldest first; `labels` match by index. */
  let { series, labels }: { series: (number | null)[]; labels: string[] } = $props();

  const W = 600;
  const H = 170;
  const PAD = { l: 22, r: 44, t: 10, b: 22 };
  const plotW = W - PAD.l - PAD.r;
  const plotH = H - PAD.t - PAD.b;
  const y = (v: number) => PAD.t + plotH * (1 - v / 5);
  const slot = $derived(plotW / Math.max(1, series.length));
  const barW = $derived(Math.max(2, slot - 2)); // 2px surface gap between bars
  const avg = $derived(average(series));

  let hover = $state<number | null>(null);
  let showTable = $state(false);

  /** A bar with 4px rounded top, flat on the baseline. */
  function bar(x: number, v: number): string {
    const top = y(v);
    const bottom = y(0);
    const r = Math.min(4, barW / 2, bottom - top);
    return `M${x},${bottom} V${top + r} Q${x},${top} ${x + r},${top} H${x + barW - r} Q${x + barW},${top} ${x + barW},${top + r} V${bottom} Z`;
  }
  const labelEvery = $derived(series.length > 10 ? 7 : 1);
</script>

<div class="chart">
  <svg viewBox="0 0 {W} {H}" role="img" aria-label="Daily eye check-in scores">
    {#each [1, 2, 3, 4, 5] as g (g)}
      <line x1={PAD.l} x2={W - PAD.r} y1={y(g)} y2={y(g)} class="grid" />
      <text x={PAD.l - 6} y={y(g) + 3} class="axis" text-anchor="end">{g}</text>
    {/each}
    {#each series as v, i (i)}
      {@const x = PAD.l + i * slot + 1}
      {#if v !== null}
        <path d={bar(x, v)} class="bar" class:dim={hover !== null && hover !== i} />
      {:else}
        <line x1={x + barW / 2 - 3} x2={x + barW / 2 + 3} y1={y(0) - 1} y2={y(0) - 1} class="empty" />
      {/if}
      {#if i % labelEvery === 0 || i === series.length - 1}
        <text x={x + barW / 2} y={H - 6} class="axis" text-anchor="middle">{labels[i]}</text>
      {/if}
      <rect
        x={PAD.l + i * slot}
        y={PAD.t}
        width={slot}
        height={plotH}
        class="hit"
        role="presentation"
        onmouseenter={() => (hover = i)}
        onmouseleave={() => (hover = null)}
      />
    {/each}
    {#if avg !== null}
      <line x1={PAD.l} x2={W - PAD.r} y1={y(avg)} y2={y(avg)} class="avg" />
      <text x={W - PAD.r + 4} y={y(avg) + 3} class="avg-label">avg {avg}</text>
    {/if}
  </svg>
  {#if hover !== null}
    <div class="tip" style="left: {((PAD.l + hover * slot + slot / 2) / W) * 100}%">
      <b>{labels[hover]}</b>
      <span>{series[hover] !== null ? `${series[hover]} / 5` : 'No check-in'}</span>
    </div>
  {/if}
  <button class="toggle" onclick={() => (showTable = !showTable)}>{showTable ? 'Hide table' : 'Show as table'}</button>
  {#if showTable}
    <table>
      <thead><tr><th>Day</th><th>Score</th></tr></thead>
      <tbody>
        {#each series as v, i (i)}<tr><td>{labels[i]}</td><td>{v ?? '—'}</td></tr>{/each}
      </tbody>
    </table>
  {/if}
</div>

<style>
  .chart {
    position: relative;
  }
  svg {
    width: 100%;
    height: auto;
    display: block;
  }
  .grid {
    stroke: #334155;
    stroke-width: 1;
    opacity: 0.5;
  }
  .axis {
    fill: var(--dim);
    font-size: 10px;
  }
  .bar {
    fill: #0d9488;
    transition: opacity 120ms;
  }
  .bar.dim {
    opacity: 0.45;
  }
  .empty {
    stroke: var(--dim);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .hit {
    fill: transparent;
  }
  .avg {
    stroke: #7c3aed;
    stroke-width: 2;
    stroke-dasharray: 5 4;
  }
  .avg-label {
    fill: var(--muted);
    font-size: 10px;
  }
  .tip {
    position: absolute;
    top: 0;
    transform: translate(-50%, -100%);
    background: var(--bg-deep);
    border: 1px solid #334155;
    border-radius: 8px;
    padding: 6px 10px;
    font-size: 12px;
    display: flex;
    flex-direction: column;
    pointer-events: none;
    white-space: nowrap;
  }
  .tip span {
    color: var(--muted);
  }
  .toggle {
    background: none;
    color: var(--muted);
    font-size: 11px;
    padding: 4px 0;
    text-decoration: underline;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
    margin-top: 6px;
  }
  th,
  td {
    text-align: left;
    padding: 4px 8px;
    border-bottom: 1px solid #334155;
  }
  th {
    color: var(--dim);
    font-weight: 500;
  }
</style>
