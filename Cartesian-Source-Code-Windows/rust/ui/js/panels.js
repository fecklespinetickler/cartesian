// Where the calculator and the notepad sit. Drag one by its top: it snaps to a side, the top or bottom, or a
// corner, and the page makes room for it. Anywhere else it floats. Two on one side share it.
'use strict';
const SPOTS = { tl: 'Top left', top: 'Top', tr: 'Top right', left: 'Left', free: 'Floating', right: 'Right', bl: 'Bottom left', bottom: 'Bottom', br: 'Bottom right' };
const SLIM = matchMedia('(max-width:700px)');
const Panels = {
  M: 14, G: 10, places: null, size: { calc: [420, 640], notes: [410, 520] }, menu: null,
  el: id => $(id === 'calc' ? '#dock' : '#notes'), idOf: e => e.id === 'dock' ? 'calc' : 'notes',
  open(id) { const e = this.el(id); return !e.hidden && !e.classList.contains('bye'); },
  get all() { this.places ||= { calc: {}, notes: {}, ...(shell.panels || {}) }; return this.places; },
  /** Side a spot belongs to: which column or row it takes. */
  side: at => at === 'top' || at === 'bottom' ? at : 'tl bl left'.includes(at) ? 'left' : 'right',
  /** Work out every rectangle, and how much room the page gives up, for these places. */
  plan(places, open) {
    const W = innerWidth, H = innerHeight, { M, G } = this, rects = {}, pad = { left: 0, right: 0, top: 0, bottom: 0 }, at = {}, on = { left: [], right: [], top: [], bottom: [] }, lim = (v, a, b) => Math.max(a, Math.min(Math.max(a, b), v));
    for (const id of open) { // one that has never been moved goes where there is room
      let a = places[id].at; if (!a) { const o = open.find(x => x !== id && places[x].at && places[x].at !== 'free') || (id === 'notes' && open.includes('calc') ? 'calc' : ''), s = o ? this.side(places[o].at || 'right') : ''; a = s !== 'right' ? 'right' : W > 1500 ? 'left' : 'right'; }
      if (W < 860 && a !== 'free' && a !== 'top') a = 'bottom'; at[id] = a; if (a === 'free') { const p = places[id], [w0, h0] = this.size[id], w = lim(p.w || w0, 300, W - 2 * M), h = lim(p.h || Math.min(h0, H * .8), 260, H - 2 * M); rects[id] = { x: lim(p.x ?? W - w - 40, M, W - w - M), y: lim(p.y ?? 60, M, H - h - M), w, h }; } else on[this.side(a)].push(id);
    }
    const want = (l, i, lo, hi) => l.length ? lim(Math.max(...l.map(id => places[id][i] || (i === 's' ? this.size[id][0] : Math.min(440, H * .5)))), lo, hi) : 0; let l = want(on.left, 's', 320, W * .6), r = want(on.right, 's', 320, W * .6); const least = 400, over = l + r + (l ? M + G : 0) + (r ? M + G : 0) + least - W; if (over > 0) { const k = l + r; l -= over * l / k; r -= over * r / k; if (l) l = Math.max(280, l); if (r) r = Math.max(280, r); }
    pad.left = l ? l + M + G : 0; pad.right = r ? r + M + G : 0; let t = want(on.top, 'v', 240, H * .7), b = want(on.bottom, 'v', 240, H * .7); const tall = t + b + 2 * M + 180 - H; if (tall > 0 && t && b) { t -= tall / 2; b -= tall / 2; } pad.top = t ? t + M + G : 0; pad.bottom = b ? b + M + G : 0;
    const rank = id => ({ t: -1e6, b: 1e6 }[at[id].length === 2 ? at[id][0] : ''] || 0) + (places[id].o || 0);
    for (const s of ['left', 'right']) { const ids = on[s].sort((a, b) => rank(a) - rank(b)), w = s === 'left' ? l : r, x = s === 'left' ? M : W - M - w; if (ids.length === 1) { const a = at[ids[0]], half = a.length === 2, k = places[ids[0]].k || .5, h = half ? (H - 2 * M - G) * (a[0] === 't' ? k : 1 - k) : H - 2 * M; rects[ids[0]] = { x, w, h, y: half && a[0] === 'b' ? H - M - h : M }; } else if (ids.length) { const k = lim(places[ids[0]].k || .5, .25, .75), h = (H - 2 * M - G) * k; rects[ids[0]] = { x, w, y: M, h }; rects[ids[1]] = { x, w, y: M + h + G, h: H - 2 * M - G - h }; } }
    for (const s of ['top', 'bottom']) { const ids = on[s].sort((a, b) => (places[a].o || 0) - (places[b].o || 0)), x = pad.left || M, w = W - x - (pad.right || M), h = s === 'top' ? t : b, y = s === 'top' ? M : H - M - h; if (ids.length === 1) rects[ids[0]] = { x, y, w, h }; else if (ids.length) { const k = lim(places[ids[0]].k || .5, .25, .75), a = (w - G) * k; rects[ids[0]] = { x, y, w: a, h }; rects[ids[1]] = { x: x + a + G, y, w: w - G - a, h }; } }
    return { rects, pad, at, on };
  },
  get showing() { return ['calc', 'notes'].filter(id => this.open(id)); },
  /** Put everything in its place. */
  lay() {
    const open = this.showing, b = document.body, A = $('#app'); b.classList.toggle('docked', open.includes('calc')); b.classList.toggle('noted', open.includes('notes')); this.shut();
    if (SLIM.matches) { A.style.padding = ''; b.classList.remove('tight', 'norail'); let top = false; for (const id of ['calc', 'notes']) { const e = this.el(id), up = this.all[id].ph === 'top'; for (const k of ['left', 'top', 'width', 'height']) e.style[k] = ''; e.dataset.at = up ? 'ptop' : 'pbot'; if (up && open.includes(id)) top = true; } b.classList.toggle('ptop', top); b.classList.toggle('pbot', open.some(id => this.all[id].ph !== 'top')); return; }
    b.classList.remove('ptop', 'pbot'); const p = this.plan(this.all, open), q = p.pad; for (const id of open) { const e = this.el(id), r = p.rects[id]; e.dataset.at = p.at[id]; e.dataset.pair = this.pairOf(p, id); this.set(e, r); } A.style.padding = open.length ? `${q.top}px ${q.right}px ${q.bottom}px ${q.left}px` : ''; const narrow = open.length > 0 && innerWidth - q.left - q.right < 930; b.classList.toggle('tight', narrow); b.classList.toggle('norail', narrow || open.length > 0 && innerHeight - q.top - q.bottom < 600); clearTimeout(this.t); this.t = setTimeout(() => { pill(); fitPads(); }, 480);
  },
  pairOf(p, id) { const s = Object.keys(p.on).find(s => p.on[s].includes(id)), l = p.on[s]; return l?.length === 2 && l[0] === id ? (s === 'left' || s === 'right' ? 'up' : 'lf') : ''; },
  set(e, r) { Object.assign(e.style, { left: r.x + 'px', top: r.y + 'px', width: r.w + 'px', height: r.h + 'px' }); },
  save() { later('panels', () => api('set', { k: 'panels', v: this.all }), 400); },
  /** Move one to a spot. */
  put(id, at, more = {}) { const p = this.all[id]; Object.assign(p, more, { at }); this.glide(); this.lay(); this.save(); },
  glide() { for (const id of this.showing) { const e = this.el(id); e.classList.add('gliding1'); clearTimeout(e._g); e._g = setTimeout(() => e.classList.remove('gliding1'), 420); } },

  // ---------------------------------------------------------------- the top of each panel
  /** The buttons at the right of a panel's top: where it goes, and close. */
  tools: (id, close) => `<button type="button" data-pn="menu" class="pnb" title="Choose where this goes. You can also drag it by the top, or press Alt+Shift and an arrow." aria-label="Choose where this goes" aria-haspopup="true">${ic('spots9')}</button>${close}`,
  grips: ['n', 's', 'e', 'w', 'se'].map(g => `<i class="pgrip g-${g}" data-grip="${g}"></i>`).join(''),
  shut() { this.menu?.remove(); this.menu = null; },
  choose(id, b) {
    if (this.menu) return this.shut(); const m = this.menu = document.createElement('div'), r = b.getBoundingClientRect(), now = this.el(id).dataset.at; m.id = 'pnmenu'; m.setAttribute('role', 'menu'); const spots = SLIM.matches ? [['ptop', 'Top'], ['pbot', 'Bottom']] : Object.entries(SPOTS); m.className = SLIM.matches ? 'two' : ''; m.innerHTML = spots.map(([k, t]) => `<button type="button" role="menuitem" data-spot="${k}" class="sp-${k}" title="${t}" aria-label="${t}" aria-current="${k === now}"><i></i></button>`).join(''); document.body.append(m); m.style.left = Math.max(8, Math.min(innerWidth - m.offsetWidth - 8, r.right - m.offsetWidth)) + 'px'; m.style.top = (r.bottom + m.offsetHeight + 8 > innerHeight ? r.top - m.offsetHeight - 6 : r.bottom + 6) + 'px';
    m.onclick = e => { const k = e.target.closest('button')?.dataset.spot; if (!k) return; this.shut(); if (k[0] === 'p') { this.all[id].ph = k === 'ptop' ? 'top' : ''; this.lay(); this.save(); } else this.put(id, k, { o: 0 }); sfx('tap'); b.focus({ preventScroll: true }); }; m.onkeydown = e => { if (e.key === 'Escape') { e.stopPropagation(); this.shut(); b.focus(); } }; $('[aria-current=true]', m)?.focus({ preventScroll: true });
  },
  /** Where dropping it here would put it. */
  zone(x, y) {
    const W = innerWidth, H = innerHeight, L = x < 64, R = x > W - 64; if (W >= 860 && (L || R)) { const s = L ? 'l' : 'r'; return y < H * .24 ? 't' + s : y > H * .76 ? 'b' + s : L ? 'left' : 'right'; } if (y < 30) return 'top'; if (y > H - 46) return 'bottom'; return 'free';
  },
  drag(id, e) {
    const p = this.el(id), r0 = p.getBoundingClientRect(), t = e.target, field = t.matches('input'); if (field && t === document.activeElement) return; if (field) e.preventDefault(); let on = false, r, dx, dy, at = null, ghost = null; const thin = SLIM.matches, others = this.showing.filter(x => x !== id);
    const start = () => {
      on = true; this.shut(); p.classList.add('drag'); document.body.classList.add('moving'); if (thin) return; const [w0, h0] = this.size[id], k = this.all[id], w = k.at === 'free' ? r0.width : Math.min(r0.width, k.w || w0), h = k.at === 'free' ? r0.height : Math.min(r0.height, k.h || Math.min(h0, innerHeight * .7)); r = { w, h }; dx = Math.min((e.clientX - r0.left) / r0.width * w, w - 20); dy = e.clientY - r0.top; ghost = document.createElement('div'); ghost.id = 'snap'; document.body.append(ghost);
    }, go = x => {
      if (!on) { if (Math.hypot(x.clientX - e.clientX, x.clientY - e.clientY) < 6) return; start(); } if (thin) { p.style.translate = `0 ${x.clientY - e.clientY}px`; return; }
      r.x = x.clientX - dx; r.y = Math.max(4, x.clientY - dy); const a = this.zone(x.clientX, x.clientY); if (a === 'free') this.stick(r, others); this.set(p, r); const next = { ...this.all, [id]: { ...this.all[id], at: a, o: this.side(a) === a && a !== 'left' && a !== 'right' ? x.clientX : x.clientY } }; for (const o of others) next[o] = { ...next[o], o: this.mid(o, a) }; const key = a + (others.length ? next[id].o > next[others[0]].o : ''); if (key !== at) { at = key; if (a === 'free') ghost.className = ''; else { const q = this.plan(next, [...others, id]).rects[id]; this.set(ghost, q); ghost.className = 'on'; sfx('tap'); } } this.next = next;
    }, up = x => {
      removeEventListener('pointermove', go); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); p.classList.remove('drag'); document.body.classList.remove('moving'); ghost?.remove(); if (!on) { if (field && x.type === 'pointerup') { t.focus(); t.select(); } return; }
      if (thin) { p.style.translate = ''; this.all[id].ph = x.clientY < innerHeight * .42 ? 'top' : ''; this.lay(); this.save(); return; } const n = this.next[id]; this.places = this.next; if (n.at === 'free') Object.assign(n, { x: r.x, y: r.y, w: r.w, h: r.h }); this.glide(); this.lay(); this.save();
    }; addEventListener('pointermove', go); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  },
  mid(id, a) { const b = this.el(id).getBoundingClientRect(); return a === 'top' || a === 'bottom' ? b.left + b.width / 2 : b.top + b.height / 2; },
  /** A floating panel lines up with the window and with the other panel when it is nearly there. */
  stick(r, others) {
    const M = this.M, X = [M, innerWidth - M - r.w], Y = [M, innerHeight - M - r.h]; for (const o of others) { const b = this.el(o).getBoundingClientRect(); X.push(b.left, b.right - r.w, b.right + this.G, b.left - this.G - r.w); Y.push(b.top, b.bottom - r.h, b.bottom + this.G, b.top - this.G - r.h); } const one = (v, l) => { const q = l.filter(q => Math.abs(q - v) < 12).sort((a, b) => Math.abs(a - v) - Math.abs(b - v))[0]; return q ?? v; }; r.x = one(r.x, X); r.y = one(r.y, Y);
  },
  /** Pull an edge: the width or height of where it is docked, the split between two, or a floating panel's size. */
  grip(id, g, e) {
    e.preventDefault(); const p = this.el(id), r = p.getBoundingClientRect(), k = this.all[id], at = p.dataset.at, pair = p.dataset.pair; p.classList.add('drag'); document.body.classList.add('moving'); const other = this.showing.find(x => x !== id);
    const go = x => {
      const X = x.clientX - e.clientX, Y = x.clientY - e.clientY; if (at === 'free') { if (g === 'w') { k.w = Math.max(300, r.width - X); k.x = r.right - k.w; } if (g === 'n') { k.h = Math.max(260, r.height - Y); k.y = r.bottom - k.h; } if (g.includes('e')) k.w = r.width + X; if (g[0] === 's') k.h = r.height + Y; k.x ??= r.left; k.y ??= r.top; k.w ??= r.width; k.h ??= r.height; }
      else if (pair === 'up' && g === 's') k.k = (r.height + Y) / (innerHeight - 2 * this.M - this.G); else if (pair === 'lf' && g === 'e') { const b = this.el(other).getBoundingClientRect(); k.k = (r.width + X) / (b.right - r.left - this.G); } else if (at.length === 2 && (g === 's' || g === 'n')) { const h = (g === 's' ? r.height + Y : r.height - Y) / (innerHeight - 2 * this.M - this.G); k.k = Math.max(.25, Math.min(.75, g === 's' ? h : 1 - h)); }
      else { const s = this.side(at), v = s === 'left' ? r.width + X : s === 'right' ? r.width - X : s === 'top' ? r.height + Y : r.height - Y, f = s === 'left' || s === 'right' ? 's' : 'v'; for (const i of this.showing) if (i === id || this.side(this.el(i).dataset.at) === s && this.el(i).dataset.at !== 'free') this.all[i][f] = Math.round(v); } this.lay();
    }, up = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); p.classList.remove('drag'); document.body.classList.remove('moving'); this.save(); }; addEventListener('pointermove', go); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  },
  /** Alt+Shift and an arrow, like moving a window: a side first, then a corner of it. */
  nudge(id, d) { const at = this.el(id).dataset.at, s = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'top', ArrowDown: 'bottom' }[d], c = { left: 'l', right: 'r', top: 't', bottom: 'b' }[s]; let n = s; if (at === 'left' || at === 'right') { if (c === 't' || c === 'b') n = c + at[0]; else if (s === at) n = 'free'; } else if (at === 'top' || at === 'bottom') { if (s === at) n = 'free'; } else if (at.length === 2 && (c === 't' || c === 'b')) n = c === at[0] ? s : at[1] === 'l' ? 'left' : 'right'; this.put(id, n, { o: 0 }); },
};
D.spots9 = 'M3 3.500h14v13H3zM11.500 3.500v13M11.500 10H17';
for (const id of ['calc', 'notes']) {
  const e = Panels.el(id); e.addEventListener('pointerdown', x => { if (x.button) return; const g = x.target.closest('[data-grip]'); if (g) return Panels.grip(id, g.dataset.grip, x); if (x.target.closest('.phead') && !x.target.closest('button')) Panels.drag(id, x); }); e.addEventListener('click', x => { const b = x.target.closest('[data-pn]'); if (b) Panels.choose(id, b); });
  e.addEventListener('dblclick', x => { if (x.target.closest('.phead') && !x.target.closest('button,input')) Panels.put(id, e.dataset.at === 'free' ? 'right' : 'free'); }); e.addEventListener('keydown', x => { if (x.altKey && x.shiftKey && x.key.startsWith('Arrow') && !SLIM.matches) { x.preventDefault(); x.stopPropagation(); Panels.nudge(id, x.key); } }, true);
}
addEventListener('resize', () => Panels.lay()); document.addEventListener('pointerdown', e => { if (Panels.menu && !e.target.closest('#pnmenu,[data-pn]')) Panels.shut(); }, true);
