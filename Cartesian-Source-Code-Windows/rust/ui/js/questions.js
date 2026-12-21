// Questions, answer boxes, working out, and how marks are shown. Used by practice, the baseline and mocks.
'use strict';
// ---------------------------------------------------------------- questions, answers and working
/** A question. o: {i: index when there are several, ro: read-only, after(part, k): what follows each part} */
function qHTML(z, o = {}) {
  const i = o.i ?? 0, join = z.parts.length === 1 && !z.parts[0].q; // a question with no parts keeps its marks beside it
  return `<div class="q" data-i="${i}" data-tpl="${esc(z.tpl)}" data-seed="${z.seed}">${z.stem && !join ? `<div class="stem">${z.stem}</div>` : ''}${z.parts.map((p, k) => `<div class="part ${p.let ? 'let' : ''}">${p.let ? `<b>(${p.let})</b>` : ''}<div><div class="pq"><span class="mks" aria-label="${plural(p.m, 'mark')}">(${p.m})</span>${join ? z.stem : p.q}</div>${field(p, i, k, o.ro)}${o.after ? o.after(p, k) : ''}</div></div>`).join('')}</div>`;
}
function field(p, i, k, ro) {
  const id = `data-i="${i}" data-p="${k}"`;
  if (p.kind === 'mc') return `<div class="opts" role="radiogroup">${p.opts.map((t, n) => `<label class="opt"><input type="radio" name="o${i}-${k}" value="${n}" ${id}${p.v === String(n) ? ' checked' : ''}${ro ? ' disabled' : ''}><b>${'ABCDE'[n]}</b><span>${t}</span></label>`).join('')}</div>`;
  if (p.kind === 'written') {
    const hint = Gemini.on ? 'Write your reasoning. Gemini will mark it, and you can change the mark.' : 'Write your reasoning. You will mark it yourself against the mark scheme.', box = more => `<textarea rows="5" ${id} aria-label="Your answer" placeholder="${hint}" ${more}>\n${esc(p.v)}</textarea>`;
    return ro ? box('hidden readonly') + `<div class="wr-ro">${p.v.trim() ? proseHTML(p.v) : '<span class="mf-h">No answer</span>'}</div>` : shell.board ? box('hidden') + `<div class="wr-at" data-hint="${hint}"></div>` : box('');
  }
  if (shell.board) return `<div class="line">${p.pre || ''}<input hidden ${id} value="${esc(p.v)}"${ro ? ' readonly' : ''}>${ro ? `<div class="mf ro"><span class="mf-v">${p.v ? `<math>${p.ak === 'Mat' ? gridMath(p.v) : drawMaths(readMaths(p.v), null)}</math>` : '<span class="mf-h">No answer</span>'}</span></div>` : `<div class="mf-at" data-kind="${p.ak}" data-size="${p.size || ''}" data-vs="${esc(p.vs.join(' '))}" data-hint="${esc(p.hint)}"></div>`}${p.unit ? `<span>${esc(p.unit)}</span>` : ''}</div><div class="prev" aria-live="polite">${ro ? '' : trouble(p.pv, p.v)}</div>`;
  return `<div class="line">${p.pre || ''}<input ${id} value="${esc(p.v)}" aria-label="Answer" placeholder="${esc(p.hint)}" autocomplete="off" autocapitalize="off" spellcheck="false"${ro ? ' readonly' : ''}>${p.unit ? `<span>${esc(p.unit)}</span>` : ''}</div><div class="prev" aria-live="polite">${p.pv}</div>`;
}
/** The board already shows the maths, so below it only problems are worth saying, and not while a box is still empty. */
const trouble = (h, v) => h.includes('class="soft"') && !v.includes('()') && !/(^|[,;])\s*([,;]|$)/.test(v) ? h : '';
/** A matrix typed as "1, 2; 3, 4": its rows of entries, and how it is drawn once it can no longer be changed. */
const gridOf = v => v.split(';').map(r => r.split(',').map(x => x.trim())), gridMath = v => `<mrow><mo stretchy="true" form="prefix">(</mo><mtable>${gridOf(v).map(r => `<mtr>${r.map(x => `<mtd>${drawMaths(readMaths(x), null)}</mtd>`).join('')}</mtr>`).join('')}</mtable><mo stretchy="true" form="postfix">)</mo></mrow>`;
/** A matrix to fill in, one box for each entry. */
function gridAt(d, raw) {
  const [r, c] = d.dataset.size.split('x').map(Number), old = gridOf(raw.value), e = document.createElement('div'), F = []; e.className = 'grid'; e.style.setProperty('--c', c); e.setAttribute('role', 'group'); e.setAttribute('aria-label', `Matrix with ${plural(r, 'row')} and ${plural(c, 'column')}`);
  const put = () => { const t = F.map(f => f.text.trim()); raw.value = t.some(Boolean) ? Array.from({ length: r }, (_, i) => t.slice(i * c, i * c + c).join(', ')).join('; ') : ''; tell(raw); };
  for (let i = 0; i < r * c; i++) { const f = new MathField({ value: old[i / c | 0]?.[i % c] || '', kind: 'Mat', small: true, label: `Row ${(i / c | 0) + 1}, column ${i % c + 1}`, change: put, enter: () => i + 1 < r * c ? F[i + 1].focus() : onward(raw), back: () => i && F[i - 1].focus(), move: k => F[i + k * c]?.focus(), focus: f => keysFor(f, raw.parentElement) }); F.push(f); e.append(f.el); }
  raw._mf = F[0]; d.replaceWith(e); F.forEach(f => f.draw());
}
const tell = t => t.dispatchEvent(new Event('input', { bubbles: true }));
/** Show the keys under a line without the line itself moving on screen. */
function keysFor(f, after) { const y = f.el.getBoundingClientRect().top; keysAt(f, after); $('#main').scrollTop += f.el.getBoundingClientRect().top - y; f.draw(); }
/** Put a maths board wherever a screen has left a place for one. */
function mount(m) {
  for (const d of $$('.mf-at', m)) { const raw = d.parentElement.querySelector('[data-p]'); if (d.dataset.size) { gridAt(d, raw); continue; } const f = new MathField({ value: raw.value, kind: d.dataset.kind, vars: d.dataset.vs.split(' ').filter(Boolean), hint: d.dataset.hint, change: v => { raw.value = v; tell(raw); }, enter: () => onward(raw), focus: f => keysFor(f, raw.parentElement) }); raw._mf = f; d.replaceWith(f.el); f.draw(); }
  for (const d of $$('.wr-at', m)) { const raw = d.previousElementSibling, w = new Writer(raw, d.dataset.hint); raw._mf = w; d.replaceWith(w.el); }
  for (const t of $$('.wk-b.board > textarea', m)) boardLines(t);
}
/** Working on the board: one line of maths for each line of text. */
function boardLines(t) {
  const b = t.parentElement.querySelector('.bl'), L = []; b.innerHTML = ''; const keep = () => { t.value = L.map(f => f.text).join('\n').replace(/\n+$/, ''); tell(t); };
  const line = (v, at) => { const f = new MathField({ value: v, words: true, label: 'Working, line ' + (at + 1), hint: at ? '' : 'One step per line. Press Enter for the next.', change: keep, enter: () => { const i = L.indexOf(f) + 1; if (i < L.length && !L[i].root.n.length) return L[i].focus(); line('', i).focus(); keep(); }, back: () => { const i = L.indexOf(f); if (!i) return; L.splice(i, 1); L[i - 1].focus(); L[i - 1].enter(L[i - 1].root); L[i - 1].draw(); f.el.remove(); keep(); }, move: d => L[L.indexOf(f) + d]?.focus(), focus: f => keysFor(f, f.el) }); if (at < L.length) L[at].el.before(f.el); else b.append(f.el); L.splice(at, 0, f); f.draw(); return f; };
  t.value.split('\n').forEach(line); t._lines = L;
}
const SYM = [['√', '√('], ['x²', '^2'], ['xⁿ', '^'], ['a/b', '/'], ['π', 'π'], ['θ', 'θ'], ['±', '±'], ['≤', '≤'], ['≥', '≥'], ['|x|', '|'], ['e', 'e^('], ['ln', 'ln(']], sym = document.createElement('div');
sym.className = 'sym'; sym.innerHTML = SYM.map(s => `<button type="button" tabindex="-1" data-sym="${s[1]}">${s[0]}</button>`).join('');
sym.addEventListener('mousedown', e => { e.preventDefault(); const b = e.target.closest('[data-sym]'), f = document.activeElement; if (!b || !f.setRangeText) return; f.setRangeText(b.dataset.sym, f.selectionStart, f.selectionEnd, 'end'); f.dispatchEvent(new Event('input', { bubbles: true })); });
document.addEventListener('focusin', e => { const f = e.target; if (f.matches('.line > input:not([readonly])')) f.parentElement.after(sym); else if (f.matches('.wk textarea')) f.closest('.wk').append(sym); else if (!sym.contains(f)) sym.remove(); });

/** What happens when something is typed: save(question, kind, part, value). Set by each screen. */
let save = null;
document.addEventListener('input', e => {
  const t = e.target, i = +t.dataset.i;
  if (t.matches('main [data-p]')) { const k = +t.dataset.p; save?.(i, 'ans', k, t.value); const out = t.closest('.line')?.nextElementSibling; if (out) later('pv' + i + '-' + k, async () => { const q = t.closest('.q'), pv = out.matches('.prev') ? out : t.closest('.part').querySelector('.prev'); const v = t.value, r = await api('preview', { tpl: q.dataset.tpl, seed: +q.dataset.seed, p: k, v }); if (t.value === v && r) pv.innerHTML = t._mf ? trouble(r.h, v) : r.h; }, 110); }
  if (t.matches('[data-wk]')) { const n = +t.dataset.wk; save?.(n, 'wk', 0, t.value); if (!t._lines) later('wk' + n, () => showWorking(t), 160); }
});
async function showWorking(t) { const v = t.value, r = await api('working', { s: v }); if (t.value === v) t.parentElement.querySelector('.wk-o').innerHTML = v.trim() ? r.h : WKHINT; }
const WKHINT = 'Your lines appear here as maths. Try <b>2x^2 - 5x = 3</b> or <b>int(x^2, x, 0, 3) = 9</b>.';
const wkText = (i, wk, h) => `<div class="wk-b ${shell.board ? 'board' : ''}"><textarea data-wk="${i}" rows="4" spellcheck="false" aria-label="Working out" placeholder="One step per line">${esc(wk)}</textarea><div class="wk-o">${h || WKHINT}</div>${shell.board ? '<div class="bl"></div>' : ''}</div>`;
/** The working-out section: typed lines shown as maths, or a pad to draw on. */
const inks = {};
function working(i, wk, ink) { inks[i] = ink || ''; const draw = !wk && ink; return `<section class="wk" data-w="${i}"><div class="wk-h"><b>Working out</b><button type="button" data-act="wkType" aria-pressed="${!draw}">Type</button><button type="button" data-act="wkDraw" aria-pressed="${!!draw}">Draw</button><span class="wk-x" ${draw ? '' : 'hidden'}><button type="button" data-act="inkUndo">Undo</button><button type="button" data-act="inkClear">Clear</button></span></div><div class="wk-t" ${draw ? 'hidden' : ''}>${wkText(i, wk)}</div><div class="wk-d" ${draw ? '' : 'hidden'}><canvas class="pad" aria-label="Drawing pad"></canvas></div></section>`; }
function startWorking() { for (const t of $$('main [data-wk]')) if (t.value.trim() && !t._lines) showWorking(t); fitPads(); }
function wkMode(b, draw) { const w = b.closest('.wk'); $('.wk-t', w).hidden = draw; $('.wk-d', w).hidden = !draw; $('.wk-x', w).hidden = !draw; const [a, c] = $$('[aria-pressed]', w); a.setAttribute('aria-pressed', !draw); c.setAttribute('aria-pressed', draw); if (draw) fitPads(); else { const t = $('textarea', w); (t._lines?.at(-1) || t).focus(); } }
ACT.wkType = (_, b) => wkMode(b, false); ACT.wkDraw = (_, b) => wkMode(b, true);
// Strokes are kept as "x y x y;..." on a page 1000 units wide, so they fit any window size.
const strokes = s => (s || '').split(';').filter(Boolean).map(t => t.split(' ').map(Number)).filter(t => t.every(Number.isFinite));
const bottom = s => Math.max(0, ...strokes(s).map(t => Math.max(...t.filter((_, n) => n % 2))));
function paintPad(c) { const i = c.closest('.wk').dataset.w, w = c.clientWidth; if (!w) return; const k = w / 1000, h = Math.max(280, bottom(inks[i]) * k + 90), d = devicePixelRatio; c.style.height = h + 'px'; c.width = w * d; c.height = h * d; const g = c.getContext('2d'); g.scale(d * k, d * k); g.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--ink'); g.lineWidth = 2.2 / k; g.lineCap = g.lineJoin = 'round'; for (const t of strokes(inks[i])) line(g, t); }
function line(g, t) { g.beginPath(); g.moveTo(t[0], t[1]); if (t.length < 4) g.lineTo(t[0] + 0.1, t[1]); for (let n = 2; n < t.length; n += 2) g.lineTo(t[n], t[n + 1]); g.stroke(); }
function fitPads() { for (const c of $$('main .pad')) paintPad(c); }
let pen = null; function closePad() { pen = null; }
document.addEventListener('pointerdown', e => { if (!e.target.matches('.pad') || e.button) return; e.preventDefault(); const c = e.target, k = c.clientWidth / 1000, r = c.getBoundingClientRect(); pen = { c, k, r, t: [Math.round((e.clientX - r.left) / k), Math.round((e.clientY - r.top) / k)] }; c.setPointerCapture(e.pointerId); line(c.getContext('2d'), pen.t); });
document.addEventListener('pointermove', e => { if (!pen) return; const r = pen.c.getBoundingClientRect(), g = pen.c.getContext('2d'), n = pen.t.length; for (const v of e.getCoalescedEvents?.() || [e]) { const x = Math.round((v.clientX - r.left) / pen.k), y = Math.round((v.clientY - r.top) / pen.k), l = pen.t.length; if (Math.hypot(x - pen.t[l - 2], y - pen.t[l - 1]) >= 2) pen.t.push(x, y); } if (pen.t.length > n) line(g, pen.t.slice(n - 2)); });
const penUp = () => { if (!pen) return; const { c, t } = pen, i = c.closest('.wk').dataset.w; pen = null; if (inks[i].length > 380000) { toast('This pad is full. Clear it to keep drawing.'); paintPad(c); return; } inks[i] += (inks[i] ? ';' : '') + t.join(' '); paintPad(c); save?.(+i, 'ink', 0, inks[i]); };
document.addEventListener('pointerup', penUp); document.addEventListener('pointercancel', penUp);
ACT.inkUndo = (_, b) => setInk(b, s => s.split(';').slice(0, -1).join(';')); ACT.inkClear = (_, b) => setInk(b, () => '');
function setInk(b, f) { const w = b.closest('.wk'), i = w.dataset.w; inks[i] = f(inks[i]); paintPad($('.pad', w)); save?.(+i, 'ink', 0, inks[i]); }
let rz = 0; addEventListener('resize', () => { clearTimeout(rz); rz = setTimeout(() => { fitPads(); pill(); barSize(); }, 100); });
/** How tall the bar above a paper is, so the question numbers can sit right below it. */
function barSize() { $('#main').style.setProperty('--ph', ($('.pbar')?.offsetHeight || 0) + 'px'); }
/** Working shown back beside the mark scheme. */
const boardText = s => shell.board && s?.trim() ? s.split('\n').map(l => `<div class="wl"><math>${drawMaths(readMaths(l, true), null, true)}</math></div>`).join('') : '';
const yours = (h, ink, raw) => (h = boardText(raw) || h, h && h.replace(/<[^>]+>|&nbsp;|\s/g, '')) || ink ? `<div class="yours"><b>Your working</b>${h || ''}${ink ? `<svg viewBox="0 0 1000 ${Math.round(bottom(ink) + 30)}" role="img" aria-label="Your drawing">${strokes(ink).map(t => `<path class="ink" d="M${t[0]} ${t[1]}${t.length < 4 ? 'h.1' : ''}${t.slice(2).map((v, n) => (n % 2 ? ' ' : 'L') + v).join('')}"/>`).join('')}</svg>` : ''}</div>` : '';
/** How one part was marked. claim: name of the change handler when scheme lines can be ticked. */
function marked(s, k, claim, i = 0) {
  const tick = claim && s.claim, on = new Set(s.ticks || []), why = s.ai?.why || [];
  return `<div class="mark" id="mk-${i}-${k}">${s.written && (tick || s.ai) ? judged(s, k, claim, i) : s.word ? `<div class="vd ${s.k}">${ic(s.k === 'good' ? 'ok' : s.k === 'some' ? 'part' : 'no')}<div><b>${s.word}</b> <span class="soft num" data-got="${i}-${k}">${s.got} of ${s.m}</span>${s.msg ? `<br>${s.msg}` : ''}</div></div>` : claim ? '' : `<div class="vd ${s.k}"><div><b>${s.got} of ${s.m}</b>, marked by you</div></div>`}${s.model ? `<p><b>Answer</b> ${s.model}</p>` : ''}
  ${tick ? `<p class="soft">${s.written && s.ai ? 'The lines Gemini gave are ticked. You can change those too.' : s.written ? 'Tick each line your answer covers.' : `Tick any line your working shows. Working can earn up to ${plural(s.m - 1, 'mark')}.`}</p>` : ''}<ul class="ms">${s.ms.map((l, n) => `<li>${tick ? `<input type="checkbox" data-chg="${claim}" data-q="${i}" data-k="${k}" data-n="${n}" aria-label="Mark earned"${on.has(n) ? ' checked' : ''}>` : ''}<span class="mk">${l.n ? l.c : ''}</span><span>${l.h}${why[n] ? `<small class="why">${esc(why[n])}</small>` : ''}</span></li>`).join('')}</ul></div>`;
}
/** The top of a written part's marking: the mark, what Gemini said, and the student's own say. */
function judged(s, k, claim, i) {
  const own = s.own !== null && s.own !== undefined, id = `${i}-${k}`, by = own ? 'your own mark' : s.ai ? 'marked by Gemini' : 'marked by you', can = claim && s.claim;
  return `<div class="aim ${s.ai ? 'has' : ''}"><div class="aim-h"><b class="num"><span data-got="${id}">${s.got}</span> of ${s.m}</b><span class="soft" data-by="${id}">${by}</span><span class="sp"></span>${can ? (Gemini.on ? btn('aiMark', s.ai ? 'Mark again' : 'Mark with Gemini', id, s.ai ? 'sub' : '') : btn('nav', 'Set up Gemini marking', 'settings', 'link cap')) : ''}</div>
  ${s.ai?.say ? `<p>${esc(s.ai.say)}</p>` : ''}<p class="aim-e" role="status" hidden></p>${can && s.ai ? `<div class="dis"><b>Disagree? Allocate the correct amount of marks</b><div class="step" role="group" aria-label="Your mark">${Array.from({ length: s.m + 1 }, (_, n) => btn('own', n, `${id}-${n}`, '', `aria-pressed="${own && s.own === n}"`)).join('')}${own ? btn('own', 'Go back to Gemini’s mark', `${id}-x`, 'sub') : ''}</div></div>` : ''}</div>`;
}
/** Where a part being marked lives: the practice question on screen, or a paper. */
const markAt = () => view === 'review' ? arg : 'quiz', claimer = () => view === 'review' ? 'claim' : 'tickQ';
function remark(i, k, r) { const e = $(`#mk-${i}-${k}`); if (!e || !r) return; e.outerHTML = marked(r.sol, k, claimer(), i); $(`#mk-${i}-${k}`).style.animation = 'none'; const t = $(`[data-tot="${i}"]`); if (t && r.total !== null) t.textContent = t.textContent.replace(/^[^/]+/, r.total); if (r.sofar) $('#sofar').textContent = r.sofar; if (r.xp && $('.gain')) $('.gain').textContent = `+${Math.round(r.xp)} XP`; }
ACT.aiMark = async id => {
  const [i, k] = id.split('-').map(Number), at = markAt(), key = `${at}|${id}`, me = seq; if (Gemini.now.has(key)) return; Gemini.now.add(key); const e = $(`#mk-${id} .aim`), b = e && $('[data-act=aiMark]', e); if (b) { b.disabled = true; b.textContent = 'Marking…'; e.classList.add('busy'); }
  try { const r = await Gemini.mark(at, i, k); if (me === seq) { remark(i, k, r); sfx(r.sol.got >= r.sol.m ? 'right' : r.sol.got ? 'part' : 'wrong'); } } catch (x) { const e = me === seq && $(`#mk-${id} .aim`); if (e) { e.classList.remove('busy'); const b = $('[data-act=aiMark]', e), p = $('.aim-e', e); if (b) { b.disabled = false; b.textContent = 'Try Gemini again'; } p.textContent = x.message; p.hidden = false; } } finally { Gemini.now.delete(key); }
};
ACT.own = async a => { const [i, k, n] = a.split('-'); remark(+i, +k, await api('ownMarks', { at: markAt(), q: +i, p: +k, n: n === 'x' ? null : +n })); $(`#mk-${i}-${k} .step button`)?.focus({ preventScroll: true }); };
/** Send the written answers that nobody has marked yet, one after another. */
async function autoMark(list) { if (!Gemini.on) return; const me = seq; for (const [i, s, k] of list) { if (me !== seq) return; if (s.written && s.claim && !s.ai && (s.own === null || s.own === undefined) && !(s.ticks || []).length) { await ACT.aiMark(`${i}-${k}`); if ($(`#mk-${i}-${k} .aim-e:not([hidden])`)) return; } } }
const ticked = (i, k, got) => { const g = $(`[data-got="${i}-${k}"]`), b = $(`[data-by="${i}-${k}"]`); if (g) g.textContent = g.textContent.replace(/^\S+/, got); if (b) b.textContent = 'marked by you'; $$(`#mk-${i}-${k} .step [aria-pressed]`).forEach(x => x.setAttribute('aria-pressed', false)); };
const focusFirst = () => { const f = $('main input[data-p]:not([type=radio])'); if (f?._mf) f._mf.focus(); else f?.focus({ preventScroll: true }); };
const qfoot = `<button data-act="calc" title="Ctrl+G">${ic('calc')} Calculator</button><button class="sub" data-act="notes" title="Ctrl+J">${ic('pad')} Notepad</button>`, focusBtn = `<button class="sub" data-act="focus" title="Full screen, nothing else, no music">${ic('focus')} Focus</button>`;
