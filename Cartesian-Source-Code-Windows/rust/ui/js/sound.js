// Sound effects, made from a few notes when they are needed, so there are no sound files.
'use strict';
/** name: [notes as [pitch in Hz, start, length, loudness]], the brightness of the tone] */
const SOUNDS = {
  right: [[[659.3, 0, .28, .5], [987.8, .085, .42, .55]], 1],
  part: [[[587.3, 0, .26, .45], [659.3, .1, .34, .4]], .7],
  wrong: [[[220, 0, .22, .5], [174.6, .11, .36, .5]], .25],
  unlock: [[[523.3, 0, .4, .42], [659.3, .09, .4, .42], [784, .18, .45, .44], [1046.5, .27, .9, .5], [1568, .4, .8, .16]], 1],
  level: [[[392, 0, .3, .42], [523.3, .1, .3, .42], [784, .2, .7, .5], [1046.5, .2, .7, .22]], .9],
  ach: [[[587.3, 0, .3, .38], [880, .08, .3, .4], [1174.7, .16, .34, .42], [1760, .26, 1.1, .34], [1479.98, .26, 1.1, .2]], 1],
  quest: [[[698.5, 0, .22, .4], [880, .09, .22, .4], [1046.5, .18, .5, .45]], .9],
  full: [[[392, 0, .5, .36], [523.3, .12, .5, .36], [659.3, .24, .5, .38], [784, .36, .6, .4], [1046.5, .5, 1.4, .5], [1318.5, .5, 1.4, .26], [2093, .66, 1.2, .12]], 1],
  gift: [[[783.99, 0, .2, .36], [1174.7, .1, .24, .38], [987.8, .2, .24, .34], [1568, .3, .7, .34]], .9],
  finish: [[[261.6, 0, 1.3, .36], [392, .12, 1.3, .34], [659.3, .24, 1.4, .36]], .6],
  time: [[[880, 0, .7, .42], [880, .32, .9, .42]], .8],
  start: [[[220, 0, 1.6, .3], [329.6, .07, 1.6, .28], [493.9, .14, 1.7, .28], [740, .21, 1.9, .26]], .5],
  tap: [[[523.3, 0, .07, .16]], .3], key: [[[784, 0, .045, .12]], .2],
};
/** Put one sound into an audio context, starting at `at`. `up` raises it by that many semitones. Returns when it ends. */
function makeSound(c, out, name, at, up = 0) {
  const [notes, bright] = SOUNDS[name]; let end = at;
  for (const [hz, t, len, loud] of notes) for (const [times, share, short] of [[1, 1, 1], [2, .22 * bright, .6], [3.98, .12 * bright, .22]]) {
    const o = c.createOscillator(), g = c.createGain(), s = at + t, e = s + len * short; o.frequency.value = hz * times * 2 ** (up / 12);
    g.gain.setValueAtTime(0, s); g.gain.linearRampToValueAtTime(loud * share, s + .006); g.gain.exponentialRampToValueAtTime(.0004, e); g.gain.linearRampToValueAtTime(0, e + .01); o.connect(g).connect(out); o.start(s); o.stop(e + .02); end = Math.max(end, e);
  }
  return end;
}
const sfxGain = vol => (vol / 100) ** 1.3 * 1.7;
/** Everything goes through one limiter, so loud settings stay clean. */
function limiter(c) { const l = c.createDynamicsCompressor(); l.threshold.value = -5; l.knee.value = 4; l.ratio.value = 16; l.attack.value = .002; l.release.value = .12; l.connect(c.destination); return l; }
let audio = null, loud = null, limit = null, freeAt = 0;
/** Runs as the app opens, and again on every click, tap and key press, because most browsers hold sound back until the first one. */
function wakeSound() { try { if (!audio) { audio = new AudioContext(); limit = limiter(audio); loud = audio.createGain(); loud.connect(limit); } if (audio.state === 'suspended') audio.resume(); music.tune(); } catch (e) { console.warn(e); audio = null; } }
for (const k of ['pointerup', 'keydown']) addEventListener(k, wakeSound, true);
/** Play a sound. Prizes wait for the sound before them, so they do not clash. */
function sfx(name, up = 0) {
  if (!shell.sound) return; wakeSound(); if (!audio) return; const quiet = name === 'tap' || name === 'key'; if (quiet && document.body.classList.contains('exam')) return;
  loud.gain.value = sfxGain(shell.vol); const now = audio.currentTime + .01, at = ['level', 'ach', 'quest', 'full', 'gift'].includes(name) ? Math.max(now, freeAt - .15) : now, end = makeSound(audio, loud, name, at, up); if (!quiet) { freeAt = end; music.duck(at, end); }
}
