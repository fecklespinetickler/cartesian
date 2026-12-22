// Sound effects, made when they are needed, so there are no sound files. Everything is either a thock (a soft,
// low knock like a well-made key) or a wooden bar being struck, and all of it goes through a warm filter.
'use strict';
/** name: { t: knocks as [body in Hz, start, loudness], n: struck bars as [pitch, start, length, loudness], w: how much treble is let through } */
const SOUNDS = {
  right: { t: [[172, 0, .5], [214, .085, .42]], n: [[392, 0, .42, .34], [587.3, .085, .62, .4]], w: 2600 },
  part: { t: [[160, 0, .42], [176, .1, .3]], n: [[349.2, 0, .4, .3], [392, .1, .5, .26]], w: 2100 },
  wrong: { t: [[118, 0, .7], [92, .12, .6]], n: [[174.6, 0, .26, .22], [146.8, .12, .42, .24]], w: 1100 },
  unlock: { t: [[150, 0, .5], [180, .1, .44], [214, .2, .44], [260, .31, .5]], n: [[261.6, 0, .6, .3], [329.6, .1, .6, .3], [392, .2, .7, .32], [523.3, .31, 1.3, .4]], w: 2700 },
  level: { t: [[140, 0, .5], [168, .11, .46], [210, .22, .5]], n: [[293.7, 0, .5, .3], [440, .11, .5, .3], [587.3, .22, 1.1, .4], [293.7, .22, 1.2, .18]], w: 2600 },
  ach: { t: [[196, 0, .4], [220, .08, .36], [247, .16, .36], [294, .26, .44]], n: [[440, 0, .4, .26], [523.3, .08, .4, .26], [659.3, .16, .5, .28], [880, .26, 1.4, .3], [440, .26, 1.4, .16]], w: 3000 },
  quest: { t: [[180, 0, .44], [230, .1, .4]], n: [[523.3, 0, .36, .28], [698.5, .1, .8, .34]], w: 2700 },
  full: { t: [[130, 0, .5], [155, .13, .44], [185, .26, .44], [220, .39, .44], [262, .54, .55]], n: [[261.6, 0, .7, .28], [329.6, .13, .7, .28], [392, .26, .8, .3], [493.9, .39, .8, .3], [523.3, .54, 1.8, .38], [784, .54, 1.8, .2], [1046.5, .7, 1.6, .1]], w: 3000 },
  gift: { t: [[210, 0, .36], [240, .11, .32]], n: [[587.3, 0, .34, .26], [784, .11, .4, .26], [659.3, .22, .9, .28]], w: 2800 },
  finish: { t: [[110, 0, .55], [138, .16, .4]], n: [[196, 0, 1.4, .3], [293.7, .16, 1.4, .28], [493.9, .32, 1.6, .28]], w: 2200 },
  time: { t: [[150, 0, .6], [150, .3, .6], [150, .6, .6]], n: [[440, 0, .5, .26], [440, .3, .5, .26], [440, .6, .9, .3]], w: 2000 },
  start: { t: [[96, 0, .5]], n: [[146.8, 0, 1.8, .26], [220, .1, 1.8, .24], [329.6, .2, 1.9, .24], [440, .3, 2, .2]], w: 1800 },
  tap: { t: [[186, 0, .46]], n: [], w: 1900 }, key: { t: [[232, 0, .3]], n: [], w: 1700 }, space: { t: [[150, 0, .38]], n: [], w: 1300 }, back: { t: [[200, 0, .26]], n: [], w: 1200 }, snap: { t: [[310, 0, .24]], n: [], w: 2600 },
  doom: { t: [[62, 0, 1], [54, .34, .9]], n: [[73.4, 0, 2.2, .3], [77.8, .02, 2.4, .26], [110, .34, 2, .16]], w: 700 },
};
const QUIET = new Set(['tap', 'key', 'space', 'back', 'snap']);
let hush = null;
/** A second of noise, kept for the click at the front of every knock. */
function noise(c) { if (hush?.sampleRate === c.sampleRate) return hush; const b = hush = c.createBuffer(1, c.sampleRate, c.sampleRate), d = b.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1; return b; }
/** Put one sound into an audio context, starting at `at`. `up` raises it by that many semitones. Returns when it ends. */
function makeSound(c, out, name, at, up = 0) {
  const s = SOUNDS[name], k = 2 ** (up / 12), warm = c.createBiquadFilter(); warm.type = 'lowpass'; warm.frequency.value = s.w; warm.Q.value = .3; warm.connect(out); let end = at;
  const env = (peak, a, t, len) => { const g = c.createGain(); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(peak, t + a); g.gain.exponentialRampToValueAtTime(.0003, t + len); g.gain.linearRampToValueAtTime(0, t + len + .01); g.connect(warm); end = Math.max(end, t + len); return g; };
  const play = (type, hz, t, len, g, drop) => { const o = c.createOscillator(); o.type = type; o.frequency.setValueAtTime(hz * (drop || 1), t); if (drop) o.frequency.exponentialRampToValueAtTime(hz, t + .026); o.connect(g); o.start(t); o.stop(t + len + .02); };
  for (const [hz, t0, loud] of s.t) { // a body that drops in pitch, a hollow knock above it, and a breath of a click
    const j = QUIET.has(name) ? 1 + (Math.random() - .5) * .13 : 1, h = hz * j * (QUIET.has(name) ? 1 : k ** .5), t = at + t0; play('sine', h, t, .13, env(loud * 1.15, .0015, t, .13), 1.75); play('triangle', h * 2.63, t, .045, env(loud * .3, .001, t, .045), 1.2);
    const n = c.createBufferSource(), f = c.createBiquadFilter(); n.buffer = noise(c); f.type = 'bandpass'; f.frequency.value = Math.min(2400, h * 6.4); f.Q.value = .9; n.connect(f).connect(env(loud * .5, .0008, t, .02)); n.start(t, Math.random() * .9, .04);
  }
  for (const [hz, t0, len, loud] of s.n) { const t = at + t0, h = hz * k; play('sine', h, t, len, env(loud, .004, t, len)); play('sine', h * 2, t, len * .4, env(loud * .1, .003, t, len * .4)); play('sine', h * 3.93, t, .09, env(loud * .16, .002, t, .09)); }
  return end;
}
const sfxGain = vol => (vol / 100) ** 1.3 * 1.9;
/** Everything goes through one limiter, so loud settings stay clean. */
function limiter(c) { const l = c.createDynamicsCompressor(); l.threshold.value = -5; l.knee.value = 4; l.ratio.value = 16; l.attack.value = .002; l.release.value = .12; l.connect(c.destination); return l; }
let audio = null, loud = null, limit = null, freeAt = 0, tapped = 0;
/** Runs as the app opens, and again on every click, tap and key press, because most browsers hold sound back until the first one. */
function wakeSound() { try { if (!audio) { audio = new AudioContext(); limit = limiter(audio); loud = audio.createGain(); loud.connect(limit); } if (audio.state === 'suspended') audio.resume(); music.tune(); Air.tune(); } catch (e) { console.warn(e); audio = null; } }
for (const k of ['pointerup', 'keydown']) addEventListener(k, wakeSound, true);
/** Play a sound. Prizes wait for the sound before them, so they do not clash. */
function sfx(name, up = 0) {
  if (!shell.sound) return; wakeSound(); if (!audio) return; const quiet = QUIET.has(name); if (quiet && document.body.classList.contains('exam')) return; if (name === 'tap') { if (performance.now() - tapped < 170) return; tapped = performance.now(); }
  loud.gain.value = sfxGain(shell.vol); const now = audio.currentTime + (quiet ? .001 : .01), at = ['level', 'ach', 'quest', 'full', 'gift'].includes(name) ? Math.max(now, freeAt - .15) : now, end = makeSound(audio, loud, name, at, up); if (!quiet) { freeAt = end; music.duck(at, end); }
}
/** Every button knocks as it goes down, and every key does as you type, if typing sounds are on. */
addEventListener('pointerdown', e => { const b = e.target.closest?.('button,.sw,.seg label,.pick label,.plist label,.chips label,.ch-r,select'); if (b && !b.disabled && !b.closest('.kb') && !e.button) sfx('tap'); }, { capture: true, passive: true });
addEventListener('keydown', e => { if (!shell.clack || e.ctrlKey || e.metaKey || e.altKey || !e.target.matches?.('input:not([type=radio],[type=checkbox],[type=range]),textarea,[contenteditable=true]')) return; const k = e.key; if (k === 'Backspace' || k === 'Delete') sfx('back'); else if (k === ' ' || k === 'Enter') sfx('space'); else if (k.length === 1) sfx('key'); }, true);

// ---------------------------------------------------------------- the air: crickets and rain in night mode, and something worse in Hades
const Air = {
  on: {}, made: {},
  /** Which loops should be playing now. Crickets and rain can play together. */
  want() { const b = document.body.classList; if (Dark.hades) return shell.sound ? ['hades'] : []; return Dark.on && !b.contains('exam') && !b.contains('focus') ? ['night', 'rain'].filter(k => shell[k === 'rain' ? 'rain' : 'crick']) : []; },
  level(k) { return k === 'hades' ? sfxGain(shell.vol) * .42 : k === 'rain' ? ((shell.rvol ?? 40) / 100) ** 1.5 * 1.1 : ((shell.cvol ?? 50) / 100) ** 1.5 * .8; },
  tune() {
    if (!audio) return; const want = this.want();
    for (const k in this.on) { const { s, g } = this.on[k]; if (want.includes(k)) { g.gain.setTargetAtTime(this.level(k), audio.currentTime, .2); continue; } delete this.on[k]; if (k === 'night') clearTimeout(this.owl); g.gain.setTargetAtTime(0, audio.currentTime, .5); setTimeout(() => { s.stop(); g.disconnect(); }, 3000); }
    for (const k of want) { if (this.on[k]) continue; const s = audio.createBufferSource(), g = audio.createGain(); this.on[k] = { s, g }; s.buffer = this.made[k] ??= this[k](audio); s.loop = true; g.gain.value = 0; g.gain.setTargetAtTime(this.level(k), audio.currentTime + .1, k === 'hades' ? .9 : 1.4); s.connect(g).connect(limit); s.start(); if (k === 'night') this.hoot(); }
  },
  /** Write into a loop, going round the end so that there is no seam. */
  loop(c, secs, fill) { const n = Math.floor(c.sampleRate * secs), b = c.createBuffer(2, n, c.sampleRate), L = b.getChannelData(0), R = b.getChannelData(1); fill((i, v, pan) => { i = ((i % n) + n) % n; L[i] += v * Math.cos((pan + 1) * Math.PI / 4); R[i] += v * Math.sin((pan + 1) * Math.PI / 4); }, n, c.sampleRate); return b; },
  /** Seven field crickets, each with its own pitch, pace and place, over a very quiet breeze. */
  night(c) {
    return this.loop(c, 18, (put, n, r) => {
      for (const [f, gap, pulses, amp, pan, off] of [[4380, .72, 3, .1, -.6, 0], [4610, .81, 3, .075, .7, .3], [4180, 1.02, 4, .055, .15, .5], [4840, .643, 3, .035, -.9, .1], [4490, 1.2, 4, .04, .95, .7], [3960, .9, 2, .03, -.25, .4], [4725, 1.5, 5, .022, .4, .9]]) { const turns = Math.round(18 / gap), step = n / turns; for (let k = 0; k < turns; k++) { if ((k * 7 + pulses) % 11 === 0) continue; const a = k * step + off * r + (Math.random() - .5) * .05 * r, v = amp * (.75 + Math.random() * .4); for (let p = 0; p < pulses; p++) { const s = Math.floor(a + p * .034 * r), len = Math.floor(.021 * r); for (let i = 0; i < len; i++) { const e = Math.sin(Math.PI * i / len) ** 2; put(s + i, v * e * (Math.sin(TAU2 * f * i / r) + .12 * Math.sin(TAU2 * 2 * f * i / r)), pan); } } } }
      for (const pan of [-.8, .8]) { let y = 0; for (let pass = 0; pass < 2; pass++) for (let i = 0; i < n; i++) { y += ((Math.random() * 2 - 1) - y) * .018; if (pass) put(i, y * .06 * (1 + .6 * Math.sin(TAU2 * 2 * i / n + pan)), pan); } }
    });
  },
  /** Steady rain a little way off: a soft wash that swells and thins, a low hush under it, and drops landing near by on leaves, wood and puddles. */
  rain(c) {
    return this.loop(c, 24, (put, n, r) => {
      for (const pan of [-.85, 0, .85]) { let lo = 0, a = 0, b = 0, hum = 0; const turn = pan * 2.1; for (let pass = 0; pass < 2; pass++) for (let i = 0; i < n; i++) { const w = Math.random() * 2 - 1; a += (w - a) * .32; b += (a - b) * .32; lo += (b - lo) * .045; hum += (w - hum) * .007; if (pass) put(i, ((b - lo) * .15 * (1 + .22 * Math.sin(TAU2 * i / n + turn) + .13 * Math.sin(TAU2 * 3 * i / n + turn * 2)) + hum * .34), pan); } }
      for (let k = 0; k < 24 * 26; k++) { // a drop is a very short note that rises as its bubble closes, or a dull tick on a leaf
        const s = Math.floor(Math.random() * n), pan = Math.random() * 1.9 - .95, near = Math.random() ** 3, wet = Math.random() < .3, f = wet ? 620 + Math.random() * 900 : 1500 + Math.random() * 2300, len = Math.floor((wet ? .045 : .012) * r), v = (wet ? .05 : .034) * (.15 + near); let ph = 0;
        for (let i = 0; i < len; i++) { const x = i / len; ph += TAU2 * f * (wet ? 1 + .35 * x : 1 - .3 * x) / r; put(s + i, v * Math.min(1, i / 24) * (1 - x) ** 3 * Math.sin(ph), pan); }
      }
    });
  },
  /** Now and then, an owl a long way off. */
  hoot() { this.owl = setTimeout(() => { if (!this.on.night || !audio) return; const t = audio.currentTime + .05, f = audio.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 900; f.connect(this.on.night.g); for (const [at, hz, len, v] of [[0, 392, .28, .05], [.46, 370, .16, .04], [.68, 370, .16, .04], [1, 349, .62, .055]]) { const o = audio.createOscillator(), g = audio.createGain(); o.frequency.setValueAtTime(hz * .96, t + at); o.frequency.linearRampToValueAtTime(hz, t + at + .08); o.frequency.linearRampToValueAtTime(hz * .95, t + at + len); g.gain.setValueAtTime(0, t + at); g.gain.linearRampToValueAtTime(v, t + at + .07); g.gain.linearRampToValueAtTime(0, t + at + len); o.connect(g).connect(f); o.start(t + at); o.stop(t + at + len + .02); } this.hoot(); }, 38000 + Math.random() * 70000); },
  /** A slow heartbeat under two low notes that almost agree, and wind with nowhere to go. */
  hades(c) {
    return this.loop(c, 16, (put, n, r) => {
      for (const [hz, a, pan] of [[41, .2, 0], [43.5, .16, -.4], [61.5, .09, .5], [86.75, .035, -.7], [92, .03, .7]]) for (let i = 0; i < n; i++) put(i, a * Math.sin(TAU2 * Math.round(hz * 16) / 16 * i / r) * (.75 + .25 * Math.sin(TAU2 * i / n * 2 + hz)), pan);
      for (const pan of [-.9, .9]) { let y = 0, z = 0; for (let pass = 0; pass < 2; pass++) for (let i = 0; i < n; i++) { y += ((Math.random() * 2 - 1) - y) * .03; z += (y - z) * .05; if (pass) put(i, (y - z) * .24 * (.45 + .55 * Math.sin(Math.PI * (i / n * 3 + (pan > 0 ? .35 : 0))) ** 2), pan); } }
      for (let k = 0; k < 12; k++) for (const [d, v] of [[0, .5], [.27, .34]]) { const s = Math.floor((k * 16 / 12 + d) * r), len = Math.floor(.26 * r); let ph = 0; for (let i = 0; i < len; i++) { ph += TAU2 * (46 + 40 * Math.exp(-i / r * 45)) / r; put(s + i, v * Math.exp(-i / r * 17) * Math.min(1, i / 60) * Math.sin(ph), 0); } }
    });
  },
};
const TAU2 = Math.PI * 2;
