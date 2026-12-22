<script lang="ts">
  import { Play, Moon, Image } from '@lucide/svelte';
  import Card from '$lib/components/Card.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Overlay from '../../overlay/Overlay.svelte';
  import type { Preferences, Settings } from '$lib/types';

  import { onDestroy } from 'svelte';
  import { ambience, clearCustomChime, importChime, playChime } from '$lib/chime';
  let { settings, update, change }: { change:(p:Partial<Preferences>)=>void; settings: Settings; update: (p: Partial<Settings>) => void } = $props();
  const prefs = $derived(settings.wellness);
  let audioInput: HTMLInputElement;
  let audioMessage = $state('');
  let stopPreview: (() => void) | undefined;
  let previewTimer: ReturnType<typeof setTimeout>;
  function cancelPreview() {
    clearTimeout(previewTimer);
    stopPreview?.();
    stopPreview = undefined;
  }
  onDestroy(cancelPreview);
  function chooseAmbient(ambient: Preferences['ambient']) {
    cancelPreview();
    change({ ambient });
    stopPreview = ambience(ambient, prefs.intensity);
    if (stopPreview) previewTimer = setTimeout(cancelPreview, 5000);
  }
  async function chooseSound() {
    const file = audioInput.files?.[0];
    if (!file) return;
    audioInput.value = '';
    try {
      await importChime(file);
      change({tone:'custom'});
      audioMessage = 'Custom chime saved locally.';
      playChime('start','custom',prefs.intensity);
    } catch (e) {
      audioMessage = e instanceof Error ? e.message : 'Couldn’t load audio.';
    }
  }
  let dialog: HTMLDialogElement;
  let show = $state(false);
  const guides = [
    { value: 'rest', label: 'Rest' },
    { value: 'breathe', label: 'Breathe' },
    { value: 'blink', label: 'Blink' },
    { value: 'relax', label: 'Relax' },
    { value: 'stretch', label: 'Stretch' }
  ] as const;
</script>

<h2>Appearance</h2>
<div class="scene" class:night={settings.dimBreaks} class:aurora={prefs.scene === 'aurora'} class:rain={prefs.scene === 'rain'}>
  <h3>{#if settings.dimBreaks}<Moon size={19}/>Dim screen{:else}<Image size={19}/>{prefs.scene === 'lake' ? 'Twilight lake' : prefs.scene === 'rain' ? 'Rainfall' : 'Northern lights'}{/if}</h3>
  <button class="action primary" onclick={() => { show = true; dialog.showModal(); }}>
    <Play size={16}/>Preview break · {settings.shortDurationSec}s
  </button>
</div>
<Card label="Personalization">
  <div class="row">Theme
    <Segmented options={[{"label":"Mint","value":"mint"},{"label":"Iris","value":"iris"},{"label":"High contrast","value":"contrast"}]} value={prefs.theme} onchange={theme => { change({theme});  }}/>
  </div>
  <div class="row">Landscape
    <Segmented options={[{"label":"Lake","value":"lake"},{"label":"Aurora","value":"aurora"},{"label":"Rain","value":"rain"}]} value={prefs.scene} onchange={scene => { change({scene}); update({dimBreaks:false}); }}/>
  </div>
  <div class="row">Layout
    <Segmented options={[{"label":"Circular timer","value":false},{"label":"Minimal","value":true}]} value={prefs.compact} onchange={compact => { change({compact});  }}/>
  </div>
</Card>
<div class="gap"></div>
<Card label="Break overlay">
  <div class="row">
    <div>Default guide</div>
    <Segmented options={[...guides]} value={settings.breakGuide} onchange={(breakGuide) => update({breakGuide})}/>
  </div>
  <div class="row">
    <div>Dim background<div class="sub">Hide the landscape and use a near-black screen</div></div>
    <Toggle label="Dim background" checked={settings.dimBreaks} onchange={(dimBreaks) => update({dimBreaks})}/>
  </div>
  <div class="row">
    <div>Reduce motion<div class="sub">Remove decorative motion. Exercise targets still move.</div></div>
    <Toggle label="Reduce motion" checked={settings.reduceMotion} onchange={(v) => update({ reduceMotion: v })} />
  </div>
</Card>
<div class="gap"></div>
<Card label="Reminder sounds">
  <div class="row">Enable sound<Toggle label="Enable sound" checked={settings.sounds} onchange={sounds => update({sounds})}/></div>
  <div class="row">Chime
    <Segmented options={[{"label":"Bell","value":"bell"},{"label":"Soft","value":"soft"},{"label":"Wood","value":"wood"}]} value={prefs.tone} onchange={tone => { change({tone}); clearCustomChime(); audioMessage = ""; playChime('start',tone,prefs.intensity); }}/>
  </div>
  <div class="row">
    <div>{prefs.tone === 'custom' ? 'Custom chime active' : 'Use your own chime'}<div class="sub">WAV or MP3 · up to 2 seconds and 512 KB. Choosing a preset removes your copy.</div></div>
    <input hidden type="file" bind:this={audioInput} accept=".mp3,.wav" onchange={chooseSound}/>
    <button class="action" onclick={() => audioInput.click()}>Choose file</button>
  </div>
  {#if audioMessage}<span role="status">{audioMessage}</span>{/if}
  <div class="row">Ambient sound
    <Segmented options={[{"label":"Off","value":"off"},{"label":"Waves","value":"waves"},{"label":"Rain sounds","value":"rain"}]} value={prefs.ambient} onchange={chooseAmbient}/>
  </div>
  <div class="row">Sound intensity
    <Segmented options={[{"label":"Quiet","value":1},{"label":"Normal","value":2},{"label":"Strong","value":3}]} value={prefs.intensity} onchange={intensity => { change({intensity}); playChime('start',prefs.tone,intensity); }}/>
  </div>
</Card>
<p>With sounds on, two tones mark each change in the breathing and blinking guides. You can mute them during any break.</p>

<dialog bind:this={dialog} aria-label="Break preview" onclose={() => show = false}>
  {#if show}<Overlay preview={settings} close={() => dialog.close()}/>{/if}
</dialog>

<style>
  h2 { margin: 0 0 18px; }
  h3 { display: flex; align-items: center; gap: 8px; margin: 0 0 24px; font-size: 18px; }
  .scene { margin-bottom: 16px; }
  .gap { height:14px; }
  .scene.aurora { background-image:linear-gradient(120deg,#101d36 30%,#16ac9366 75%,#9768eb66),url(/dusk.svg); }
  .scene.rain { background-image:linear-gradient(125deg,#0c2439 25%,#20385099),url(/dusk.svg); }
  .scene.night { background: #020509; }
  p { color: var(--muted); font-size: 13px; line-height: 1.5; }
  dialog { inset: 0; padding: 0; border: none; width: 100vw; height: 100vh; max-width: none; max-height: none; background: #0a1428; }
</style>
