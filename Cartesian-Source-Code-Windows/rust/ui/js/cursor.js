// The student's own mouse pointer: a shape, two colours, a size and a trail. Only where there is a mouse.
'use strict';
const POINTERS = {
  // each is drawn in a box 32 wide: what to draw, and the point that does the pointing
  arrow: ['Arrow', (c, o) => `<path d="M5 3L5 26L11.200 20.600L15 29L19.200 27.200L15.400 18.900L23.500 18.200Z" fill="${c}" stroke="${o}" stroke-width="2" stroke-linejoin="round"/>`, 5, 3],
  vector: ['Vector', (c, o) => `<path d="M4 4L27 27" stroke="${o}" stroke-width="6.500" stroke-linecap="round"/><path d="M3 3L17 6.500L6.500 17Z" fill="${c}" stroke="${o}" stroke-width="2" stroke-linejoin="round"/><path d="M8 8L27 27" stroke="${c}" stroke-width="3.200" stroke-linecap="round"/>`, 3, 3],
  ring: ['Ring and dot', (c, o) => `<circle cx="16" cy="16" r="11.500" fill="none" stroke="${o}" stroke-width="4.500"/><circle cx="16" cy="16" r="11.500" fill="none" stroke="${c}" stroke-width="2.500"/><circle cx="16" cy="16" r="3.200" fill="${c}" stroke="${o}" stroke-width="1.200"/>`, 16, 16],
  cross: ['Crosshair', (c, o) => ['stroke="' + o + '" stroke-width="5"', 'stroke="' + c + '" stroke-width="2.400"'].map(s => `<path d="M16 3V12M16 20V29M3 16H12M20 16H29" ${s} stroke-linecap="round"/>`).join('') + `<circle cx="16" cy="16" r="1.700" fill="${c}"/>`, 16, 16],
  pencil: ['Pencil', (c, o) => `<path d="M3 3L6 12L22 28L28 22L12 6Z" fill="${c}" stroke="${o}" stroke-width="2" stroke-linejoin="round"/><path d="M6 12L12 6M18.500 24.500L24.500 18.500" stroke="${o}" stroke-width="1.700"/><path d="M3 3L4.400 7.200L7.200 4.400Z" fill="${o}"/>`, 3, 3],
  star: ['Star', (c, o) => `<path d="M16 3L19.800 11.600L29 12.500L22 18.700L24.100 28L16 23.100L7.900 28L10 18.700L3 12.500L12.200 11.600Z" fill="${c}" stroke="${o}" stroke-width="2" stroke-linejoin="round"/>`, 16, 4],
  hand: ['Hand', (c, o) => `<path d="M11 18V6.200A2.600 2.600 0 0 1 16.200 6.200V13.500L24 15.200A3.600 3.600 0 0 1 26.800 19.200L25.500 25.500A5 5 0 0 1 20.600 29.500H15.800A6 6 0 0 1 11.200 27.300L5.700 20.600A2.500 2.500 0 0 1 9.300 17.200Z" fill="${c}" stroke="${o}" stroke-width="2" stroke-linejoin="round"/>`, 13.6, 4],
  own: ['Your symbol', (c, o, s) => `<text x="16" y="24" text-anchor="middle" font-family="Asymptote Math,Cambria Math,serif" font-size="${[...s].length > 1 ? 20 : 27}" fill="${c}" stroke="${o}" stroke-width="3" paint-order="stroke" stroke-linejoin="round">${esc(s)}</text>`, 16, 16],
};
const POINTED = { k: 'off', c: '#ffd640', o: '#1c2740', z: 32, t: '', s: 'π' };
const pointerSVG = (p, size = 32, more = 0) => `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="${-more} ${-more} ${32 + 2 * more} ${32 + 2 * more}">${POINTERS[p.k][1](p.c, p.o, p.s || 'π')}</svg>`;
const Pointer = {
  was: '', fine: matchMedia('(hover:hover) and (pointer:fine)'), dots: [], on: false,
  /** Put on the pointer kept in the save, or take it off. */
  async dress() {
    const p = shell.cursor, key = JSON.stringify([p, this.fine.matches]); if (key === this.was) return; this.was = key; let s = $('#curs'); if (!s) { s = document.createElement('style'); s.id = 'curs'; document.head.append(s); } this.trail(p?.t);
    if (!p?.k || !POINTERS[p.k] || !this.fine.matches) { s.textContent = ''; return; } const [, , x, y] = POINTERS[p.k];
    try { await document.fonts.ready; const a = await this.shot(p, p.z, 0), b = await this.shot(p, p.z, -1.6), at = m => `${Math.round((x + m) * p.z / (32 + 2 * m))} ${Math.round((y + m) * p.z / (32 + 2 * m))}`; if (key !== this.was) return;
      s.textContent = `@media (hover:hover) and (pointer:fine) { :where(html,html *) { cursor:${a(at(0))},auto; } html :is(button:not(:disabled),a,label,select,summary,input:is([type=radio],[type=checkbox],[type=range],[type=color],[type=file]),.ch-r,[data-act]:not(:disabled)),html :is(button:not(:disabled),a,label,[data-act]:not(:disabled)) * { cursor:${b(at(-1.6))},pointer !important; } }`; } catch { s.textContent = ''; }
  },
  /** The pointer as a picture, sharp on dense screens. Gives a function that adds the point it points with. */
  async shot(p, z, more) {
    const draw = async d => { const i = new Image(); i.src = 'data:image/svg+xml,' + encodeURIComponent(pointerSVG(p, z * d, more)); await i.decode(); const c = document.createElement('canvas'); c.width = c.height = z * d; const g = c.getContext('2d'); if (p.k === 'own') { g.scale(z * d / (32 + 2 * more), z * d / (32 + 2 * more)); g.translate(more, more); g.font = `${[...p.s].length > 1 ? 20 : 27}px "Asymptote Math","Cambria Math",serif`; g.textAlign = 'center'; g.lineJoin = 'round'; g.lineWidth = 3; g.strokeStyle = p.o; g.fillStyle = p.c; g.strokeText(p.s, 16, 24); g.fillText(p.s, 16, 24); } else g.drawImage(i, 0, 0, z * d, z * d); return c.toDataURL('image/png'); };
    const [one, two] = [await draw(1), await draw(2)]; return at => `image-set(url("${one}") 1x,url("${two}") 2x) ${at}`;
  },
  // ---- the trail
  trail(t) {
    this.t = t; let c = $('#trail'); if (!t || !this.fine.matches) { c?.remove(); if (this.move) { removeEventListener('pointermove', this.move); this.move = null; } return; }
    if (!c) { c = document.createElement('canvas'); c.id = 'trail'; c.setAttribute('aria-hidden', 'true'); document.body.append(c); } this.dots = [];
    this.move ||= e => { if (e.pointerType !== 'mouse' || Scene.still || document.body.classList.contains('exam')) return; const l = this.dots.at(-1); if (this.t !== 'line' && l && Math.hypot(e.clientX - l.x, e.clientY - l.y) < (this.t === 'maths' ? 34 : 11)) return; this.dots.push({ x: e.clientX, y: e.clientY, at: performance.now(), s: 'πΣ∫√∞θ+×÷='[Math.floor(Math.random() * 10)], r: Math.random() - .5 }); if (this.dots.length > 90) this.dots.shift(); if (!this.on) { this.on = true; requestAnimationFrame(() => this.frame()); } };
    addEventListener('pointermove', this.move, { passive: true });
  },
  frame() {
    const c = $('#trail'), p = shell.cursor; if (!c || !p) { this.on = false; return; } const d = Math.min(2, devicePixelRatio || 1); if (c.width !== innerWidth * d || c.height !== innerHeight * d) { c.width = innerWidth * d; c.height = innerHeight * d; } const g = c.getContext('2d'), now = performance.now(), life = this.t === 'maths' ? 900 : 480; g.setTransform(d, 0, 0, d, 0, 0); g.clearRect(0, 0, innerWidth, innerHeight); this.dots = this.dots.filter(q => now - q.at < life); g.fillStyle = g.strokeStyle = p.c; g.lineCap = 'round';
    this.dots.forEach((q, i) => { const a = 1 - (now - q.at) / life; g.globalAlpha = a * .75; if (this.t === 'dots') { g.beginPath(); g.arc(q.x, q.y, 1 + 4 * a, 0, 7); g.fill(); } else if (this.t === 'line') { const b = this.dots[i - 1]; if (b) { g.lineWidth = 1 + 5 * a; g.beginPath(); g.moveTo(b.x, b.y); g.lineTo(q.x, q.y); g.stroke(); } } else { g.font = `${12 + 8 * a}px "Asymptote Math","Cambria Math",serif`; g.fillText(q.s, q.x + 10 + q.r * 16, q.y + 22 + (1 - a) * 26); } }); g.globalAlpha = 1;
    if (this.dots.length) requestAnimationFrame(() => this.frame()); else this.on = false;
  },
};
Pointer.fine.addEventListener('change', () => Pointer.dress());

// ---------------------------------------------------------------- choosing one, in Settings
let pointing = null;
const pointerCard = () => `<section class="card" id="curset"></section>`;
function drawPointer() {
  const e = $('#curset'); if (!e) return; const p = pointing = { ...POINTED, ...(shell.cursor || {}) }, on = p.k !== 'off', dab = (k, t) => `<div class="dabs" role="group" aria-label="${t}"><span class="cap">${t}</span>${['#ffd640', '#ffffff', '#1c2740', '#2f7de1', '#e2476b', '#25a274', '#8a5cd6', '#ff8a3c'].map(c => `<button class="dab" style="--c:${c}" data-act="cur" data-arg="${k}|${c}" aria-label="${t} ${c}" aria-pressed="${p[k] === c}"></button>`).join('')}<label class="dab any" style="--c:${p[k]}" title="Any colour"><input type="color" value="${p[k]}" data-cur="${k}" aria-label="${t}: any colour"></label></div>`;
  e.innerHTML = `<div class="curs"><button data-act="cur" data-arg="k|off" aria-pressed="${!on}"><span class="cap">Ordinary</span></button>${Object.entries(POINTERS).map(([k, v]) => `<button data-act="cur" data-arg="k|${k}" aria-pressed="${p.k === k}" title="${v[0]}">${pointerSVG({ ...p, k }, 34)}<span class="cap">${v[0]}</span></button>`).join('')}</div>${on ? `<div class="curopt">${dab('c', 'Colour')}${dab('o', 'Outline')}${p.k === 'own' ? `<label class="dabs"><span class="cap">Symbol</span><input id="curs1" maxlength="2" value="${esc(p.s)}" aria-label="Symbol, up to two characters"></label>` : ''}<label class="dabs"><span class="cap">Size</span><input type="range" min="16" max="64" step="2" value="${p.z}" data-cur="z" aria-label="Pointer size"></label><div class="dabs"><span class="cap">Trail</span>${seg('curt', [['', 'None'], ['dots', 'Dots'], ['line', 'Line'], ['maths', 'Symbols']], p.t)}</div></div>` : ''}`;
  for (const i of $$('[data-cur]', e)) i.onchange = () => putPointer({ [i.dataset.cur]: i.type === 'range' ? +i.value : i.value }); const s = $('#curs1'); if (s) s.onchange = () => putPointer({ s: s.value.trim() || 'π' });
}
async function putPointer(v) { await api('set', { k: 'cursor', v: { ...pointing, ...v } }); drawPointer(); }
ACT.cur = async a => { const i = a.indexOf('|'); await putPointer({ [a.slice(0, i)]: a.slice(i + 1) }); $(`#curset [data-arg="${CSS.escape(a)}"]`)?.focus({ preventScroll: true }); };
CHG.curt = async v => { await putPointer({ t: v }); keep('curt', v); };
