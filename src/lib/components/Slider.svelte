<script lang="ts">
  let {
    value,
    min,
    max,
    step,
    unit,
    onchange,
  }: { value: number; min: number; max: number; step: number; unit: string; onchange: (v: number) => void } =
    $props();
  const pct = $derived(((value - min) / (max - min)) * 100);
</script>

<div class="slider">
  <input
    type="range"
    {min}
    {max}
    {step}
    {value}
    style="--pct: {pct}%"
    oninput={(e) => onchange(Number(e.currentTarget.value))}
  />
  <span class="val">{value} {unit}</span>
</div>

<style>
  .slider {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  input {
    appearance: none;
    width: 180px;
    height: 4px;
    border-radius: 4px;
    background: linear-gradient(to right, var(--accent) var(--pct), #334155 var(--pct));
    outline: none;
    cursor: pointer;
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--accent-hi);
    box-shadow: 0 0 10px var(--accent);
  }
  .val {
    color: var(--accent-hi);
    font-weight: 600;
    min-width: 58px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
</style>
