// The calculator. Everything is typed as it is written on paper, and every value is worked out in Rust.
// It finds numbers only. Graphs are in graph.js.
'use strict';
const TABS = [['Calculate', 'Calculate'], ['Graph', 'Graph'], ['Table', 'Table'], ['Equations', 'Equations'], ...(ED.fm ? [['Matrices', 'Matrices']] : []), ['Distributions', 'Distributions']];
const CFN = k => [k, mk(`<mi mathvariant="normal">${k}</mi>`), ''], CINV = (k, t) => ['arc' + k, mk(`<msup><mi mathvariant="normal">${k}</mi><mrow><mo form="prefix">−</mo><mn>1</mn></mrow></msup>`), t];
/** The function keys, in pages. [what it types, what it shows, what it is called] */
const CPAGES = [['Main', [KEYS.frac, KEYS.sqrt, KEYS.sq2, KEYS.pow, KEYS.abs, ['*10^', mk(`<mo>×</mo><msup><mn>10</mn>${sq}</msup>`), 'Times ten to the power'], CFN('sin'), CFN('cos'), CFN('tan'), CFN('ln'), CFN('log'), KEYS.logb, CINV('sin', 'Inverse sine'), CINV('cos', 'Inverse cosine'), CINV('tan', 'Inverse tangent'), KEYS.ex, plain('π'), plain('!')]],
  ['More', [KEYS.root, KEYS.nCr, KEYS.nPr, ['#int', KEYS.int[1], 'Integral between two limits'], KEYS.deriv, ['#sum', KEYS.sum[1], 'Sum'], CFN('sinh'), CFN('cosh'), CFN('tanh'), ['#prod', KEYS.prod[1], 'Product'], plain('x'), plain('n'), CINV('sinh', 'Inverse sinh'), CINV('cosh', 'Inverse cosh'), CINV('tanh', 'Inverse tanh'), ED.fm ? plain('i') : ['#cbrt', mk(`<mroot>${sq}<mn>3</mn></mroot>`), 'Cube root'], plain('e'), plain(',')]]];
const CNUM = [...'789'].map(plain).concat([['del', ic('del'), 'Delete'], ['ac', 'AC', 'Clear'], ...[...'456'].map(plain), plain('×'), ['/', mk('<mo>÷</mo>'), 'Divide'], ...[...'123'].map(plain), plain('+'), plain('-'), plain('0'), plain('.'), ['ans', 'Ans', 'The last answer']]);
class Calculator {
  constructor() {
    this.mode = 'Calculate'; this.deg = false; this.hist = []; this.ans = [0, 0]; this.page = 0; this.graph = new Grapher(); this.tab = { f: ['', ''], from: '−5', to: '5', step: '1' }; this.eq = { k: 'p', n: 2, c: [], l: 2, m: [], s: '', lo: '', hi: '' }; this.mat = { a: [['', ''], ['', '']], b: [['', ''], ['', '']], op: '', swap: false }; this.dis = { k: 'bin', v: {} };
    const e = this.el = document.createElement('div'); e.className = 'calc'; e.innerHTML = `<div class="tabs" role="tablist">${TABS.map(([m, t]) => `<button type="button" role="tab" data-c="mode" data-v="${m}">${t}</button>`).join('')}</div><div class="cbody"></div>`; this.body = e.lastChild;
    e.addEventListener('click', x => { const b = x.target.closest('[data-c]'); if (b) this.click(b.dataset.c, b.dataset.v, b); });
    e.addEventListener('pointerdown', x => { const b = x.target.closest('.ckeys button'); if (!b) return; x.preventDefault(); this.press(b.dataset.k); sfx('key'); });
    e.addEventListener('click', x => { if (!x.detail && x.target.closest('.ckeys button')) this.press(x.target.closest('button').dataset.k); }); // a key chosen from the keyboard
  }
  b(c, t, v = '', m = '') { return `<button type="button" data-c="${c}" data-v="${v}" ${m}>${t}</button>`; }
  seg(c, now, l) { return `<div class="cacts" role="group">${l.map(([v, t]) => this.b(c, t, v, `aria-pressed="${String(now) === String(v)}"${String(now) === String(v) ? ' class="go"' : ''}`)).join('')}</div>`; }
  show() { this.render(); } restyle() { this.graph.restyle(); }
  render(way = '') {
    for (const t of $$('[role=tab]', this.el)) t.setAttribute('aria-selected', t.dataset.v === this.mode); const B = this.body; B.className = `cbody c-${this.mode} ${way}`; if (way) { B.style.animation = 'none'; void B.offsetWidth; B.style.animation = ''; }
    this['ui' + this.mode](); const on = $('[aria-selected=true]', this.el), T = on.parentElement; T.scrollTo({ left: on.offsetLeft - T.offsetLeft - (T.clientWidth - on.offsetWidth) / 2, behavior: way && !Scene.still ? 'smooth' : 'auto' });
  }
  click(c, v) {
    const names = TABS.map(t => t[0]), q = this.eq, m = this.mat, go = {
      mode: () => { if (v === this.mode) return; const w = names.indexOf(v) > names.indexOf(this.mode) ? 'fromr' : 'froml'; this.mode = v; this.render(w); sfx('tap'); }, deg: () => { this.deg = v === '1'; this.mode === 'Calculate' ? this.degs() : this.render(); if (this.mode === 'Calculate') this.peek(); }, page: () => { this.page = +v; this.pad(); },
      use: () => { this.f.focus(); this.f.set(this.hist[v].s); this.peek(); }, old: () => { this.f.focus(); this.f.clear(); this.f.ins(...readMaths(this.hist[v].plain, 'g').n); this.f.changed(); }, wipe: () => { this.hist = []; this.history(); },
      ek: () => { q.k = v; this.render(); }, en: () => { q.n = +v; this.render(); }, el: () => { q.l = +v; this.render(); }, try: () => { if (q.k === 'e') q.s = v; else { const l = v.split(','); q.n = l.length - 1; q.c = l; } this.render(); },
      size: () => { const [w, r, k] = v.split(','), g = m[w], R = Math.max(1, Math.min(3, g.length + +r)), C = Math.max(1, Math.min(3, g[0].length + +k)); m[w] = Array.from({ length: R }, (_, i) => Array.from({ length: C }, (_, j) => g[i]?.[j] ?? '')); this.render(); }, op: () => { m.op = v; m.swap = false; this.matrix(); }, opb: () => { m.op = v; m.swap = true; this.matrix(); }, dk: () => { this.dis.k = v; this.render(); } }; go[c]?.();
  }
  /** A place for a line of maths, filled in by fields(). `k` names where its text is kept. */
  place(k, label, hint = '', small = true) { return `<i data-f="${k}" data-l="${esc(label)}" data-h="${esc(hint)}"${small ? ' data-small="1"' : ''}></i>`; }
  /** Put a maths field in each place. get(k) and set(k, text) keep the text. Enter goes to the next one. */
  fields(get, set, go, first = true) {
    for (const at of $$('[data-f]', this.body)) {
      const k = at.dataset.f, f = new MathField({ graph: true, calc: true, small: !!at.dataset.small, label: at.dataset.l, hint: at.dataset.h, value: get(k) || '', change: v => { set(k, v); go(); }, focus: f => keysAt(f, f.el.closest('.cf,.cgrid,.cbox') || f.el),
        enter: () => { const l = $$('.mf', this.body).filter(e => e.offsetParent), n = l[l.indexOf(f.el) + 1]; if (n) n._mf.focus(); else if (COARSE.matches) { f.k.blur(); keys.remove(); } } }); at.replaceWith(f.el); f.draw();
    } if (first && !COARSE.matches) $('.mf', this.body)?._mf.focus();
  }
  /** Ask for an answer a moment after the typing stops, and drop it if something newer has been asked since. */
  ask(cmd, a, empty, show) { const out = $('.cres', this.body), job = this.job = (this.job || 0) + 1; if (empty) { out.innerHTML = empty; return; } later('calc', async () => { const r = await api(cmd, a); if (job !== this.job || !out.isConnected) return; out.innerHTML = r.err ? `<p class="soft">${esc(r.err)}</p>` : show(r); }, 130); }
  /** A value: exactly if it can be, with its decimal beside it. */
  val(r) { return `<span class="cv">${r.n || ''}${r.h ? `<b>${r.h}</b><span class="soft">${r.q}</span><span class="num">${r.t}</span>` : `<b class="num">${r.t}</b>`}${r.note && r.n ? `<small>${esc(r.note)}</small>` : ''}</span>`; }
  rows(r) { return r.rows.map(x => `<div class="cr">${this.val(x)}</div>`).join('') + (r.cx?.length ? `${ED.fm ? '' : '<p class="cap">Complex roots (Further Maths)</p>'}${r.cx.map(h => `<div class="cr"><span class="cv"><b>${h}</b></span></div>`).join('')}` : '') + (r.note ? `<p class="${r.rows.length ? 'cap' : 'cnone'}">${esc(r.note)}</p>` : ''); }

  uiGraph() { this.body.replaceChildren(this.graph.el); this.graph.show(); }
  // ---- calculate: a screen that shows what was typed above what it came to, and the keys
  uiCalculate() {
    this.body.innerHTML = `<div class="cscreen"><div class="cdeg"></div><div class="chist" aria-label="Earlier answers"></div><div class="cin"></div><div class="cout" aria-live="polite"></div></div><div class="ckeys"></div>`;
    const old = this.f?.text || ''; this.f = new MathField({ graph: true, calc: true, ans: true, label: 'Calculation', hint: 'Type a calculation', value: old, change: () => this.peek(), enter: () => this.equals(), move: d => { if (d < 0 && this.hist.length) { this.f.set(this.hist.at(-1).s); this.peek(); } } }); $('.cin', this.body).append(this.f.el);
    this.hl = $('.chist', this.body); this.out = $('.cout', this.body); this.degs(); this.pad(); this.history(); this.f.draw(); this.peek(); this.f.focus();
  }
  degs() { $('.cdeg', this.body).innerHTML = `<div class="seg2">${this.b('deg', 'Degrees', '1', `aria-pressed="${this.deg}"`)}${this.b('deg', 'Radians', '', `aria-pressed="${!this.deg}"`)}</div><span class="sp"></span>${this.hist.length ? this.b('wipe', 'Clear history', '', 'class="sub"') : ''}`; }
  pad() {
    const key = ([k, h, t], c = '') => `<button type="button" tabindex="-1" data-k="${esc(k)}" class="${c}"${t ? ` title="${t}" aria-label="${t}"` : ''}>${h}</button>`;
    $('.ckeys', this.body).innerHTML = `<div class="cpages">${CPAGES.map((p, i) => this.b('page', p[0], i, `aria-pressed="${i === this.page}" tabindex="-1"`)).join('')}<span class="sp"></span>${key(plain('('), 'sq1')}${key(plain(')'), 'sq1')}${key(['left', ic('back'), 'Left'], 'sq1')}${key(['right', ic('fwd'), 'Right'], 'sq1')}</div><div class="cfns">${CPAGES[this.page][1].map(k => key(k)).join('')}</div><div class="cnums">${CNUM.map(k => key(k, k[0] === 'del' || k[0] === 'ac' ? 'edit' : /^\d$|^\.$/.test(k[0]) ? 'digit' : '')).join('')}${key(['=', '=', 'Work it out'], 'go')}</div>`;
  }
  press(k) {
    if (k === undefined) return; const f = this.f; f.focus(); if (k === '=') return this.equals(); if (k === 'ac') { f.set(''); return this.peek(); } if (k === 'ans') { f.ins(...[...'Ans'].map(chr)); return f.changed(); } if (k === '*10^') { f.type('×'); f.type('1'); f.type('0'); f.make('sup'); return f.changed(); }
    if (/^\d$/.test(k) || k === 'x') { f.type(k); return f.changed(); } if (/^(arc)?(sin|cos|tan)h?$|^(ln|log)$/.test(k)) { for (const c of k) f.type(c); f.pair(); return f.changed(); } f.press(k);
  }
  history() { this.hl.innerHTML = this.hist.map((h, i) => `<div class="ch1"${i < this.hist.length - 1 ? ' style="animation:none"' : ''}>${this.b('use', `<math>${drawMaths(readMaths(h.s, 'g'), null, 'g')}</math>`, i, 'class="cq" title="Use this calculation again"')}${this.b('old', this.val(h.r), i, 'class="ca" title="Use this answer"')}</div>`).join(''); this.hl.scrollTop = 1e6; }
  send(s) { return api('sci', { s, ans: this.ans[0], ansi: this.ans[1], deg: this.deg }); }
  /** The answer so far, while it is being typed. A calculation that is not finished yet says nothing. */
  async peek() { const s = this.f.text; if (!s.trim()) { this.out.innerHTML = ''; return; } const r = await this.send(s); if (this.f.text !== s || !this.out.isConnected) return; this.out.innerHTML = r.err ? '' : this.val(r) + (r.polar ? `<div class="cpolar">${r.polar}</div>` : ''); this.out.className = 'cout'; }
  async equals() { this.f.tidy(); const s = this.f.text; if (!s.trim()) return; const r = await this.send(s); if (r.err) { this.out.innerHTML = `<span class="soft">${esc(r.err)}</span>`; return; } did('calc'); this.hist.push({ s, r, plain: r.vi ? `(${r.v}${r.vi < 0 ? '' : '+'}${r.vi}i)` : r.v < 0 || /e/.test(r.v) ? `(${r.v})` : String(r.v) }); if (this.hist.length > 40) this.hist.shift(); this.ans = [r.v, r.vi || 0]; this.f.set(''); this.out.innerHTML = ''; this.history(); this.degs(); this.f.focus(); }

  // ---- tables
  uiTable() {
    const t = this.tab, g = k => k[0] === 'f' && k.length === 2 ? t.f[+k[1]] : t[k], s = (k, v) => { if (k.length === 2 && k[0] === 'f') t.f[+k[1]] = v; else t[k] = v; };
    this.body.innerHTML = `<div class="cf"><div class="cfl"><span>${mk('<mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo>')}</span>${this.place('f0', 'f of x', 'x^2 - 3', false)}</div><div class="cfl"><span>${mk('<mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo>')}</span>${this.place('f1', 'g of x', 'optional', false)}</div><div class="cfs"><div><span>From</span>${this.place('from', 'Start')}</div><div><span>to</span>${this.place('to', 'End')}</div><div><span>step</span>${this.place('step', 'Step')}</div></div></div>${this.seg('deg', this.deg ? '1' : '', [['1', 'Degrees'], ['', 'Radians']])}<div class="cres ctab"></div>`; this.fields(g, s, () => this.table()); this.table();
  }
  table() { const t = this.tab, two = t.f[1].trim(); this.ask('table', { ...t, deg: this.deg }, t.f.some(x => x.trim()) ? '' : '<p class="soft">Type a function to see its values.</p>', r => `<table><thead><tr><th>${mk(`<mi>${esc(r.x)}</mi>`)}</th>${t.f[0].trim() ? `<th>${mk('<mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo>')}</th>` : ''}${two ? `<th>${mk('<mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo>')}</th>` : ''}</tr></thead><tbody>${r.rows.map(x => `<tr>${x.map(v => `<td class="num${v === 'error' ? ' soft' : ''}">${v}</td>`).join('')}</tr>`).join('')}</tbody></table>`); }

  // ---- equations: coefficients go straight into the equation, as on a calculator
  uiEquations() {
    const q = this.eq, X = i => i > 1 ? `<msup><mi>x</mi><mn>${i}</mn></msup>` : '<mi>x</mi>', names = ['x', 'y', 'z'];
    const body = { p: () => `<div class="cfd"><span class="cap">Highest power</span>${this.seg('en', q.n, [2, 3, 4, 5, 6].map(n => [n, n]))}</div><div class="cgrid cpoly">${Array.from({ length: q.n + 1 }, (_, j) => { const i = q.n - j; return `<span class="ct">${this.place('c' + j, i ? `Number in front of x to the power ${i}` : 'Number on its own', '0')}<span>${mk(i ? X(i) + '<mo>+</mo>' : '<mo>=</mo><mn>0</mn>')}</span></span>`; }).join('')}</div>`,
      l: () => `<div class="cfd"><span class="cap">Letters</span>${this.seg('el', q.l, [[2, 'x, y'], [3, 'x, y, z']])}</div><div class="cgrid clin">${Array.from({ length: q.l }, (_, i) => `<div class="ceqn">${Array.from({ length: q.l + 1 }, (_, j) => `<span class="ct">${this.place(`m${i}${j}`, `Equation ${i + 1}, ${j < q.l ? 'number in front of ' + names[j] : 'right-hand side'}`, '0')}${j < q.l ? `<span>${mk(`<mi>${names[j]}</mi><mo>${j < q.l - 1 ? '+' : '='}</mo>`)}</span>` : ''}</span>`).join('')}</div>`).join('')}</div>`,
      e: () => `<div class="cf"><div class="cfl">${this.place('s', 'Equation', 'cos(x) = x', false)}</div><div class="cfs"><div><span>From</span>${this.place('lo', 'Start of the range', 'any')}</div><div><span>to</span>${this.place('hi', 'End of the range', 'any')}</div></div></div>${this.seg('deg', this.deg ? '1' : '', [['1', 'Degrees'], ['', 'Radians']])}` }[q.k]();
    this.body.innerHTML = `${this.seg('ek', q.k, [['p', 'Polynomial'], ['l', 'Simultaneous'], ['e', 'One unknown']])}${body}<div class="cres" aria-live="polite"></div>`;
    this.fields(k => k[0] === 'c' ? q.c[+k[1]] : k[0] === 'm' ? q.m[+k[1]]?.[+k[2]] : q[k], (k, v) => { if (k[0] === 'c') q.c[+k[1]] = v; else if (k[0] === 'm') (q.m[+k[1]] ||= [])[+k[2]] = v; else q[k] = v; }, () => this.solve()); this.solve();
  }
  solve() {
    const q = this.eq, tries = l => `<div class="ctry"><span class="cap">Try</span>${l.map(([v, h]) => this.b('try', mk(h), esc(v), 'class="sub"')).join('')}</div>`, x2 = '<msup><mi>x</mi><mn>2</mn></msup>';
    if (q.k === 'p') { const c = Array.from({ length: q.n + 1 }, (_, i) => q.c[i] || ''); return this.ask('poly', { c }, c.some(x => x.trim()) ? '' : tries([['2,−5,−3', `<mn>2</mn>${x2}<mo>−</mo><mn>5</mn><mi>x</mi><mo>−</mo><mn>3</mn>`], ['1,−6,11,−6', '<msup><mi>x</mi><mn>3</mn></msup><mo>−</mo><mn>6</mn>' + x2 + '<mo>+</mo><mn>11</mn><mi>x</mi><mo>−</mo><mn>6</mn>']]), r => this.rows(r) + (r.turn || []).map(t => `<div class="cr cm"><span class="soft">${t.n}</span><span>${t.h}</span></div>`).join('')); }
    if (q.k === 'l') { const m = Array.from({ length: q.l }, (_, i) => Array.from({ length: q.l + 1 }, (_, j) => q.m[i]?.[j] || '')); return this.ask('linear', { m }, m.flat().some(x => x.trim()) ? '' : '<p class="soft">Type the numbers in front of each letter.</p>', r => this.rows(r)); }
    this.ask('solve', { s: q.s, lo: q.lo, hi: q.hi, deg: this.deg }, q.s.trim() ? '' : tries([['e^x=5', '<msup><mi>e</mi><mi>x</mi></msup><mo>=</mo><mn>5</mn>'], ['cos(x)=x', '<mi>cos</mi><mi>x</mi><mo>=</mo><mi>x</mi>']]), r => this.rows(r));
  }

  // ---- matrices (Further Maths)
  uiMatrices() {
    const m = this.mat, one = (w, t) => `<div class="cmat"><div class="cmh"><b>${t}</b><span class="soft num">${m[w].length} × ${m[w][0].length}</span><span class="sp"></span>${[['Rows', 1, 0], ['Columns', 0, 1]].map(([n, r, k]) => `<span class="cstep"><span class="cap">${n}</span>${this.b('size', '−', `${w},${-r},${-k}`, `class="sq1" aria-label="Fewer ${n.toLowerCase()}"`)}${this.b('size', '+', `${w},${r},${k}`, `class="sq1" aria-label="More ${n.toLowerCase()}"`)}</span>`).join('')}</div><div class="mgrid" style="--k:${m[w][0].length}">${m[w].map((r, i) => r.map((_, j) => this.place(w + i + j, `${t}, row ${i + 1}, column ${j + 1}`, '0')).join('')).join('')}</div></div>`;
    this.body.innerHTML = `<div class="cgrid cmats">${one('a', 'A')}${one('b', 'B')}</div><div class="cres" aria-live="polite"></div><div class="cops">${[['add', 'A + B'], ['sub', 'A − B'], ['mul', 'AB']].map(([o, t]) => this.b('op', t, o)).join('')}${this.b('opb', 'BA', 'mul')}${[['det', 'det A'], ['inv', 'A⁻¹'], ['square', 'A²'], ['t', 'Aᵀ']].map(([o, t]) => this.b('op', t, o) + this.b('opb', t.replace('A', 'B'), o)).join('')}</div>`;
    this.fields(k => m[k[0]][+k[1]][+k[2]], (k, v) => { m[k[0]][+k[1]][+k[2]] = v; }, () => this.matrix()); this.matrix();
  }
  matrix() { const m = this.mat; for (const b of $$('.cops button', this.body)) b.setAttribute('aria-pressed', b.dataset.v === m.op && (b.dataset.c === 'opb') === m.swap); this.ask('matrix', m, m.op ? '' : '<p class="soft">Fill in the matrices, then choose what to work out.</p>', r => `<div class="cr"><span class="cv"><b>${r.h}</b></span></div>`); }

  // ---- distributions
  uiDistributions() {
    const D = { bin: ['Binomial', 'X ~ B(n, p)', [['n', '20'], ['p', '0.3'], ['x', '5']]], nor: ['Normal', 'X ~ N(μ, σ²)', [['μ', '50'], ['σ', '8'], ['a', '45'], ['b', '60']]], inv: ['Inverse normal', 'Finds x from the area to its left', [['μ', '50'], ['σ', '8'], ['Area', '0.95']]], ...(ED.fm ? { poi: ['Poisson', 'X ~ Po(λ)', [['λ', '3'], ['x', '2']]], geo: ['Geometric', 'X ~ Geo(p)', [['p', '0.2'], ['x', '3']]], neg: ['Negative binomial', 'X ~ NB(r, p)', [['r', '3'], ['p', '0.5'], ['x', '5']]], chi: ['Chi-squared', 'The critical value', [['ν', '5'], ['Level', '0.05']]] } : {}) }, k = this.dis.k, d = D[k], v = this.dis.v[k] ||= d[2].map(x => x[1]);
    this.body.innerHTML = `${this.seg('dk', k, Object.entries(D).map(([k, x]) => [k, x[0]]))}<p class="soft cwhat">${d[1]}</p><div class="cbox">${d[2].map((x, i) => `<div><span>${x[0]}</span>${this.place(String(i), x[0])}</div>`).join('')}</div><div class="cres" aria-live="polite"></div>${k === 'nor' ? `<p class="cap">For one side only, use −∞ for a or ∞ for b. ${this.b('inf', '−∞ for a', 'a', 'class="link"')} or ${this.b('inf', '∞ for b', 'b', 'class="link"')}</p>` : ''}`;
    const go = () => this.ask('dist', { k, v }, '', r => r.rows.map(x => `<div class="cr"><span class="cv">${x.h}<span class="soft">=</span><b class="num">${x.v}</b></span></div>`).join('')); this.fields(i => v[+i], (i, t) => { v[+i] = t; }, go, false); for (const b of $$('[data-c=inf]', this.body)) b.onclick = () => { const f = $$('.cbox .mf', this.body)[b.dataset.v === 'a' ? 2 : 3]._mf; f.set(b.dataset.v === 'a' ? '−∞' : '∞'); f.o.change(f.text); }; go();
  }
}
