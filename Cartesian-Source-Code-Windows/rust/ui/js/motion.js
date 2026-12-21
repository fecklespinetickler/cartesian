// Movement shared by every screen. A screen is redrawn whole when something on it changes, so this remembers where
// things were and carries them to where they are now. Nothing here runs when movement is turned off.
'use strict';
const GLIDE = 'cubic-bezier(.16,1,.3,1)';
const Motion = {
  from: null, tab: null, flip: null,
  get off() { return Scene.still || document.hidden; },
  start() {
    const note = e => {
      if (this.off || !e.target.closest) return; const s = e.target.closest('.seg'), t = e.target.closest('[role=tab]'), c = s?.querySelector(':checked + span'), now = performance.now();
      if (c) this.from = { name: s.querySelector('input').name, r: this.box(c, s), at: now };
      if (t) { const l = t.closest('[role=tablist]'), o = l?.querySelector('[aria-selected=true]'); if (o && o !== t) { this.tab = { r: this.box(o, l), at: now }; l.classList.add('gliding'); setTimeout(() => l.classList.remove('gliding'), 600); requestAnimationFrame(() => l.isConnected && this.under(l)); } }
    };
    addEventListener('pointerdown', note, true); addEventListener('keydown', note, true);
    addEventListener('change', e => { if (this.off) return; const t = e.target; if (t.closest('.seg') && this.from?.name === t.name) { this.from.at = performance.now(); this.slide(t.closest('.seg')); } if (t.matches('.sw input')) this.flip = { k: t.dataset.chg, on: t.checked, at: performance.now() }; }, true);
    addEventListener('pointerdown', e => { if (this.off || e.button || document.body.classList.contains('exam') || !e.target.closest?.('button:not(:disabled),label,.ch-r')) return; const i = document.createElement('i'); i.className = 'tap'; i.style.left = e.clientX + 'px'; i.style.top = e.clientY + 'px'; document.body.append(i); i.onanimationend = () => i.remove(); setTimeout(() => i.remove(), 900); }, { capture: true, passive: true });
  },
  box(a, b) { const r = a.getBoundingClientRect(), o = b.getBoundingClientRect(); return { x: r.left - o.left, y: r.top - o.top, w: r.width, h: r.height }; },
  /** Move the chosen part of a row of options from the old choice to the new one. */
  slide(s) {
    const c = s.querySelector(':checked + span'), f = this.from; if (!c || !f) return; const n = this.box(c, s), gone = performance.now() - f.at; if (gone > 420 || (n.x === f.r.x && n.y === f.r.y)) return;
    s.querySelector('.glide')?.remove(); const i = document.createElement('i'); i.className = 'glide'; s.prepend(i); s.classList.add('gliding'); const at = r => ({ transform: `translate(${r.x}px,${r.y}px)`, width: r.w + 'px', height: r.h + 'px' }), a = i.animate([at(f.r), at(n)], { duration: 420, easing: GLIDE, fill: 'both' }); a.currentTime = gone; a.onfinish = () => { i.remove(); if (!s.querySelector('.glide')) s.classList.remove('gliding'); };
  },
  under(l) { const o = l.querySelector('[aria-selected=true]'), f = this.tab; if (!o || !f || !l.matches('.tabs')) return; const n = this.box(o, l), gone = performance.now() - f.at; if (gone > 480 || (n.x === f.r.x && n.y === f.r.y)) return; const pad = 36; try { o.animate([{ transform: `translate(${f.r.x - n.x}px,${f.r.y - n.y}px) scaleX(${(f.r.w - pad) / Math.max(1, n.w - pad)})` }, { transform: 'none' }], { duration: 480, easing: GLIDE, pseudoElement: '::after' }).currentTime = gone; } catch { } },
  /** Count a number up or down to its value, leaving the words around it alone. */
  count(e, from = 0) {
    const t = [...e.childNodes].find(n => n.nodeType === 3 && /\d/.test(n.data)); if (!t) return; const full = t.data, m = full.match(/\d+/), to = +m[0]; if (from === to || to > 1e7) return; const t0 = performance.now(), a = full.slice(0, m.index), b = full.slice(m.index + m[0].length);
    const step = now => { if (!t.isConnected) return; const k = Math.min(1, (now - t0) / 800); t.data = k < 1 ? a + Math.round(from + (to - from) * (1 - (1 - k) ** 4)) + b : full; if (k < 1) requestAnimationFrame(step); }; t.data = a + from + b; requestAnimationFrame(step); setTimeout(() => { if (t.isConnected) t.data = full; }, 1000);
  },
  nums: m => [...m.querySelectorAll('.grade > b, b.num, .tabs .num, .gain')].filter(e => !e.closest('.pwrap,.qbar')),
  read: e => +([...e.childNodes].find(n => n.nodeType === 3 && /\d/.test(n.data))?.data.match(/\d+/)[0] ?? NaN),
  bars: m => [...m.querySelectorAll('.bar i')], level: i => parseFloat(i.style.getPropertyValue('--m')) || 0,
  before(m, how) { return this.off || how !== 'upd' ? null : { n: this.nums(m).map(this.read), b: this.bars(m).map(this.level) }; },
  after(m, how, was) {
    if (this.off || document.body.classList.contains('exam')) return; const n = this.nums(m), b = this.bars(m);
    if (how !== 'upd') { for (const e of n) if (e.matches('.grade > b, .gain, p b.num')) this.count(e); return; }
    if (was?.n.length === n.length) n.forEach((e, i) => { if (Number.isFinite(was.n[i])) this.count(e, was.n[i]); }); if (was?.b.length === b.length) b.forEach((e, i) => { const v = this.level(e); if (v !== was.b[i]) e.animate([{ width: was.b[i] + '%' }, { width: v + '%' }], { duration: 700, easing: GLIDE }); });
    if (this.from) for (const s of m.querySelectorAll('.seg')) if (s.querySelector('input')?.name === this.from.name) this.slide(s); for (const l of m.querySelectorAll('.tabs[role=tablist]')) this.under(l);
    const f = this.flip, gone = f && performance.now() - f.at; if (f && gone < 300) for (const x of m.querySelectorAll('.sw input')) if (x.dataset.chg === f.k && x.checked === f.on) try { x.animate([{ transform: f.on ? 'none' : 'translateX(20px)' }, { transform: f.on ? 'translateX(20px)' : 'none' }], { duration: 300, easing: GLIDE, pseudoElement: '::after' }).currentTime = gone; } catch { }
  },
  /** Something is about to be hidden: leave a copy behind that fades. */
  fade(e) { if (this.off) return; const c = e.cloneNode(true); for (const x of [c, ...c.children]) x.style.animation = 'none'; e.after(c); this.gone(c); },
  /** Fade something out, then take it away. */
  gone(e) { if (!e) return; if (this.off || !e.isConnected) return e.remove(); e.style.pointerEvents = 'none'; e.inert = true; const end = () => e.remove(); e.animate([{}, { opacity: 0, transform: 'translateY(-6px) scale(.97)' }], { duration: 150, easing: 'ease-in', fill: 'forwards' }).onfinish = end; setTimeout(end, 260); },
};
Motion.start();
