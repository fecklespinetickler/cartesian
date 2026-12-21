// The notepad: pages of rough working that can be open beside any screen. Each page is lines of maths and
// words with a drawing layer over the same sheet. Values beside a line come from the grapher's engine.
'use strict';
const INKS = ['ink', 'c1', 'c2', 'c3'];
class Notepad {
  constructor() {
    this.el = document.getElementById('notes'); this.tool = 'type'; this.col = 'ink'; this.pages = []; this.page = null; this.ink = []; this.past = []; this.lines = []; this.deg = false;
    const e = this.el; e.addEventListener('click', x => { const b = x.target.closest('[data-np]'); if (b) this.act(b.dataset.np, b.dataset.v, b); }); e.addEventListener('keydown', x => this.keydown(x));
    e.addEventListener('input', x => { if (x.target.dataset.nname !== undefined) { this.page.name = x.target.value; this.keep('name'); this.tabs(); } });
  }
  get open() { return !this.el.hidden && !this.el.classList.contains('bye'); }

  // ---------------------------------------------------------------- opening, closing and pages
  async toggle(name) {
    if (this.open) return this.close(); const e = this.el; if (!e.firstChild) this.build(); e.classList.remove('bye'); e.hidden = false; Panels.lay(); e.style.animation = 'none'; void e.offsetWidth; e.style.animation = ''; sfx('tap');
    const r = await api('notes'); this.pages = r.pages; const own = name && this.pages.find(p => p.name === name); if (own) await this.turn(own.id); else if (name || !this.pages.length) await this.add(name || 'Page 1'); else await this.turn(this.pages.some(p => p.id === r.cur) ? r.cur : this.pages.at(-1).id); if (this.tool === 'type') this.lines.at(-1)?.focus();
  }
  close() { if (!this.open) return; this.save(); const e = this.el; if (Scene.still) { e.hidden = true; return Panels.lay(); } e.classList.add('bye'); Panels.lay(); setTimeout(() => { if (e.classList.contains('bye')) { e.hidden = true; e.classList.remove('bye'); } }, 260); }
  build() {
    const b = (k, i, t, more = '') => `<button type="button" data-np="${k}" title="${t}" aria-label="${t}" ${more}>${ic(i)}</button>`;
    this.el.innerHTML = `<div class="nhead phead"><b>Notepad</b><input data-nname maxlength="60" aria-label="Page name" spellcheck="false"><span class="sp"></span>${Panels.tools('notes', b('close', 'no', 'Close the notepad (Ctrl+J)'))}</div><div class="ntabs" role="tablist"></div>
    <div class="ntools"><div class="ntool">${[['type', 'text', 'Type'], ['pen', 'pen', 'Pen'], ['mark', 'marker', 'Highlighter'], ['rub', 'rubber', 'Eraser']].map(t => b('tool', t[1], t[2], `data-v="${t[0]}"`)).join('')}<i class="npill"></i></div><div class="ncols">${INKS.map(c => `<button type="button" data-np="col" data-v="${c}" style="--c:var(--${c})" aria-label="Colour ${INKS.indexOf(c) + 1}"></button>`).join('')}</div><span class="sp"></span>${b('undo', 'undo', 'Undo drawing')}${b('keys', 'keys', 'Keypad', 'aria-pressed="false"')}${b('drop', 'bin', 'Delete this page')}</div>
    <div class="nbody"><div class="nsheet"><div class="nlines"></div><canvas></canvas></div></div><div class="nkeys"></div>${Panels.grips}`;
    const q = s => this.el.querySelector(s); this.name = q('[data-nname]'); this.tl = q('.ntabs'); this.body = q('.nbody'); this.sheet = q('.nsheet'); this.ls = q('.nlines'); this.cv = q('canvas'); this.kp = q('.nkeys'); this.hand();
    this.body.addEventListener('pointerdown', x => { if (this.tool === 'type' && !x.target.closest('.mf,button') && !x.button) { x.preventDefault(); this.lines.at(-1)?.focus(); } }); this.body.addEventListener('scroll', () => this.paint(), { passive: true }); new ResizeObserver(() => this.fit()).observe(this.body); this.setTool('type');
  }
  async add(name) { const { id } = await api('noteNew', { name }); this.pages.push({ id, name }); await this.turn(id, 1); }
  async turn(id, way) {
    this.save(); const was = this.pages.findIndex(p => p.id === this.page?.id), p = await api('note', { id }); if (!p) return; way ??= Math.sign(this.pages.findIndex(x => x.id === id) - was); this.page = p; this.past = []; this.ink = this.read(p.ink); this.name.value = p.name; this.lines = []; this.ls.innerHTML = ''; (p.text || '').split('\n').forEach((s, i) => this.line(s, i)); this.tabs(); this.fit(); this.work(); this.keep();
    if (!Scene.still && was >= 0) this.sheet.animate([{ opacity: 0, transform: `translateX(${way < 0 ? -36 : 36}px)` }, {}], { duration: 320, easing: 'cubic-bezier(.16,1,.3,1)' });
  }
  tabs() { this.tl.innerHTML = this.pages.map(p => `<button type="button" role="tab" data-np="page" data-v="${p.id}" aria-selected="${p.id === this.page.id}">${esc((p.id === this.page.id ? this.page.name : p.name) || 'Untitled')}</button>`).join('') + `<button type="button" data-np="add" title="New page" aria-label="New page">${ic('plus')}</button>`; const on = this.tl.querySelector('[aria-selected=true]'); if (on) this.tl.scrollTo({ left: on.offsetLeft - this.tl.clientWidth / 2 + on.offsetWidth / 2, behavior: Scene.still ? 'auto' : 'smooth' }); const p = this.pages.find(p => p.id === this.page.id); if (p) p.name = this.page.name; }
  /** Save what changed, shortly after it changes. */
  keep(...k) { this.due = new Set([...(this.due || []), ...k]); later('note', () => this.save(), 500); }
  save() { const p = this.page; if (!p || !this.due) return; const o = { id: p.id }; if (this.due.has('name')) o.name = p.name; if (this.due.has('text')) o.text = p.text = this.lines.map(f => f.text).join('\n'); if (this.due.has('ink')) o.ink = p.ink = this.write(); this.due = null; return api('notePut', o).catch(() => { }); }
  act(k, v, b) {
    ({ close: () => this.close(), page: () => v !== this.page.id && this.turn(v), add: () => { let n = this.pages.length + 1; while (this.pages.some(p => p.name === 'Page ' + n)) n++; this.add('Page ' + n); }, tool: () => this.setTool(v), col: () => { this.col = v; if (this.tool === 'type' || this.tool === 'rub') this.setTool('pen'); this.marks(); }, undo: () => { if (!this.past.length) return; this.ink = this.past.pop(); this.fit(); this.keep('ink'); this.marks(); },
      keys: () => { this.pad = !this.pad; b.setAttribute('aria-pressed', this.pad); if (this.pad) { this.setTool('type'); const f = this.lines.find(f => f.el.classList.contains('on')) || this.lines.at(-1); f.focus(); keysAt(f, this.kp.appendChild(this.kp.firstChild || document.createElement('i'))); } else keys.remove(); },
      plot: async () => { const s = this.lines[+b.closest('.nl').dataset.n].text; if (view !== 'calc') dock(true); const c = getCalc(); if (c.mode !== 'Graph') c.click('mode', 'Graph'); await wait(30); c.graph.put(s); }, copy: () => navigator.clipboard?.writeText(b.dataset.v),
      drop: async () => { if ((this.lines.some(f => f.text) || this.ink.length) && !await ask('Delete this page?', 'Its notes and drawings will be removed. This cannot be undone.', 'Delete', true)) return; const i = this.pages.findIndex(p => p.id === this.page.id), id = this.page.id; this.due = null; await api('noteDrop', { id }); this.pages.splice(i, 1); this.page = null; if (this.pages.length) await this.turn((this.pages[i] || this.pages[i - 1]).id, -1); else await this.add('Page 1'); } })[k]?.();
  }
  setTool(t) { this.tool = t; this.el.dataset.tool = t; this.marks(); if (t === 'type') this.lines.at(-1)?.focus(); else if (this.el.contains(document.activeElement)) document.activeElement.blur(); }
  marks() { for (const b of this.el.querySelectorAll('[data-np=tool]')) { const on = b.dataset.v === this.tool; b.setAttribute('aria-pressed', on); if (on) this.el.querySelector('.npill').style.transform = `translateX(${b.offsetLeft}px)`; } for (const b of this.el.querySelectorAll('[data-np=col]')) b.setAttribute('aria-pressed', b.dataset.v === this.col); this.el.querySelector('[data-np=undo]').disabled = !this.past.length; }

  // ---------------------------------------------------------------- typed lines
  line(v, at) {
    const d = document.createElement('div'); d.className = 'nl'; const L = this.lines, i = () => L.indexOf(f), ch = () => { this.keep('text'); this.work(); this.fit(); };
    const f = new MathField({ value: v, words: true, label: 'Note', hint: at || L.length ? '' : 'Type maths or words. Enter starts a new line.', change: ch, enter: () => { const n = i() + 1; if (!(L[n] && !L[n].root.n.length)) { this.line('', n); ch(); } L[n].focus(); this.look(L[n]); }, back: () => { const n = i(); if (!n) return; L.splice(n, 1); d.remove(); this.count(); L[n - 1].focus(); L[n - 1].enter(L[n - 1].root); L[n - 1].draw(); ch(); }, move: s => L[i() + s]?.focus(), focus: f => { if (this.pad) keysAt(f, this.kp.firstChild); } });
    d.append(f.el); d.insertAdjacentHTML('beforeend', '<span class="nval"></span>'); if (at < L.length) L[at].el.parentElement.before(d); else this.ls.append(d); L.splice(at, 0, f); f.draw(); this.count(); if (!Scene.still && f.root.n.length === 0 && at) d.animate([{ opacity: 0, transform: 'translateY(-8px)' }, {}], { duration: 220, easing: 'cubic-bezier(.16,1,.3,1)' }); return f;
  }
  count() { this.lines.forEach((f, n) => { f.el.parentElement.dataset.n = n; }); }
  look(f) { const r = f.el.getBoundingClientRect(), b = this.body.getBoundingClientRect(); if (r.bottom > b.bottom - 20) this.body.scrollBy({ top: r.bottom - b.bottom + 60, behavior: Scene.still ? 'auto' : 'smooth' }); }
  /** Ordinary words are left alone; only lines that read as maths get a value or a Graph button. */
  maths(s) { const t = s.replace(/arc(sin|cos|tan)|sin|cos|tan|cosec|sec|cot|ln|log|sqrt|cbrt|exp|abs|int|sum|prod|theta|pi|min|max|mean|mod|nCr|nPr|normal(pdf|cdf)|binom(pdf|cdf)/g, ' ').replace(/nCr/g, ''); return !/[A-Za-z]{3}/.test(t) && !/[⇒?]/.test(s); }
  work() { later('noteval', async () => { const L = [...this.lines], rows = L.map(f => ({ s: this.maths(f.text) ? f.text.replace(/\s*=\s*$/, '') : '' })); if (!rows.some(r => r.s)) { for (const f of L) this.value(f, ''); return; } const o = await api('plot', { rows, x: 0, y: 0, k: 1, w: 20, h: 20, deg: !!getCalc().graph.o.deg }); L.forEach((f, i) => { const r = o.rows[i] || {}; let h = ''; if (rows[i].s && !r.err && !r.miss) { if (r.val && !r.flat && r.kind !== 'y') h = `<button type="button" data-np="copy" data-v="${esc(r.val)}" title="Copy">= ${r.fr ? `${r.fr} <small>${r.val}</small>` : r.val}</button>`; else if (['y', 'x', 'imp', 'ineq', 'par', 'polar', 'pts', 'shape'].includes(r.kind) && /[=<>≤≥(]/.test(f.text) && !/\d\s*$/.test(f.text.replace(/.*/, m => r.kind === 'imp' && !/y/.test(m) ? '0' : 'y'))) h = `<button type="button" data-np="plot" title="Show on the grapher">${ic('wave')}</button>`; } this.value(f, h); }); }, 220); }
  value(f, h) { const e = f.el.nextElementSibling; if (!e || e._h === h) return; e._h = h; e.innerHTML = h; if (h && !Scene.still) e.animate([{ opacity: 0, transform: 'translateX(8px)' }, {}], { duration: 240, easing: 'cubic-bezier(.16,1,.3,1)' }); }

  // ---------------------------------------------------------------- drawing. A stroke: {c colour, m highlighter, p [x, y, x, y, ...]}
  read(s) { return (s || '').split(';').filter(Boolean).map(t => { const a = t.split(' '), k = a.shift(); return { c: INKS[+k[1]] || 'ink', m: k[0] === 'm', p: a.map(Number) }; }).filter(t => t.p.length > 1 && t.p.every(Number.isFinite)); }
  write() { return this.ink.map(t => (t.m ? 'm' : 'p') + INKS.indexOf(t.c) + ' ' + t.p.join(' ')).join(';'); }
  /** The sheet is always a little longer than what is on it. */
  fit() { if (!this.sheet || !this.body.clientHeight) return; const hs = this.lines.map(f => Math.max(1, Math.ceil((f.el.offsetHeight - 6) / 42)) * 42 + 'px'); this.lines.forEach((f, i) => { const d = f.el.parentElement; if (d.style.height !== hs[i]) d.style.height = hs[i]; }); let low = this.ls.offsetHeight; for (const t of this.ink) for (let i = 1; i < t.p.length; i += 2) low = Math.max(low, t.p[i]); this.sheet.style.height = Math.max(this.body.clientHeight, low + 260) + 'px'; this.paint(); }
  paint() {
    const c = this.cv, w = this.body.clientWidth, h = this.body.clientHeight, d = devicePixelRatio, y = this.body.scrollTop; if (!w || !h) return; if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) { c.width = Math.round(w * d); c.height = Math.round(h * d); c.style.width = w + 'px'; c.style.height = h + 'px'; } c.style.transform = `translateY(${y}px)`; const g = c.getContext('2d'); g.setTransform(d, 0, 0, d, 0, -y * d); g.clearRect(0, y, w, h); const s = getComputedStyle(this.el), cols = {}; for (const k of INKS) { this.probe ??= this.el.appendChild(document.createElement('i')); this.probe.style.color = `var(--${k})`; cols[k] = getComputedStyle(this.probe).color; } void s;
    for (const t of this.live ? [...this.ink, this.live] : this.ink) this.stroke(g, t, cols[t.c]);
  }
  stroke(g, t, col) { const p = t.p; g.strokeStyle = col; g.lineCap = g.lineJoin = 'round'; g.lineWidth = t.m ? 16 : 2.4; g.globalAlpha = (t.m ? .28 : 1) * (t.a ?? 1); g.beginPath(); g.moveTo(p[0], p[1]); if (p.length < 4) g.lineTo(p[0] + .1, p[1]); let i = 2; for (; i < p.length - 2; i += 2) g.quadraticCurveTo(p[i], p[i + 1], (p[i] + p[i + 2]) / 2, (p[i + 1] + p[i + 3]) / 2); if (p.length > 2) g.lineTo(p.at(-2), p.at(-1)); g.stroke(); g.globalAlpha = 1; }
  hand() {
    const c = this.cv, at = e => { const r = this.sheet.getBoundingClientRect(); return [Math.round(e.clientX - r.left), Math.round(e.clientY - r.top)]; }; let last = null;
    const rub = (a, b) => { const hit = this.ink.filter(t => { for (let i = 0; i < t.p.length; i += 2) { const x0 = t.p[i], y0 = t.p[i + 1], dx = b[0] - a[0], dy = b[1] - a[1], q = dx || dy ? clampTo(((x0 - a[0]) * dx + (y0 - a[1]) * dy) / (dx * dx + dy * dy), 0, 1) : 0; if (Math.hypot(a[0] + q * dx - x0, a[1] + q * dy - y0) < (t.m ? 14 : 9)) return true; } return false; }); if (!hit.length) return; if (!this.rubbed) { this.past.push([...this.ink]); this.rubbed = true; } this.ink = this.ink.filter(t => !hit.includes(t)); this.paint(); };
    c.addEventListener('pointerdown', e => { if (this.tool === 'type' || e.button) return; e.preventDefault(); c.setPointerCapture(e.pointerId); last = at(e); if (this.tool === 'rub') { this.rubbed = false; rub(last, last); } else { this.live = { c: this.col, m: this.tool === 'mark', p: [...last] }; this.paint(); } });
    c.addEventListener('pointermove', e => { if (!last) return; for (const v of e.getCoalescedEvents?.() || [e]) { const p = at(v); if (Math.hypot(p[0] - last[0], p[1] - last[1]) < 2) continue; if (this.live) this.live.p.push(...p); else rub(last, p); last = p; } if (!this.raf) this.raf = requestAnimationFrame(() => { this.raf = 0; this.paint(); }); });
    const up = () => { if (!last) return; last = null; if (this.live) { if (this.write().length > 560000) toast('This page is full. Start another one.'); else { this.past.push([...this.ink]); this.ink.push(this.live); } this.live = null; } if (this.past.length > 60) this.past.shift(); this.fit(); this.keep('ink'); this.marks(); }; c.addEventListener('pointerup', up); c.addEventListener('pointercancel', up);
  }

  // ---------------------------------------------------------------- the panel itself
  keydown(e) { if (e.key === 'Escape') { e.stopPropagation(); this.close(); } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z' && this.tool !== 'type') { e.preventDefault(); this.act('undo'); } }
  restyle() { if (this.open) { this.paint(); } }
}
