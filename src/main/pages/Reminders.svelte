<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { MonitorUp } from '@lucide/svelte';
  import { topics, kinds, defaultStyle, type Notice } from '$lib/reminders';
  import type { ReminderKind, ReminderStyle, Settings, ReminderSettings, Wellness, Snapshot } from '$lib/types';
  import ReminderCard from '$lib/components/ReminderCard.svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import { playChime } from '$lib/chime';

  let { settings, update, live, snap }: {
    settings:Settings; update:(p:Partial<Settings>)=>void; live:Wellness; snap:Snapshot|null;
  } = $props();
  let kind = $state<ReminderKind>('blink');
  let note = $state('');
  let refresh = $state(0);
  const r = $derived(settings.reminders);
  const style = $derived(r.styles[kind] ?? defaultStyle);
  const card = $derived<Notice>({id:0,kind,style,preview:true,glasses:live.glasses,sessions:live.sessions,recoveryLeft:0});
  function change(p:Partial<ReminderSettings>) {
    update({reminders:{...r,...p}});
  }
  function appearance(p:Partial<ReminderStyle>) {
    change({styles:{...r.styles,[kind]:{...style,...p}}});
    refresh++;
  }
  function enabled(k:ReminderKind) {
    return {
      blink:settings.blinkReminders,water:settings.wellness.hydration,posture:r.posture,
      move:r.movement,breathe:r.breathing,heads:settings.headsUp,training:settings.trainingReminder,
      checkin:r.checkin,focus:r.focus,recovery:r.focus,night:settings.screenWarmth
    }[k];
  }
  function toggle(v:boolean) {
    switch(kind){
      case 'blink': return update({blinkReminders:v});
      case 'water': return update({wellness:{...settings.wellness,hydration:v}});
      case 'posture': return change({posture:v});
      case 'move': return change({movement:v});
      case 'breathe': return change({breathing:v});
      case 'heads': return update({headsUp:v});
      case 'training': return update({trainingReminder:v});
      case 'checkin': return change({checkin:v});
      case 'focus': case 'recovery': return change({focus:v});
    }
  }
  const timing = $derived.by(() => {
    switch(kind) {
      case 'blink': return [5,30,settings.blinkEveryMin] as const;
      case 'water': return [15,180,settings.wellness.waterEvery] as const;
      case 'posture': return [5,180,r.postureMin] as const;
      case 'move': return [5,180,r.movementMin] as const;
      case 'breathe': return [5,180,r.breathingMin] as const;
      case 'heads': return [10,60,r.lead] as const;
      case 'training': return [8,22,settings.trainingReminderHour] as const;
      case 'checkin': return [0,23,r.checkinHour] as const;
    }
  });
  function interval(v:number) {
    switch(kind){
      case 'blink': return update({blinkEveryMin:v});
      case 'water': return update({wellness:{...settings.wellness,waterEvery:v}});
      case 'posture': return change({postureMin:v});
      case 'move': return change({movementMin:v});
      case 'breathe': return change({breathingMin:v});
      case 'heads': return change({lead:v});
      case 'training': return update({trainingReminderHour:v});
      case 'checkin': return change({checkinHour:v});
    }
  }
  const daily = $derived(kind==='checkin'||kind==='training');
  async function preview(){
    note = '';
    if (style.sound && settings.sounds) playChime('start',settings.wellness.tone,settings.wellness.intensity);
    try {
      await invoke('preview_reminder',{kind,style:$state.snapshot(style)});
      note = 'Preview only. Actions won’t change your data.';
    } catch(e) { note = String(e); }
  }
</script>

<div class="heading">
  <h2>Reminders</h2>
  <button class="action primary" onclick={preview}><MonitorUp size={16}/>Test on desktop</button>
</div>
<div class="layout">
  <div class="topics" role="group" aria-label="Reminder type">
    {#each kinds.filter(k => k !== 'night') as k}
      {@const Icon = topics[k][1]}
      <button aria-pressed={kind===k} onclick={() => {kind=k; note=''; refresh++;}}>
        <Icon size={17} color={topics[k][2]}/>{topics[k][0]}
        <i class:on={enabled(k)} aria-label={enabled(k) ? 'Enabled' : 'Disabled'}></i>
      </button>
    {/each}
  </div>
  <div class="options">
    {#key refresh}
      <ReminderCard {card} {settings} {snap} answer={() => {note='Preview only. No changes made.';refresh++;}}/>
    {/key}
    {#if note}<small role="status">{note}</small>{/if}
    <div class="controls">
      <div class="row"><b>{topics[kind][0]} reminders</b>
        <Toggle label={topics[kind][0] + ' reminders'} checked={enabled(kind)} onchange={toggle}/>
      </div>
      {#if timing}
        <div class="row">{daily ? 'Daily at' : kind==='heads' ? 'Before break' : 'Every'}
          <Slider label={topics[kind][0]+' timing'} min={timing[0]} max={timing[1]} step={kind==='blink'||daily ? 1 : 5} value={timing[2]} unit={daily?':00':kind==='heads'?'sec':'min'} onchange={interval}/>
        </div>
      {/if}
      <div class="row">Show for<Slider label="Display duration" min={5} max={60} step={1} unit="sec" value={style.seconds} onchange={seconds => appearance({seconds})}/></div>
      <label class="row">Position
        <select value={style.corner} onchange={e => appearance({corner:e.currentTarget.value})}>
          <option value="top-left">Top left</option><option value="top-right">Top right</option>
          <option value="bottom-left">Bottom left</option><option value="bottom-right">Bottom right</option>
        </select>
      </label>
      <div class="row">Play chime
        <Toggle label="Play chime" checked={style.sound} onchange={sound => appearance({sound})}/>
      </div>
      {#if style.sound && !settings.sounds}<small>Turn on sounds in Appearance to hear this chime.</small>{/if}
      {#if daily}<small>Once a day if you haven’t finished it yet.</small>
      {:else if kind==='heads'}<small>Closes when the break starts. Postponing uses your break allowance.</small>
      {:else if kind==='focus'||kind==='recovery'}<small>Both focus and recovery alerts use this switch. Set durations in Focus &amp; water.</small>
      {:else if kind==='water'}<small>Stops at your daily goal of {settings.wellness.goal} glasses.</small>
      {:else if kind==='posture'}<small>Separate from the posture tips inside breaks.</small>
      {:else if kind==='blink'}<small>Each break resets the blink timer. Choose an interval shorter than your breaks.</small>{/if}
    </div>
  </div>
</div>
<Card label="Timing & quiet hours">
  <div class="row">Snooze for<Slider label="Snooze for" value={r.snooze} min={1} max={30} step={1} unit="min" onchange={snooze => change({snooze})}/></div>
  <div class="row">Space routine cards by<Slider label="Minimum spacing" value={r.spacing} min={15} max={300} step={15} unit="sec" onchange={spacing => change({spacing})}/></div>
  <div class="row"><div>Quiet hours<div class="sub">Silence reminder cards. Scheduled break overlays still follow Breaks settings.</div></div>
    <Toggle label="Quiet hours" checked={r.quiet} onchange={quiet => change({quiet})}/></div>
  {#if r.quiet}
    <div class="row">From<Slider label="Quiet from" min={0} max={23} step={1} unit=":00" value={r.quietStart} onchange={quietStart=>change({quietStart})}/></div>
    <div class="row">Until<Slider label="Quiet until" min={0} max={23} step={1} unit=":00" value={r.quietEnd} onchange={quietEnd=>change({quietEnd})}/></div>
    {#if r.quietStart===r.quietEnd}<small>Matching hours silence reminders all day.</small>{/if}
  {/if}
  <small>Routine reminders count active time outside focus sessions. Break warnings and timer completions take priority.</small>
</Card>

<style>
  h2 { margin:0; }
  .heading,.row,.topics button {display:flex;align-items:center;justify-content:space-between;gap:8px}
  .heading {margin-bottom:16px}
  .layout {display:grid;grid-template-columns:minmax(150px,1fr) minmax(320px,2.4fr);gap:14px;margin-bottom:16px}
  .topics {display:flex;flex-direction:column;gap:4px}
  .topics button {background:transparent;font-size:13px;justify-content:flex-start;color:var(--muted);border-radius:9px;text-align:left;padding:10px 8px;min-height:39px}
  .topics button:hover,.topics button[aria-pressed=true] {background:var(--card);color:var(--text)}
  .topics button[aria-pressed=true] {box-shadow:inset 0 0 0 1px var(--line)}
  i {width:7px;height:7px;border-radius:50%;flex:none;border:1px solid var(--dim);margin-left:auto}
  i.on {background:var(--accent);border-color:var(--accent)}
  .options,.controls {display:flex;flex-direction:column;gap:12px;min-width:0}
  .controls {padding:15px 16px;background:var(--card);border:1px solid var(--line);border-radius:14px;gap:15px;font-size:13px;}
  .options :global(.slider input) {width:clamp(82px,14vw,165px)}
  .options :global(.slider) {gap:6px}
  small {color:var(--muted);font-size:12px;line-height:1.45}
  select {background:var(--bg);color:var(--text);font:inherit;padding:6px 10px;border:1px solid var(--line);border-radius:7px;}
</style>
