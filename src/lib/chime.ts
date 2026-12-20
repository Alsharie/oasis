import type { Preferences } from './types';
// WebView2 shares same-origin storage between Blinkwell windows.
const audioKey = 'blinkwell.customChime';
export function clearCustomChime() { localStorage.removeItem(audioKey); }

export async function importChime(file: File) {
  if (!file.size || file.size > 512 * 1024) throw new Error('Choose an audio file under 512 KB.');
  if (!/\.(wav|mp3)$/i.test(file.name)) throw new Error('Choose a WAV or MP3 file.');
  const ctx = new AudioContext();
  try {
    const data = await file.arrayBuffer();
    const decoded = await ctx.decodeAudioData(data.slice(0));
    if (decoded.duration > 2) throw new Error('Choose a sound up to 2 seconds long.');
    const bytes = new Uint8Array(data);
    let raw = '';
    for (let i = 0; i < bytes.length; i += 8192) raw += String.fromCharCode(...bytes.subarray(i, i + 8192));
    localStorage.setItem(audioKey, btoa(raw));
  } finally { await ctx.close(); }
}

export function playChime(kind: 'start' | 'end', tone: Preferences['tone'] = 'bell', intensity = 2): boolean {
  try {
    const ctx = new AudioContext();
    // Webviews may require a click before the first sound. Don't queue old cues.
    if (ctx.state === 'suspended') {
      void ctx.close();
      return false;
    }
    const sample = tone === 'custom' ? localStorage.getItem(audioKey) : null;
    if (sample) {
      const buffer = Uint8Array.from(atob(sample), c => c.charCodeAt(0));
      void ctx.decodeAudioData(buffer.buffer).then(decoded => {
        const sound = ctx.createBufferSource();
        sound.buffer = decoded;
        sound.playbackRate.value = kind === 'start' ? 1 : 1.25;
        const volume = ctx.createGain();
        volume.gain.value = intensity * .15;
        sound.connect(volume).connect(ctx.destination);
        sound.onended = () => ctx.close();
        sound.start();
      }).catch(() => ctx.close());
      return true;
    }
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = tone === 'wood' ? 'triangle' : 'sine';
    const base = tone === 'soft' ? 330 : tone === 'wood' ? 490 : 660;
    osc.frequency.value = kind === 'start' ? base : base * 4 / 3;
    const t = ctx.currentTime;
    gain.gain.setValueAtTime(0, t);
    gain.gain.linearRampToValueAtTime(0.065 * intensity, t + (tone === 'wood' ? 0.008 : 0.04));
    gain.gain.exponentialRampToValueAtTime(0.0001, t + (tone === 'wood' ? 0.16 : 0.3));
    osc.connect(gain).connect(ctx.destination);
    osc.start(t);
    osc.stop(t + 0.32);
    osc.onended = () => ctx.close();
    return true;
  } catch {
    return false;
  }
}


// Filter a looping noise buffer. Slow gain modulation makes a swell for waves.
export function ambience(kind: Preferences['ambient'], intensity: number) {
  if (kind === 'off') return;
  let ctx: AudioContext | undefined;
  try {
    ctx = new AudioContext();
    if (ctx.state === 'suspended') { void ctx.close(); return; }
    const source = ctx.createBufferSource();
    const buffer = ctx.createBuffer(1, ctx.sampleRate * 4, ctx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    source.buffer = buffer;
    source.loop = true;
    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = kind === 'waves' ? 540 : 2600;
    const volume = ctx.createGain();
    const level = (kind === 'waves' ? .09 : .032) * intensity;
    volume.gain.value = level;
    if (kind === 'waves') {
      const swell = ctx.createOscillator();
      swell.frequency.value = .11;
      const depth = ctx.createGain();
      depth.gain.value = level * .75;
      swell.connect(depth).connect(volume.gain);
      swell.start();
    }
    source.connect(filter).connect(volume).connect(ctx.destination);
    source.start();
    return () => { void ctx?.close(); };
  } catch { void ctx?.close(); }
}
