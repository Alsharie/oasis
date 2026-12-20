<script lang="ts">
  import type { Preferences } from '$lib/types';
  let { scene = 'lake' }: {scene?:Preferences['scene']} = $props();
  // A fixed seed keeps the skyline and reflections still when the timer ticks.
  let seed = 127;
  function random() {
    seed = seed * 16807 % 2147483647;
    return seed / 2147483647;
  }
  const stars = Array.from({ length: 145 }, () => ({
    x: random() * 1440, y: random() * 455, r: .4 + random() * 1.35, opacity: .2 + random() * .65
  }));
  const ripples = Array.from({ length: 90 }, (_, i) => ({
    x: 193 + (random() - .5) * (60 + i * 1.6), y: 573 + i * 2.3, width: random() * 53 + 4
  }));
  const trees = Array.from({ length: 115 }, (_, i) => {
    const x = i * 4.6;
    return { x, y: 595 - 150 * (1 - x / 530) ** 2, scale: (.12 + random() * .8) * (1 - x / 530) };
  });
</script>

<svg aria-hidden="true" viewBox="0 0 1440 900" preserveAspectRatio="none">
  <defs>
    <linearGradient id="sky" x2="0" y2="1">
      <stop stop-color="#090e24"/><stop offset=".35" stop-color="#253968"/>
      <stop offset=".59" stop-color="#726b9f"/><stop offset=".65" stop-color="#e19f98"/>
    </linearGradient>
    <linearGradient id="water" x2="0" y2="1">
      <stop stop-color="#60739c"/><stop offset=".4" stop-color="#283e68"/><stop offset="1" stop-color="#091328"/>
    </linearGradient>
    <radialGradient id="mist">
      <stop stop-color="#9efae2" stop-opacity=".55"/><stop offset="1" stop-color="#67d6cc" stop-opacity="0"/>
    </radialGradient>
    <path id="fir" d="M0 0l-5 19 3-2-7 15 4-2-10 19 8-4-13 21 10-3-15 24 11-4-17 24 29-6v12h4v-12l29 6-17-24 11 4-15-24 10 3-13-21 8 4-10-19 4 2-7-15 3 2z"/>
    <g id="shore" fill="#142745">
      <path d="M0 428Q114 483 210 552T540 595L0 637Z"/>
      {#each trees as t (t.x)}
        <use href="#fir" transform="translate({t.x} {t.y + 6}) scale({t.scale}) translate(0 -110)"/>
      {/each}
    </g>
    <g id="bank" fill="#08152b">
      <path d="M0 549Q85 590 174 644T570 766L760 900H0Z"/>
      {#each [[0,174,4.1],[67,308,2.9],[123,402,2.35],[166,493,1.6],[222,464,2.2],[259,551,1.45],[314,610,1.14],[347,579,1.4],[403,662,.82],[453,689,.7]] as tree}
        <use href="#fir" transform="translate({tree[0]} {tree[1]}) scale({tree[2]})"/>
      {/each}
    </g>
  </defs>
  <rect width="1440" height="900" fill="url(#sky)"/>
  <ellipse cx="1190" cy="400" rx="670" ry="330" fill="url(#mist)"/>
  {#each stars as star (star.x)}
    <circle cx={star.x} cy={star.y} r={star.r} opacity={star.opacity} fill="#f0faff"/>
  {/each}
  {#if scene === 'aurora'}
    <defs>
      <linearGradient id="ribbon" x2="0" y2="1">
        <stop stop-color="#ad83ff" stop-opacity="0"/><stop offset=".65" stop-color="#48e5ce" stop-opacity=".3"/>
        <stop offset="1" stop-color="#6dffab" stop-opacity=".84"/>
      </linearGradient>
      <filter id="blur"><feGaussianBlur stdDeviation="16"/></filter>
    </defs>
    <g filter="url(#blur)">
      <path class="curtain" fill="url(#ribbon)" d="M-220 -100H1700V310Q1320 50 1100 230T600 220T-220 433Z"/>
      <path class="curtain second" fill="url(#ribbon)" d="M-220 0H1700V160Q1380 460 1040 290T475 340T-220 208Z"/>
    </g>
  {/if}
  <path d="M0 456L147 394 254 437 318 392 359 406 392 388 520 482 710 485 810 421 914 460 1079 327 1102 344 1128 341 1224 433 1388 326 1440 361V580H0Z" fill="#444e80"/>
  <path d="M914 460L1079 327 1054 375 1020 395 996 426 989 416Z M318 392L359 406 392 388 420 445 380 418 365 425Z" fill="#93a4c8" opacity=".6"/>
  <path d="M0 374L141 456 309 485 442 447 575 497 742 535 873 503 976 480 1150 410 1203 424 1366 356 1440 410V580H0Z" fill="#2d416d"/>
  <path d="M0 401Q131 473 280 508T680 551Q847 564 1100 498T1440 408V580H0Z" fill="#203660"/>
  <path d="M0 568H1440V900H0Z" fill="url(#water)"/>
  {#each ripples as r (r.y)}
    <rect x={r.x + 80} y={r.y} width={r.width} height="1.6" fill="#f9e2cb" opacity=".4"/>
    <rect x={r.x * 4} y={r.y} width={r.width * 3} height="1" fill="#b1e8fd" opacity=".23"/>
  {/each}
  <use href="#shore"/><use href="#shore" transform="translate(1440 -30) scale(-1 1.05)"/>
  <use href="#bank"/><use href="#bank" transform="translate(1440 -180) scale(-1 1.28)"/>
</svg>
{#if scene === 'rain'}
  <div class="storm">
    {#each stars.slice(0,84) as drop (drop.x)}
      <i style:left={drop.x/14.4+'%'} style:animation-delay={-drop.y/100+'s'} style:animation-duration={1+drop.opacity+'s'}></i>
    {/each}
  </div>
{:else}<div class="moon"></div>{/if}
<div class="shade"></div>

<style>
  .storm { position:absolute; inset:0; overflow:hidden; background:linear-gradient(#091325a6,#34597580); pointer-events:none; }
  .storm i { position:absolute; top:-6%; width:1px; height:5%; background:linear-gradient(transparent,#c9e6ff4d); animation:fall linear infinite; }
  @keyframes fall { from {transform:translate(5vw,0) rotate(10deg);} to {transform:translate(-5vw,110vh) rotate(10deg);} }
  .curtain { animation:drift 17s ease-in-out infinite alternate; transform-origin:center; }
  .second { animation-delay:-9s; animation-duration:22s; opacity:.6; }
  @keyframes drift { from {transform:translate(-6%,2%) scaleY(.84);} to {transform:translate(8%,-3%) scaleY(1.15);} }
  .moon { animation:shine 10s ease-in-out infinite alternate; }
  @keyframes shine { to {opacity:.8;} }
  svg, .shade { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .moon { position: absolute; left: 20%; top: 29%; transform: translate(-50%,-50%); width: 8vmin; aspect-ratio: 1; background: #fff1d9; border-radius: 50%; box-shadow: 0 0 6vmin #ffd6bb88, 0 0 18vmin 6vmin #ffbdc455; }
  .shade { background: radial-gradient(ellipse 40% 68% at center,#08142bed 10%,#0a1835b8 52%,transparent), linear-gradient(transparent 45%,#06112355 64%,#040b1bf5); }
</style>
