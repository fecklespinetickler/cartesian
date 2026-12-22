// Night mode: a darker, quieter version of whichever theme is on, with a small sky, crickets and rain.
// Hades mode: what the app turns into while someone is brave enough to be in it.
'use strict';
const HADES = 'Ḫ̷́̀͝a̵͇͈̗͒d̵̗͕̻̊e̸̖̽͠͝s̶͚̯̉̾ ̵̥̱̖̓͑͌M̶̧̬̉ö̸̖̱́̀d̸̻̓ȇ̵̹̭̮', hadesName = `<span class="zalgo" role="text" aria-label="Hades mode"><span aria-hidden="true">${HADES}</span></span>`;
const Dark = {
  /** After dark is from eight in the evening until six. */
  get on() { const h = new Date().getHours(); return shell.night === 'on' || (shell.night === 'auto' && (h >= 20 || h < 6)); },
  hades: false, sky: null,
  /** Which screens belong to Hades: choosing that difficulty, the cover of a paper set at it, and the paper. */
  look() { const was = this.hades; this.hades = (view === 'mocks' && set.diff === 'hades') || (view === 'cover' && coverAt === 'hades') || (view === 'paper' && P?.diff === 'hades'); if (was !== this.hades) { document.body.classList.toggle('hades', this.hades); if (this.hades) sfx('doom'); dress(); } Air.tune(); },
  /** Stars and fireflies over the background. */
  stars(g, w, h, t) {
    if (this.sky?.w !== w || this.sky?.h !== h) { const r = fixed(4242); this.sky = { w, h, s: Array.from({ length: Math.round(Math.min(150, w * h / 9000)) }, () => [r() * w, r() ** 1.6 * h * .8, .5 + r() * 1.1, r() * TAU]), f: Array.from({ length: 11 }, () => [r() * w, h * (.45 + r() * .5), r() * TAU, .5 + r()]) }; }
    g.save(); g.fillStyle = '#eaf1ff'; for (const [x, y, s, a] of this.sky.s) { g.globalAlpha = .16 + .3 * (.5 + .5 * Math.sin(t * .9 + a * 5)); g.beginPath(); g.arc(x, y, s, 0, TAU); g.fill(); }
    const mx = w * .86, my = h * .15, mr = Math.min(w, h) * .042; g.globalAlpha = .5; g.beginPath(); g.arc(mx, my, mr, .5, TAU + .5 - 1.9); g.arc(mx + mr * .52, my - mr * .3, mr * .86, TAU - 1.05, .93, true); g.closePath(); g.fill();
    for (const [x, y, a, v] of this.sky.f) { const X = x + Math.sin(t * .21 * v + a) * 70 + Math.sin(t * .53 * v + a * 2) * 24, Y = y + Math.cos(t * .27 * v + a) * 36, k = Math.max(0, Math.sin(t * .8 * v + a * 3)) ** 3; if (k < .02) continue; const d = g.createRadialGradient(X, Y, 0, X, Y, 13); d.addColorStop(0, 'rgba(226,255,140,.95)'); d.addColorStop(.2, 'rgba(206,245,110,.5)'); d.addColorStop(1, 'rgba(190,240,90,0)'); g.globalAlpha = k * .8; g.fillStyle = d; g.beginPath(); g.arc(X, Y, 13, 0, TAU); g.fill(); } g.restore();
  },
};
setInterval(() => { if (shell.night === 'auto' && Dark.was !== Dark.on) { Dark.was = Dark.on; dress(); Air.tune(); } }, 30000);

// ---------------------------------------------------------------- things only the screens see, told to Rust for the achievements
const told = new Set(), did = (k, v = '') => { api('did', { k, v }).catch(() => { }); }, didSym = k => { if (/^[\x00-\x7f]$/.test(k) || told.has(k)) return; told.add(k); did('symbols', k); };
/** The hour and the date when a question is answered. Each counts once a sitting. */
function hours() {
  const d = new Date(), h = d.getHours(), l = [], day = { '2-14': 'piday', '3-1': 'fools', '11-25': 'xmas' }[`${d.getMonth()}-${d.getDate()}`]; if (h < 4) l.push('owl'); if (h >= 5 && h < 7) l.push('lark'); if (day) l.push(day); if (Dark.hades && d.getMonth() === 9 && d.getDate() === 31) l.push('ween'); if (Dark.on && JSON.stringify(shell.pfp || '').includes('"cat"')) l.push('catnight');
  for (const k of l) if (!told.has(k)) { told.add(k); did(k); }
}
{ const code = 'ArrowUp ArrowUp ArrowDown ArrowDown ArrowLeft ArrowRight ArrowLeft ArrowRight b a'.split(' '); let at = 0; addEventListener('keydown', e => { at = e.key === code[at] ? at + 1 : e.key === code[0] ? 1 : 0; if (at === code.length) { at = 0; burst(); sfx('gift'); did('code'); } }); }