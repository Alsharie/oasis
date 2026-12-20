<script lang="ts">
  import Card from '$lib/components/Card.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { Preferences, Settings, Wellness } from '$lib/types';

  let { settings, update, change, live }: { change:(p:Partial<Preferences>)=>void; live:Wellness; settings: Settings; update: (p: Partial<Settings>) => void } = $props();
  const prefs = $derived(settings.wellness);
  const weekdays = ['Mon','Tue','Wed','Thu','Fri','Sat','Sun'];
  const limits = [0, 1, 2, 3].map((n) => ({ label: String(n), value: n }));
</script>

<h2>Breaks</h2>
<div class="cards">
  <Card label="Full-screen video &amp; games">
    <div class="row">
      <div>Show breaks over full-screen apps<div class="sub">Keep the timer running during videos and games. Use borderless mode if a game hides the overlay. Turn this off to wait until full screen ends.</div></div>
      <Toggle label="Show breaks over full-screen apps" checked={settings.overFullscreen} onchange={overFullscreen => update({overFullscreen})}/>
    </div>
    <div class="row">
      <div>Wait while my microphone is in use<div class="sub">Applies to calls and game voice chat, even in full screen.</div></div>
      <Toggle label="Wait while my microphone is in use" checked={settings.protectCalls} onchange={protectCalls => update({protectCalls})}/>
    </div>
  </Card>
  <Card label="Schedule">
    <div class="row">
      <div>Limit reminders to work hours<div class="sub">{live.outside ? 'Automatic breaks are on hold until your next shift' : 'Manual breaks are always available'}</div></div>
      <Toggle label="Work hours" checked={prefs.workHours} onchange={workHours => change({workHours})}/>
    </div>
    {#if prefs.workHours}
      <div class="days">
        {#each weekdays as day,i}
          {@const mask = 1 << i}
          <button aria-pressed={!!(prefs.workDays & mask)} disabled={prefs.workDays === mask} onclick={() => change({workDays:prefs.workDays ^ mask})}>{day}</button>
        {/each}
      </div>
      <div class="row">Start<Slider label="Work starts" value={prefs.startHour} min={0} max={23} step={1} unit=":00" onchange={startHour => change({startHour})}/></div>
      <div class="row">End {prefs.startHour > prefs.endHour ? '(next day)' : prefs.startHour === prefs.endHour ? '(all day)' : ''}<Slider label="Work ends" value={prefs.endHour} min={0} max={23} step={1} unit=":00" onchange={endHour => change({endHour})}/></div>
    {/if}
    <div class="row">
      <div>Adapt to my daily check-in<div class="sub">Tired or rated 1–2 shortens short-break intervals by 5 min. Dry shortens enabled blink intervals by 5 min. Both have a 5 min minimum and reset at midnight.</div></div>
      <Toggle label="Adaptive reminders" checked={prefs.adaptive} onchange={adaptive => change({adaptive})}/>
    </div>
    {#if live.adapted || live.dry}<span>Today · {live.adapted ? 'Short breaks every ' + Math.max(5,settings.shortIntervalMin - 5) + ' min' : ''} {live.dry ? 'Blink every ' + Math.max(5,settings.blinkEveryMin - 5) + ' min' : ''}</span>{/if}
    {#if live.meeting}<span>Call or full-screen app detected. Reminders are on hold.</span>{/if}
  </Card>
  <Card label="Short break · 20-20-20">
    <div class="row"><span>Every</span><Slider label="short interval" value={settings.shortIntervalMin} min={5} max={60} step={5} unit="min" onchange={(v) => update({ shortIntervalMin: v })} /></div>
    <div class="row"><span>Lasts</span><Slider label="short duration" value={settings.shortDurationSec} min={10} max={60} step={5} unit="sec" onchange={(v) => update({ shortDurationSec: v })} /></div>
  </Card>
  <Card label="Long break">
    <div class="row"><span>Every</span><Slider label="long interval" value={settings.longIntervalMin} min={30} max={180} step={10} unit="min" onchange={(v) => update({ longIntervalMin: v })} /></div>
    <div class="row"><span>Lasts</span><Slider label="long duration" value={settings.longDurationMin} min={1} max={15} step={1} unit="min" onchange={(v) => update({ longDurationMin: v })} /></div>
  </Card>
  <Card label="Overlay">
    <div class="row"><span>Skips or postponements in a row</span><Segmented options={limits} value={settings.postponeLimit} onchange={(v) => update({ postponeLimit: v })} /></div>
    {#if settings.postponeLimit > 0}
      <div class="row"><span>Postpone for</span><Slider label="Postpone for" value={settings.postponeMinutes} min={1} max={Math.min(15, settings.shortIntervalMin)} step={1} unit="min" onchange={(v) => update({ postponeMinutes: v })} /></div>
    {/if}
    <div class="row">
      <div>Pause when I'm away<div class="sub">2 min away counts as a break</div></div>
      <Toggle label="Pause when away" checked={settings.pauseWhenAway} onchange={(v) => update({ pauseWhenAway: v })} />
    </div>
    <div class="row"><span>Heads-up {settings.reminders.lead} s before a break</span><Toggle label="Heads-up before a break" checked={settings.headsUp} onchange={(v) => update({ headsUp: v })} /></div>
  </Card>
</div>

<style>
  .days { display:flex; gap:6px; }
  .days button { flex:1; background:var(--bg); padding:8px 0; border-radius:8px; }
  .days button[aria-pressed=true] { background:var(--accent); color:var(--accent-ink); }
  h2 {
    margin: 0 0 18px;
    font-size: 18px;
    font-weight: 600;
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
</style>
