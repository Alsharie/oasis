<script lang="ts">
  import { onMount } from 'svelte';
  import { X, Clock3 } from '@lucide/svelte';
  import { topics, reminderText, type Notice, type Response } from '$lib/reminders';
  import type { Settings, Snapshot } from '$lib/types';

  let { card, settings, snap, answer, busy = false }: {
    card:Notice; settings:Settings; snap:Snapshot | null; answer:(action:Response)=>void; busy?:boolean
  } = $props();
  let elapsed = $state(0);
  onMount(() => {
    const start = performance.now();
    const timer = setInterval(() => elapsed = Math.floor((performance.now() - start) / 1000), 250);
    return () => clearInterval(timer);
  });
  const topic = $derived(topics[card.kind]);
  const Icon = $derived(topic[1]);
  const text = $derived(reminderText(card,settings,snap,elapsed));
  const warning = $derived(card.kind === 'heads');
  const later = $derived(warning ? (card.preview ? settings.postponeLimit > 0 : snap?.canDodge) :
    !['focus','recovery','night'].includes(card.kind));
</script>

<article style:--color={topic[2]} data-theme={settings.wellness.theme}>
  <header><img alt="" width="22" height="22" src="/oasis.svg"/>Oasis <span>· {topic[0]}{card.preview ? ' preview' : ''}</span>
    <button class="close" disabled={busy} aria-label="Dismiss" onclick={() => answer('dismiss')}><X size={17}/></button>
  </header>
  <div class="message" role="status">
    <div class="art" aria-hidden="true">
      {#if card.kind === 'water'}
        <svg viewBox="0 0 60 60" width="52" height="52">
          <clipPath id="cup"><path d="M13 8h34l-4 43H17Z"/></clipPath>
          <g clip-path="url(#cup)">
            <path class="water" fill="var(--color)" d="M0 29Q10 21 20 29T40 29T60 29T80 29T100 29V60H0Z"/>
          </g>
          <path d="M13 8h34l-4 43H17Z" fill="none" stroke="currentColor" stroke-width="3" stroke-linejoin="round"/>
        </svg>
      {:else if card.kind === 'posture'}
        <svg viewBox="0 0 60 60" width="52" height="52" fill="none" stroke="currentColor" stroke-width="3.2" stroke-linecap="round">
          <path d="M9 17v25h25M16 42v10m13-10v10M21 35h19v16h8"/>
          <g class="sit"><circle cx="21" cy="10" r="5"/><path d="M21 20v15m0-13 10 5h12"/></g>
        </svg>
      {:else if card.kind === 'breathe'}
        <div class="breath"></div>
      {:else}
        <div class:blink={card.kind === 'blink'} class:move={card.kind === 'move'}><Icon size={35} strokeWidth={1.7}/></div>
      {/if}
    </div>
    <div><h3>{text[0]}</h3><p>{text[1]}</p></div>
  </div>
  <footer>
    <button class="primary" disabled={busy} onclick={() => answer('primary')}>{text[2]}</button>
    {#if later}
      <button disabled={busy} onclick={() => answer('snooze')}><Clock3 size={14}/>
        {warning ? 'Postpone ' + (snap?.postponeMinutes ?? settings.postponeMinutes) : 'Snooze ' + settings.reminders.snooze} min
      </button>
    {/if}
  </footer>
  <div class="line" style:width={Math.max(0,100-elapsed*100/card.style.seconds)+'%'}></div>
</article>

<style>
  article { width:100%; height:182px; border:1px solid #43516c; border-radius:18px; position:relative; overflow:hidden; padding:10px 16px 15px; background:radial-gradient(ellipse at 0 40%,color-mix(in srgb,var(--color) 11%,transparent),transparent 62%),#121b2c; text-align:left; color:#f3f7ff; display:flex; flex-direction:column; justify-content:space-between; }
  article[data-theme=contrast] { background:black; border-color:white; --color:#fff090 !important; }
  header,footer,button,.message,.art { display:flex; align-items:center; gap:8px; }
  header { font-size:13px; font-weight:650; }
  header span { font-weight:400; color:var(--muted); }
  button { padding:8px 12px; border-radius:9px; font-size:13px; background:#26334b; font-weight:550; }
  button:focus-visible { outline-offset:1px; }
  button:hover { filter:brightness(1.2); }
  .close { margin-left:auto; background:none; color:var(--muted); padding:6px; }
  .close:hover { background:#ffffff15; }
  .primary { background:var(--color); color:#0b1b2d; }
  .message { gap:14px; }
  .art { flex:0 0 60px; height:60px; border-radius:20px; justify-content:center; background:color-mix(in srgb,var(--color) 12%,transparent); color:var(--color); }
  h3 { margin:0 0 4px; font-size:18px; line-height:1.2; letter-spacing:-.35px; font-weight:650; }
  p { margin:0; font-size:13px; line-height:1.35; color:var(--muted); }
  .line { position:absolute; bottom:0; left:0; height:3px; background:var(--color); transition:width 1s linear; }
  .blink { animation:blink 3s ease-in-out infinite; }
  .sit { transform-origin:21px 35px; animation:sit 5s ease-in-out infinite; }
  .move { animation:step 2s ease-in-out infinite; }
  .water { animation:wave 3s linear infinite; }
  .breath { width:46px; height:46px; border-radius:50%; background:radial-gradient(#d7fbff,var(--color) 60%,#85d8ff66); animation:breathe 10s ease-in-out infinite; }
  @keyframes blink { 0%,25%,90%,100% {transform:scaleY(1)} 48%,62% {transform:scaleY(.06)} }
  @keyframes sit { 0%,100% {transform:rotate(20deg)} 35%,80% {transform:rotate(0deg)} }
  @keyframes step { 50% {transform:translateY(-4px) rotate(8deg)} }
  @keyframes wave { to {transform:translateX(-40px)} }
  @keyframes breathe { 0%,100% {transform:scale(.4)} 40% {transform:scale(1)} }
</style>
