import type { Preferences } from './types';
// WebView2 shares same-origin storage between Oasis windows.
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

export function playChime(kind: 'start' | 'end' | 'tick', tone: Preferences['tone'] = 'bell', intensity = 2): boolean {
  try {
    const ctx = new AudioContext();
    // Webviews may require a click before the first sound. Don't queue old cues.
    if (ctx.state === 'suspended') {
      void ctx.close();
      return false;
    }
    const sample = tone === 'custom' ? localStorage.getItem(audioKey) : null;
    const preset = tone === 'custom' ? 'bell' : tone;
    const data = sample
      ? Promise.resolve(Uint8Array.from(atob(sample), c => c.charCodeAt(0)).buffer)
      : fetch(`/audio/${preset}.wav`).then(response => response.arrayBuffer());
    void data.then(bytes => ctx.decodeAudioData(bytes)).then(decoded => {
      const sound = ctx.createBufferSource();
      sound.buffer = decoded;
      if (kind === 'tick') sound.playbackRate.value = 1.5;
      if (kind === 'end') sound.playbackRate.value = sample ? 1.25 : 4 / 3;
      const volume = ctx.createGain();
      volume.gain.value = intensity * (sample ? .15 : .22);
      if (kind === 'tick') {
        const now = ctx.currentTime;
        volume.gain.setValueAtTime(intensity * .16, now);
        volume.gain.exponentialRampToValueAtTime(.0001, now + .18);
      }
      sound.connect(volume).connect(ctx.destination);
      sound.onended = () => ctx.close();
      sound.start();
    }).catch(() => ctx.close());
    return true;
  } catch {
    return false;
  }
}

// Stream the long stereo loops so a short break doesn't decode two minutes of audio.
export function ambience(kind: Preferences['ambient'], intensity: number) {
  if (kind === 'off') return;
  const track = new Audio(`/audio/${kind}.ogg`);
  track.loop = true;
  track.volume = 0;
  let timer: ReturnType<typeof setInterval>;
  function fade(target: number) {
    clearInterval(timer);
    const start = track.volume;
    const time = performance.now();
    timer = setInterval(() => {
      const progress = Math.min(1, (performance.now() - time) / 350);
      track.volume = start + (target - start) * progress;
      if (progress === 1) {
        clearInterval(timer);
        if (!target) track.pause();
      }
    }, 20);
  }
  track.onplaying = () => fade(intensity * .18);
  void track.play().catch(() => clearInterval(timer));
  return () => {
    track.onplaying = null;
    if (track.volume) fade(0);
    else track.pause();
  };
}
