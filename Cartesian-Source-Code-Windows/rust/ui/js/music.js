// The music: one lo-fi soundtrack of recordings that come with the app, in a new order each time. It is on or off.
'use strict';
const music = {
  on: false, el: null, list: [], i: 0, fade: 0, low: 1,
  want() { return shell.music && !document.body.classList.contains('focus') && !document.body.classList.contains('exam'); },
  level() { return Math.min(1, (shell.mvol / 100) ** 1.5 * .95 * this.low); },
  /** Look at the settings and the screen, and start, fade or stop to match. The app's own window plays at once; a browser may hold sound back until the first tap. */
  tune() { if (!audio) return; const w = this.want(); if (w && !this.on) { this.on = true; this.start(); } else if (!w && this.on) { this.on = false; this.halt(.9); } if (this.el && !this.fade) this.el.volume = this.level(); },
  /** Bring the recording in or out over s seconds. */
  swell(e, to, s, end) { const from = e.volume, t0 = performance.now(), id = setInterval(() => { const k = Math.min(1, (performance.now() - t0) / 1000 / s); e.volume = Math.min(1, Math.max(0, from + (to() - from) * k)); if (k === 1) { clearInterval(id); end?.(); } }, 40); return id; },
  halt(s) { const e = this.el; if (!e) return; this.el = null; clearInterval(this.fade); this.fade = 0; e.onended = e.onerror = e.onplaying = null; this.swell(e, () => 0, s, () => { e.pause(); e.removeAttribute('src'); e.load(); }); },
  async start() {
    if (!this.list.length) { const l = await api('ost').catch(() => []); for (let i = l.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [l[i], l[j]] = [l[j], l[i]]; } this.list = l; } if (!this.on || this.el || !this.list.length) return;
    const e = this.el = new Audio(); e.volume = 0; let bad = 0; const next = () => { if (this.el !== e) return; e.volume = 0; e.src = this.list[this.i %= this.list.length].src; e.play().catch(x => { if (x.name === 'NotAllowedError' && this.el === e) { this.el = null; this.on = false; } }); }; // tried again at the first tap or key
    e.onplaying = () => { bad = 0; clearInterval(this.fade); this.fade = this.swell(e, () => this.level(), 1.6, () => { this.fade = 0; }); }; e.onended = () => { this.i++; next(); };
    e.onerror = () => { if (this.el !== e) return; if (++bad < Math.min(4, this.list.length)) { this.i++; next(); } else this.el = null; }; next(); // without its folder of music the web page is simply quiet
  },
  /** Step back for a moment while a sound effect plays. */
  duck(a, b) { if (!this.el || this.fade) return; this.low = .55; this.tune(); clearTimeout(this.up); this.up = setTimeout(() => { this.low = 1; if (this.el && !this.fade) this.fade = this.swell(this.el, () => this.level(), .5, () => { this.fade = 0; }); }, Math.max(100, (b - a) * 1000)); },
};