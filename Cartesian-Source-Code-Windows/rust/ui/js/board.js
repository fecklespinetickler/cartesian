// The maths board: an answer is built as real maths (fractions, powers, roots) and handed on as the same
// typed text the marking has always read, such as "(x+1)/2" or "√(3)". Typing that text works here too.
'use strict';
const FNAMES = ['arcsin', 'arccos', 'arctan', 'cosec', 'sin', 'cos', 'tan', 'sec', 'cot', 'log', 'exp', 'ln'], JOIN = ['or', 'and'], SHORT = ['so', 'if', 'at', 'is', 'as', 'to', 'of', 'in', 'by', 'we', 'or', 'be', 'it', 'my', 'no', 'on', 'did', 'due', 'day'];
const LETTER = /^[A-Za-z]$/, DIGIT = /^[\d.]$/, OPS2 = '+-=<>≤≥±,⇒∴'; let mfId = 0;
/** Functions the student has defined in the grapher, so that 1/f(x) is read as one over all of f(x). */
const MINE = new Set();
/** On graph lines (words = 'g') these are functions too. */
const GNAMES = ['arcsinh', 'arccosh', 'arctanh', ...FNAMES.slice(0, 4), 'sinh', 'cosh', 'tanh', ...FNAMES.slice(4), 'normalpdf', 'normalcdf', 'binompdf', 'binomcdf', 'distance', 'midpoint', 'polygon', 'nthroot', 'length', 'median', 'stdevp', 'stdev', 'floor', 'round', 'total', 'mean', 'ceil', 'sign', 'sort', 'min', 'max', 'mod', 'gcd', 'lcm', 'var', 'nCr', 'nPr', 'Ans'], BIG = { int: '∫', sum: '∑', prod: '∏', deriv: 'd' };
if (ED.fm) FNAMES.unshift('arsinh', 'arcosh', 'artanh', 'cosech', 'sinh', 'cosh', 'tanh', 'sech', 'coth');
/** Two small boxes either side of a letter: the number of ways to choose or to arrange. */
const PAIR = { nCr: 'C', nPr: 'P' }, SHAPES = ['int', 'sum', 'prod', 'deriv', 'nCr', 'nPr'], SHAPE = /^(int|sum|prod|deriv|nCr|nPr)\(/, CHOOSE = /^(nCr|nPr)\(/, isShape = k => !!arity(k);
/** Names set upright when they are written on their own in words and maths. */
const UPRIGHT = new Set('sinh cosh tanh sech csch coth arcsin arccos arctan max min sup inf lim arg det dim ker lcm hcf gcd mod Var Cov Corr sgn rank tr adj proj curl div grad erf sinc lg Re Im Po Geo NB Exp Pr cis span im hom Aut Gal'.split(' '));
/** Commas and odd brackets inside a box, kept apart from those between the boxes. */
const packBox = (s, one) => { const o = [...s], st = []; o.forEach((c, i) => { if (c === '(') st.push(i); if (c === ')') { if (st.length) st.pop(); else o[i] = '❩'; } }); for (const i of st) o[i] = '❨'; let d = 0; return o.map(c => { d += c === '(' ? 1 : c === ')' ? -1 : 0; return c === ',' && !d && !one ? '‚' : c; }).join(''); };
const unpackBox = s => { let d = 0; return [...s].map(c => { d += c === '(' ? 1 : c === ')' ? -1 : 0; return d ? c : { '‚': ',', '❨': '(', '❩': ')' }[c] || c; }).join(''); };
const row = (n = []) => { const r = { id: ++mfId, n: [], up: null }; for (const x of n) { r.n.push(x); x.in = r; } return r; };
const chr = c => ({ id: ++mfId, c, in: null });
/** k: frac [top, bottom], sup, sub, sqrt, root [index, inside], abs, int [inside, variable, from, to]. `auto`: made by typing, so + or = leaves it. */
const box = (k, rs, auto = false) => { const x = { id: ++mfId, k, auto, rs, in: null }; for (const r of rs) r.up = x; return x; };
const put2 = (r, p, xs) => { for (const x of xs) x.in = r; r.n.splice(p, 0, ...xs); };

// ---------------------------------------------------------------- text to maths
function readMaths(s, words) {
  s = s.replace(/[−–—]/g, '-').replace(/[×·]/g, '*').replace(/÷/g, words === true ? '÷' : '/').replace(/²/g, '^2').replace(/³/g, '^3').replace(/½/g, '(1/2)').replace(/¼/g, '(1/4)').replace(/¾/g, '(3/4)').replace(/⁻¹/g, '^(-1)').replace(/[⁰¹⁴-⁹]/g, c => '^' + '⁰¹²³⁴⁵⁶⁷⁸⁹'.indexOf(c)).replace(/ⁿ/g, '^n').replace(/∛/g, 'cbrt').replace(/<=/g, '≤').replace(/>=/g, '≥').replace(/\+-|\+\/-/g, '±').replace(/=>/g, '⇒'); let i = 0;
  const shut = a => { let d = 0; for (let j = a; j < s.length; j++) { if (s[j] === '(') d++; if (s[j] === ')' && !--d) return j; } return -1; };
  const part = (a, b) => readMaths(s.slice(a, b), words).n;
  /** What a power, root or division acts on when it is written in a line. */
  const operand = low => {
    while (s[i] === ' ') i++; const a = i; if (s[i] === '-') i++;
    if (s[i] === '(') { const e = shut(i); if (e < 0) { i = s.length; return part(a); } i = e + 1; if (low && s[i] === '^') { i++; operand(); return part(a, i); } return a === e ? [] : s[a] === '-' ? part(a, i) : part(a + 1, e); }
    const w = s.slice(i).match(/^(√|sqrt|cbrt|abs|arc?sinh|arc?cosh|arc?tanh|cosech|sinh|cosh|tanh|sech|coth|arcsin|arccos|arctan|cosec|sin|cos|tan|sec|cot|log|exp|ln)/); if (w) { i += w[0].length; if (s[i] === '^') { i++; operand(); } operand(low); return part(a, i); }
    const sh = words !== 'g' && s.slice(i).match(words ? SHAPED : CHOOSE); if (sh && shut(i + sh[1].length) > 0) { i = shut(i + sh[1].length) + 1; return part(a, i); }
    const m = s.slice(i).match(/^(pi|theta|\d*\.?\d+|\d+\.?|[A-Za-z\u0370-\u03ffℕℤℚℝℂℓℏ∞∅]|[\ud800-\udbff][\udc00-\udfff])/); if (!m) return part(a, i); i += m[0].length; if (words === 'g' && /^[A-Za-z]$/.test(m[0])) { const b = i - 1; if (s[i] === '_') { i++; operand(); } const q = s.slice(i).match(/^'+/)?.[0].length || 0; if (s[i + q] === '(' && (q || MINE.has(s.slice(b, i).replace(/[()]/g, ''))) && shut(i + q) > 0) i = shut(i + q) + 1; } if (low && s[i] === '^') { i++; operand(); } return part(a, i);
  };
  const r = row(), add = (...x) => put2(r, r.n.length, x);
  while (i < s.length) {
    const t = s.slice(i), c = String.fromCodePoint(s.codePointAt(i)); let m;
    if (c === ' ') { i++; if (words === true && r.n.length) add(chr(' ')); continue; }
    if ((m = t.match(/^(√|sqrt)/))) { i += m[0].length; add(box('sqrt', [row(operand())])); continue; }
    if (t.startsWith('cbrt')) { i += 4; add(box('root', [row([chr('3')]), row(operand())])); continue; }
    if (t.startsWith('abs(')) { i += 3; add(box('abs', [row(operand())])); continue; }
    if ((m = t.match(words === 'g' ? SHAPE : words ? SHAPED : CHOOSE)) && (words === 'g' || !LETTER.test(s[i - 1] || '')) && shut(i + m[1].length) > 0) { const big = m[1], e = shut(i + big.length), b = [[]]; let d = 0; for (const x of s.slice(i + big.length + 1, e)) { if (x === '(') d++; if (x === ')') d--; if (x === ',' && !d) b.push([]); else b.at(-1).push(x); } i = e + 1; if (arity(big) === 1) b[0] = b.flatMap((x, k) => k ? [',', ...x] : x); add(box(big, Array.from({ length: arity(big) }, (_, k) => k).map(k => row(readMaths(unpackBox((b[k] || []).join('').trim()), words).n)))); continue; }
    if ((m = t.match(/^(pi|theta)(?![a-z])/)) || (words !== true && (m = t.match(/^(pi|theta)/)))) { i += m[0].length; add(chr(m[1] === 'pi' ? 'π' : 'θ')); continue; }
    if (!words && (m = t.match(/^(or|and)(?![a-z])/))) { i += m[0].length; add(...[...m[0]].map(chr)); continue; }
    if (words === true && (m = t.match(/^[A-Za-z]+/))) { i += m[0].length; add(...[...m[0]].map(chr)); continue; }
    if (c === '^' || c === '_') { i++; add(box(c === '^' ? 'sup' : 'sub', [row(operand())], true)); continue; }
    if (c === '/') { i++; const a = takeOperand(r, r.n.length), m = a[0]?.c === 'd' && s.slice(i).match(/^d[A-Za-zθ](\^\d)?/); if (m) { i += m[0].length; const b = row([chr('d'), chr(m[0][1])]); if (m[1]) put2(b, 2, [box('sup', [row([chr(m[1][1])])], true)]); add(box('frac', [row(a), b], true)); continue; } add(box('frac', [row(a), row(operand(true))], true)); continue; }
    if (c === '|') { const e = s.indexOf('|', i + 1); if (e > 0 && !/P\([^()]*$/.test(s.slice(0, i))) { const x = part(i + 1, e); i = e + 1; add(box('abs', [row(x)])); continue; } }
    if (c === '(') { const e = shut(i); if (e > 0) { const x = part(i + 1, e); i = e + 1; const f = x.at(-1), whole = y => y?.k === 'frac' && y.rs.every(q => q.n.length && q.n.every(z => /^\d$/.test(z.c))); if (s[i] !== '^' && f?.k === 'frac' && x.length === 1) add(f); else if (s[i] !== '^' && whole(f) && x.length > 2 && x.at(-2).c === '+' && x.slice(0, -2).every(z => /^\d$/.test(z.c))) add(...x.slice(0, -2), f); else add(chr('('), ...x, chr(')')); continue; } }
    i += c.length; add(chr(c));
  }
  return r;
}
/** Take what a new division should go over: everything back to the last + - = or open bracket. */
function takeOperand(r, p) {
  let d = 0, a = p; while (a > 0) { const c = r.n[a - 1].c || '?'; if (')]}'.includes(c)) d++; if ('([{'.includes(c)) { if (!d) break; d--; } if (!d && (OPS2 + ' ~:').includes(c)) break; a--; }
  const x = r.n.splice(a, p - a); if (x[0]?.c === '(' && x.at(-1)?.c === ')' && closes(x, 0) === x.length - 1) return x.slice(1, -1); return x;
}
function closes(n, a) { let d = 0; for (let j = a; j < n.length; j++) { if (n[j].c === '(') d++; if (n[j].c === ')' && !--d) return j; } return -1; }

// ---------------------------------------------------------------- maths to text
/** Letters grouped into function names, joining words and (in working) ordinary words. */
function groups(n, words) {
  const o = []; for (let i = 0; i < n.length;) {
    if (!LETTER.test(n[i].c || '')) { o.push({ a: i, b: ++i }); continue; } let e = i; while (e < n.length && LETTER.test(n[e].c || '')) e++; const w = n.slice(i, e).map(x => x.c).join('');
    if (words === true && UPRIGHT.has(w)) { o.push({ a: i, b: e, t: 'fn' }); i = e; continue; } const F = words === 'g' ? GNAMES : FNAMES, f = F.find(f => w.startsWith(f)), low = w.toLowerCase(), rest = f ? w.slice(f.length) : ''; if (words === true && (f ? (rest.length > 2 && /[aeiou]/.test(rest) && !F.some(f => rest.includes(f))) || low === 'since' : w.length > 3 || SHORT.includes(low) || (w.length === 3 && /[aeiou]/.test(w) && !/^d|xy/.test(w)))) { o.push({ a: i, b: e, t: 'word' }); i = e; continue; }
    while (i < e) { const s = n.slice(i, e).map(x => x.c).join(''), g = F.find(f => s.startsWith(f)), j = !words && JOIN.find(f => s.startsWith(f)); const l = (g || j || ' ').length; o.push({ a: i, b: i + l, t: g ? 'fn' : j ? 'join' : '' }); i += l; }
  } return o;
}
function writeMaths(r, words) {
  let o = ''; const n = r.n, W = x => writeMaths(x, words), bare = s => /^(\d*\.?\d+|[A-Za-z\u0370-\u03ff∞])$/.test(s) ? s : `(${s})`;
  for (const g of groups(n, words)) {
    const x = n[g.a], next = n[g.b]; if (g.t === 'join') { o += ` ${n.slice(g.a, g.b).map(y => y.c).join('')} `; continue; } if (x.c) { o += n.slice(g.a, g.b).map(y => y.c).join('').replace('×', '*'); continue; }
    const [a, b, c, d] = x.rs.map(W); if ((['abs', 'root'].includes(x.k) || isShape(x.k)) && LETTER.test(o.at(-1) || '')) o += ' ';
    if (x.k === 'frac') {
      const whole = o.match(/(^|[^\w.)\]πθ])(\d+) ?$/); if (/^\d+$/.test(a) && /^\d+$/.test(b) && +a < +b && whole) { o = o.slice(0, o.length - whole[0].length + whole[1].length) + `(${whole[2]}+${a}/${b})`; continue; }
      if (/^d(\^2 ?)?[A-Za-zθ]?$/.test(a) && /^d[A-Za-zθ](\^2)?$/.test(b)) { o += `${a}/${b}`; continue; }
      const f = `${bare(a)}/${bare(b)}`, free = (c, s) => !c || (s + ' ').includes(c); o += free(o.at(-1), OPS2 + '(') && (!next || (next.c && free(next.c, OPS2 + ')')) || g.t) ? f : `(${f})`;
    } else if (x.k === 'sup' || x.k === 'sub') o += (x.k === 'sup' ? '^' : '_') + (/^\d+$/.test(a) && !DIGIT.test(next?.c || '') ? a : `(${a})`) + (x.k === 'sup' && LETTER.test(next?.c || '') ? ' ' : '');
    else if (x.k === 'sqrt') o += `√(${a})`; else if (x.k === 'root') o += a === '3' ? `cbrt(${b})` : `((${b})^(1/${bare(a)}))`; else if (x.k === 'abs') o += words === true ? `|${a}|` : `abs(${a})`;
    else if (PAIR[x.k]) o += `${x.k}(${a}, ${b})`; else if (x.k === 'deriv') o += `deriv(${a}, ${b || 'x'}, ${c})`;
    else if (!words && /^mat\dx1$/.test(x.k)) o += `(${x.rs.map(W).join(', ')})`; else if (isShape(x.k) && !BIG[x.k]) o += `${x.k}(${x.rs.map(r => packBox(W(r), x.rs.length === 1)).join(', ')})`;
    else if (BIG[x.k] && words === true) { const [a, b, c, d] = x.rs.map(r => packBox(W(r))); o += c || d || x.k !== 'int' ? `${x.k}(${a}, ${b || 'x'}, ${c}, ${d})` : `int(${a}, ${b || 'x'})`; } else if (BIG[x.k]) o += c || d || x.k !== 'int' ? `${x.k}(${a}, ${b || 'x'}, ${c}, ${d})` : `int(${a}, ${b || 'x'})`;
  } return o;
}

// ---------------------------------------------------------------- maths to the screen
function drawMaths(r, at, words, style = '') {
  const n = r.n, out = [], one = x => `data-n="${x.id}"`; if (!n.length) return `<mrow data-r="${r.id}"><mi class="hole" mathvariant="normal">□</mi></mrow>`;
  const sub = (x, s) => drawMaths(x, at, words, s), gs = groups(n, words), stack = [], push = s => out.push(s);
  gs.forEach((g, q) => {
    const x = n[g.a], prev = n[g.a - 1], next = n[g.b];
    if (g.t === 'join') push(`<mrow><mspace width=".5em"></mspace>${n.slice(g.a, g.b).map(y => `<mtext ${one(y)}>${y.c}</mtext>`).join('')}<mspace width=".5em"></mspace></mrow>`);
    else if (g.t === 'word') for (const y of n.slice(g.a, g.b)) push(`<mtext ${one(y)}>${y.c}</mtext>`);
    else if (g.t === 'fn') { if (prev && /[\w)πθ]/.test(prev.c || '') || prev?.k) push('<mspace width=".17em"></mspace>'); for (const y of n.slice(g.a, g.b)) push(`<mi mathvariant="normal" ${one(y)}>${y.c}</mi>`); if (next?.c && next.c !== '(' && !OPS2.includes(next.c)) push('<mspace width=".17em"></mspace>'); }
    else if (x.c) {
      const c = x.c;
      if (DIGIT.test(c)) push(`<mn ${one(x)}>${c}</mn>`); else if (LETTER.test(c) || GLYPH.test(c)) push(`<mi ${one(x)}${/[\u2102-\u2138∞∅∇∆\u0391-\u03a9]/.test(c) ? ' mathvariant="normal"' : ''}>${c}</mi>`); else if (TIGHT.test(c)) push(`<mo ${one(x)} form="postfix" lspace=".06em" rspace=".06em" stretchy="false">${esc(c)}</mo>`); else if (c === '\\') push(`<mtext ${one(x)} class="cmd">\\</mtext>`); else if (c === ' ') push(`<mspace ${one(x)} width=".35em" height=".6em"></mspace>`);
      else if (c === '(') { stack.push(out.length); push(`<mo ${one(x)} form="prefix" stretchy="true">(</mo>`); }
      else if (c === ')') { const a = stack.pop(), e = `<mo ${one(x)} form="postfix" stretchy="true">)</mo>`; if (a === undefined) push(e); else { const inner = out.splice(a); push(`<mrow>${inner.join('')}${e}</mrow>`); } }
      else if ("[]{}'!:".includes(c)) push(`<mo ${one(x)} form="postfix" lspace="0" rspace="${c === ':' ? '.3em' : '0'}" stretchy="false">${esc(c)}</mo>`);
      else { const sign = '+-±∓'.includes(c) && (!prev || (prev.c && (OPS2 + '(×').includes(prev.c))); push(`<mo ${one(x)} form="${sign ? 'prefix' : 'infix'}"${c === ',' ? ' rspace=".35em"' : sign ? ' lspace="0" rspace="0"' : c === '|' ? ' lspace=".1em" rspace=".1em"' : ' lspace=".24em" rspace=".24em"'} stretchy="false">${esc({ '-': '−', '*': '×' }[c] || c)}</mo>`); }
    }
    else if (x.k === 'sup' || x.k === 'sub') { let b = out.pop(); if (b?.startsWith('<mspace width')) b = out.pop(); push(`<m${x.k}>${b || '<mrow></mrow>'}<mrow ${one(x)}>${sub(x.rs[0])}</mrow></m${x.k}>`); if (prev && LETTER.test(prev.c || '') && gs[q - 1]?.t === 'fn' && next?.c !== '(') push('<mspace width=".17em"></mspace>'); }
    else if (x.k === 'frac') push(`<mrow ${one(x)}><mspace width=".08em"></mspace><mfrac>${sub(x.rs[0])}${sub(x.rs[1])}</mfrac><mspace width=".08em"></mspace></mrow>`);
    else if (x.k === 'sqrt') push(`<mrow ${one(x)}><msqrt>${sub(x.rs[0])}</msqrt></mrow>`); else if (x.k === 'root') push(`<mrow ${one(x)}><mroot>${sub(x.rs[1])}${sub(x.rs[0])}</mroot></mrow>`);
    else if (x.k === 'abs') push(`<mrow ${one(x)}><mo stretchy="true" form="prefix">|</mo>${sub(x.rs[0])}<mo stretchy="true" form="postfix">|</mo></mrow>`);
    else if (PAIR[x.k]) push(`<mrow ${one(x)}><mmultiscripts><mi mathvariant="normal">${PAIR[x.k]}</mi>${sub(x.rs[1])}<mrow></mrow><mprescripts></mprescripts><mrow></mrow>${sub(x.rs[0])}</mmultiscripts></mrow>`);
    else if (x.k === 'deriv') push(`<mrow ${one(x)}><mfrac><mi>d</mi><mrow><mi>d</mi>${sub(x.rs[1])}</mrow></mfrac><msub><mrow><mo stretchy="true" form="prefix">(</mo>${sub(x.rs[0])}<mo stretchy="true" form="postfix">)</mo></mrow><mrow>${drawMaths(x.rs[1], null, words)}<mo>=</mo>${sub(x.rs[2])}</mrow></msub></mrow>`);
    else if (x.k === 'sum' || x.k === 'prod') push(`<mrow ${one(x)}><munderover><mo movablelimits="false">${BIG[x.k]}</mo><mrow>${sub(x.rs[1])}<mo>=</mo>${sub(x.rs[2])}</mrow>${sub(x.rs[3])}</munderover><mspace width=".17em"></mspace>${sub(x.rs[0])}</mrow>`);
    else if (SHP[x.k] && !BIG[x.k] || GRID.test(x.k)) push(`<mrow ${one(x)}>${drawShape(x, sub)}</mrow>`);
    else if (x.k === 'int') { const lim = x.rs[2].n.length || x.rs[3].n.length || x.rs.some(y => within(at, y)); push(`<mrow ${one(x)}>${lim ? `<msubsup><mo>∫</mo>${sub(x.rs[2])}${sub(x.rs[3])}</msubsup>` : '<mo>∫</mo>'}${sub(x.rs[0])}<mspace width=".17em"></mspace><mi>d</mi>${sub(x.rs[1])}</mrow>`); }
  });
  return `<mrow data-r="${r.id}">${out.join('')}</mrow>`;
}
/** The shapes that only words and maths together can hold: limits, matrices, accents and the rest. */
function drawShape(x, sub) {
  const k = x.k, S = SHP[k]; if (S?.d) return S.d(...x.rs.map(r => sub(r))); const [a, b, c] = x.rs.map(r => sub(r)), g = k.match(GRID), mo = (t, f, more = '') => `<mo stretchy="true" form="${f}" ${more}>${t}</mo>`;
  if (g) { const w = +g[3], cells = x.rs.map(r => sub(r)), t = `<mtable${/case/.test(g[1]) ? ' class="cases"' : g[1] === 'aug' ? ' class="aug"' : g[1] === 'grid' ? ' class="ruled"' : ''}>${Array.from({ length: +g[2] }, (_, i) => `<mtr>${cells.slice(i * w, i * w + w).map(h => `<mtd>${h}</mtd>`).join('')}</mtr>`).join('')}</mtable>`, [l, r] = GRIDS[g[1]]; return (l ? mo(l, 'prefix') : '') + t + (r ? mo(r, 'postfix') : ''); }
  if (S.top) return `<mover accent="true">${a}<mo stretchy="${k === 'vec' || k === 'bar'}">${S.top}</mo></mover>`; if (S.wrap) return mo(S.wrap[0], 'prefix') + a + mo(S.wrap[1], 'postfix');
  if (k === 'lim') return `<munder><mo movablelimits="false" lspace="0" rspace="0">lim</mo><mrow>${a}<mo lspace=".1em" rspace=".1em">→</mo>${b}</mrow></munder><mspace width=".22em"></mspace>${c}`;
  if (k === 'limits') return `<msubsup><mrow>${mo('[', 'prefix')}${a}${mo(']', 'postfix')}</mrow>${b}${c}</msubsup>`;
  if (['iint', 'iiint', 'oint'].includes(k)) return `<munder><mo movablelimits="false">${{ iint: '∬', iiint: '∭', oint: '∮' }[k]}</mo>${c}</munder>${a}<mspace width=".17em"></mspace><mi>d</mi>${b}`;
  if (k === 'union' || k === 'inter') return `<munderover><mo movablelimits="false">${k === 'union' ? '⋃' : '⋂'}</mo>${b}${c}</munderover><mspace width=".17em"></mspace>${a}`;
  if (k === 'binom') return `${mo('(', 'prefix')}<mfrac linethickness="0">${a}${b}</mfrac>${mo(')', 'postfix')}`; if (k === 'uline') return `<munder accentunder="true">${a}<mo stretchy="true">_</mo></munder>`; if (k === 'bold') return `<mrow class="vb">${a}</mrow>`;
  if (k === 'overset') return `<mover>${b}${a}</mover>`; if (k === 'underset') return `<munder>${b}${a}</munder>`; if (k === 'brace') return `<munder><munder>${a}<mo stretchy="true">⏟</mo></munder>${b}</munder>`; if (k === 'pre') return `<mmultiscripts>${c}<mprescripts></mprescripts>${b}${a}</mmultiscripts>`; if (k === 'both') return `<msubsup>${a}${b}${c}</msubsup>`;
  return `<mrow class="${k}">${a}</mrow>`;
}
const within = (r, top) => { for (; r; r = r.up?.in) if (r === top) return true; return false; };

// ---------------------------------------------------------------- one line of maths you can type in
class MathField {
  /** o: {value, words, label, hint, change(text), enter(shift), back(), move(step), focus()} */
  constructor(o) {
    this.o = o; /** true for lines with words in, 'g' for a graph */ this.w = o.graph ? 'g' : o.words; const e = this.el = document.createElement('div'); e.className = o.small ? 'mf small' : 'mf'; e.innerHTML = `<span class="mf-v"></span><i class="mf-c" hidden></i><input class="mf-k" aria-label="${esc(o.label || 'Answer')}" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false">`; [this.v, this.caret, this.k] = e.children; this.k.inputMode = COARSE.matches ? 'none' : 'text'; e._mf = this; this.past = [];
    this.k.addEventListener('beforeinput', x => this.input(x)); this.k.addEventListener('compositionend', x => { for (const c of x.data || '') this.type(c); this.draw(); }); this.k.addEventListener('keydown', x => this.key(x)); this.k.addEventListener('focus', () => { e.classList.add('on'); MathField.now = this; this.draw(); o.focus?.(this); }); this.k.addEventListener('blur', () => { e.classList.remove('on'); this.from = null; this.tidy(); this.draw(); });
    e.addEventListener('pointerdown', x => { if (x.button) return; x.preventDefault(); this.focus(); this.hit(x.clientX, x.clientY); this.from = null; this.drag = true; e.setPointerCapture(x.pointerId); this.draw(); }); e.addEventListener('pointermove', x => { if (!this.drag) return; const [r, p] = [this.r, this.p], f = this.from ?? p; this.hit(x.clientX, x.clientY); if (this.r !== r) { this.r = r; this.p = p; } this.from = this.p === f ? null : f; this.draw(); }); e.addEventListener('pointerup', () => { this.drag = false; });
    this.set(o.value || '');
  }
  set(s) { this.root = readMaths(s, this.w); this.r = this.root; this.p = this.r.n.length; this.from = null; this.text = writeMaths(this.root, this.w); this.draw(); }
  focus() { this.k.focus({ preventScroll: true }); }
  changed() { const t = writeMaths(this.root, this.w); if (t !== this.text) { this.past.push(this.text); if (this.past.length > 100) this.past.shift(); this.text = t; this.draw(); this.o.change?.(t); } else this.draw(); }

  // ---- editing
  ins(...x) { put2(this.r, this.p, x); this.p += x.length; }
  enter(r, p = r.n.length) { this.r = r; this.p = p; }
  out() { const x = this.r.up; this.strip(x); this.enter(x.in, x.in.n.indexOf(x) + 1); }
  /** Brackets that only said how far a fraction or power went are not needed once it is drawn. */
  strip(x) { if (!['frac', 'sup', 'sqrt', 'root'].includes(x.k)) return; for (const r of x.rs) if (r.n.length > 2 && r.n[0].c === '(' && closes(r.n, 0) === r.n.length - 1) { r.n.shift(); r.n.pop(); } }
  tidy() { const go = r => { for (const x of [...r.n]) if (x.k) { this.strip(x); if (['frac', 'sup', 'sqrt', 'root'].includes(x.k)) for (const q of x.rs) if (q.n.length > 1 && q.n[0].c === '(' && closes(q.n, 0) < 0) q.n.shift(); /* opened with a bracket that was never closed */ x.rs.forEach(go); } }; go(this.root); this.p = Math.min(this.p, this.r.n.length); const t = writeMaths(this.root, this.w); if (t !== this.text) { this.text = t; this.o.change?.(t); } }
  open() { let d = 0; for (const x of this.r.n.slice(0, this.p)) { if (x.c === '(') d++; if (x.c === ')') d = Math.max(0, d - 1); } return d > 0; }
  clear() { if (this.from == null) return null; const a = Math.min(this.from, this.p), b = Math.max(this.from, this.p); this.from = null; this.p = a; return this.r.n.splice(a, b - a); }
  word() { let a = this.p; while (a && LETTER.test(this.r.n[a - 1].c || '')) a--; return this.r.n.slice(a, this.p).map(x => x.c).join(''); }
  cut(n) { this.r.n.splice(this.p - n, n); this.p -= n; }
  type(c) {
    { const n = LETTER.test(c) ? '' : this.command(); if (n && (NAMED[n] || MORE[n])) { this.name(n); if (c === ' ') return; } } c = { '−': '-', '*': '×', '·': '×', '÷': '/', '\n': '' }[c] ?? c; if (!c) return; const up = () => this.r.up, last = () => this.p === this.r.n.length && this.r.n.length > 0, letter = LETTER.test(c);
    if ('²³'.includes(c)) { this.type('^'); this.type(c === '²' ? '2' : '3'); return this.out(); }
    if (this.o.ans && !this.root.n.length && '+×/^!'.includes(c)) this.ins(...[...'Ans'].map(chr));
    if (!letter) { const w = this.word(); if (w === 'pi' || w === 'theta') { this.cut(w.length); this.ins(chr(w === 'pi' ? 'π' : 'θ')); } if (c === '(' && this.w) { const m = this.w === true && this.r.n.slice(Math.max(0, this.p - 8), this.p).map(x => x.c || ' ').join('').match(/[a-z]+[1-8]x[1-8]$/)?.[0], k = this.w === 'g' ? SHAPES.find(k => w.endsWith(k)) : m && GRID.test(m) ? m : SHP[w] ? w : null; if (k) { this.cut(k.length); return this.make(k); } const u = this.r.up; if (u?.k === 'frac' && this.r === u.rs[1] && last() && /^d(\^2 ?)?$/.test(writeMaths(u.rs[0])) && /^d[A-Za-zθ](\^2)?$/.test(writeMaths(this.r))) this.out(); } }
    const held = this.clear();
    // typed fractions and powers end where they would on paper: at + - = or the next factor
    while (up()?.group === 1 && last() && (OPS2 + '×/{~').includes(c)) this.out();
    while (up()?.auto && last() && !this.open() && this.r !== up().rs[1 - (up().k === 'frac' ? 1 : 2)]) { const u = up(), sup = u.k !== 'frac', base = u.in.n[u.in.n.indexOf(u) - 1]; if ((OPS2 + '×{~:').includes(c) || (sup && c === '(') || (!sup && c === '/') || (u.k === 'sup' && c === '/' && /^-?(\d{2,}|[02-9])$/.test(writeMaths(this.r))) || (sup && letter && !(base?.c === 'e' || DIGIT.test(base?.c || '')) && DIGIT.test(this.r.n.at(-1).c || ''))) this.out(); else break; }
    if ('=<>≤≥⇒,'.includes(c) && !this.open()) while (up()) { if (c === ',' && isShape(up().k)) { if (this.w === true && this.r === up().rs.at(-1)) break; return this.slot(1); } if (isShape(up().k) && !BIG[up().k] && c !== ',') break; this.out(); }
    const before = this.r.n[this.p - 1];
    if (c === '/') { const x = held?.length ? held : takeLen(this); const f = box('frac', [row(x), row()], x.length > 0); this.ins(f); return this.enter(f.rs[x.length ? 1 : 0]); }
    if (c === '^' || c === '_') { const n = this.r.n[this.p]; if (n?.k === (c === '^' ? 'sup' : 'sub')) return this.enter(n.rs[0]); const x = box(c === '^' ? 'sup' : 'sub', [row()], true); this.ins(x); return this.enter(x.rs[0]); }
    if (c === '(' && held?.length) return this.ins(chr('('), ...held, chr(')'));
    if (c === '(' && up()?.group === 1 && !this.r.n.length) { up().group = 2; return; }
    if (c === ')' && !this.open() && up()) { while (up() && !this.open()) { const g = up().group === 2; this.out(); if (g) return; } if (!this.open()) return; }
    if (c === '√') { this.make('sqrt'); this.r.up.group = 1; return; }
    if (letter && BIG[up()?.k] && this.r === up().rs[1]) { this.r.n = []; this.p = 0; }
    if (c === '|') { if (up()?.k === 'abs' && last()) return this.out(); if (!/P\([^()]*$/.test(this.r.n.slice(0, this.p).map(x => x.c || '?').join(''))) { const x = box('abs', [row(held || [])]); this.ins(x); return this.enter(x.rs[0]); } }
    if (c === ' ') { if (up() && last()) return up().k === 'frac' && this.r === up().rs[0] ? this.enter(up().rs[1]) : this.out(); if (!before || before.c === ' ' || this.w === 'g') return; if (!this.w && !JOIN.includes(this.word()) && !DIGIT.test(before.c || '')) return; }
    if (c === '=' && before?.c === '<') { this.cut(1); c = '≤'; } else if (c === '=' && before?.c === '>') { this.cut(1); c = '≥'; } else if (c === '-' && before?.c === '+') { this.cut(1); c = '±'; } else if (c === '>' && before?.c === '=') { this.cut(1); c = this.w === true ? '⇒' : '≥'; }
    this.ins(chr(c)); if (!letter) return; const w = this.word(); { const n = this.command(); if (n && NAMED[n] && !Object.keys(NAMED).some(x => x !== n && x.startsWith(n))) return this.name(n); }
    for (const k of ['sqrt', 'cbrt']) if (w.endsWith(k)) { this.cut(4); this.make(k); this.r.up.group = 1; return; }
    if (this.w !== true && /(pi|theta)$/.test(w)) { this.cut(w.endsWith('pi') ? 2 : 5); this.ins(chr(w.endsWith('pi') ? 'π' : 'θ')); }
  }
  /** The name being typed after a backslash, or nothing. */
  command() { let a = this.p; while (a && LETTER.test(this.r.n[a - 1].c || '')) a--; return a && this.r.n[a - 1].c === '\\' ? this.r.n.slice(a, this.p).map(x => x.c).join('') : ''; }
  name(n) { this.cut(n.length + 1); this.place(NAMED[n] || MORE[n]); }
  /** Put in a symbol exactly as it is, or a shape. */
  place(k) { didSym(k); if (k[0] === '~' && k.length > 1) { if (this.w !== true) return; this.clear(); const x = readMaths(k.slice(1), true).n; this.ins(...x); const find = l => { for (const y of l) for (const r of y.rs || []) { if (!r.n.length) return r; const f = find(r.n); if (f) return f; } }, r = find(x); if (r) this.enter(r, 0); } else if (k[0] === '#' && k.length > 1) { const n = k.slice(1); if (isShape(n) && this.w !== true && !(this.w === 'g' ? SHAPES.includes(n) : CHOOSE.test(n + '('))) return; this.make(n); } else { this.clear(); this.ins(...[...k].map(chr)); } }
  /** Put in an empty shape, or put it around what is selected. */
  make(k) {
    if (isShape(k) && !SHAPES.includes(k)) { const h = this.clear() || [], S = SHP[k] || { from: [] }, at = S.at ?? 0, slot = k === 'lim' ? 2 : k === 'both' || k === 'limits' ? 0 : at, rs = Array.from({ length: arity(k) }, (_, i) => row(i === slot && h.length ? h : readMaths(S.from?.[i] || '', true).n)), x = box(k, rs); this.ins(x); return this.enter(h.length && rs.length > 1 ? rs.find(r => !r.n.length) || rs[0] : rs[at]); }
    const h = this.clear() || [], into = { frac: () => [row(h), row()], sup: () => [row()], sub: () => [row()], sqrt: () => [row(h)], cbrt: () => [row([chr('3')]), row(h)], root: () => [row(), row(h)], abs: () => [row(h)], int: () => [row(h), row([chr('x')]), row(), row()], sum: () => [row(h), row([chr('n')]), row([chr('1')]), row()], prod: () => [row(h), row([chr('n')]), row([chr('1')]), row()], deriv: () => [row(h), row([chr('x')]), row()], nCr: () => [row(h), row()], nPr: () => [row(h), row()] }[k](); if (k === 'sup' && h.length) this.ins(chr('('), ...h, chr(')'));
    const x = box(k === 'cbrt' ? 'root' : k, into); this.ins(x); this.enter(k === 'cbrt' ? x.rs[1] : k === 'frac' && h.length ? x.rs[1] : x.rs[0]);
  }
  /** A key on the board: a shape, or text typed letter by letter. */
  press(k) {
    this.focus(); if (this.o.ans && !this.root.n.length && (k === '^2' || k === '#sup')) this.ins(...[...'Ans'].map(chr));
    if (k === '∂/∂') { this.make('frac'); this.ins(chr('∂')); this.enter(this.r.up.rs[1]); this.ins(chr('∂'), chr('x')); this.enter(this.r.up.rs[0]); } else if (k === 'left' || k === 'right') this.step(k === 'left' ? -1 : 1); else if (k === 'del') this.back(); else if (k === 'done') return this.o.enter?.();
    else if (k[0] === '#') this.make(k.slice(1)); else if (k[0] === '=' && k.length > 1) this.place(k.slice(1)); else if (k === '^2') { if (this.p || this.r.up) { this.type('^'); this.type('2'); this.out(); } } else if (k === 'e^') { this.type('e'); this.make('sup'); } else if (k === 'log_') { for (const c of 'log') this.type(c); this.make('sub'); } else if (k === 'd/dx') { this.make('frac'); this.ins(chr('d'), chr('y')); this.enter(this.r.up.rs[1]); this.ins(chr('d'), chr('x')); this.out(); } else if (k === 'ddx') { this.make('frac'); this.ins(chr('d')); this.enter(this.r.up.rs[1]); this.ins(chr('d'), chr('x')); this.out(); this.type('('); } else if (k === 'or' || k === 'and') this.ins(...[...k].map(chr)); else for (const c of k) this.type(c); this.changed();
  }
  /** A pair of brackets round what is selected, or with the cursor inside them. */
  pair() { const h = this.from != null; this.type('('); if (!h) { this.ins(chr(')')); this.p--; } }
  back() {
    if (this.from != null) return void this.clear(); if (this.p) { const x = this.r.n[this.p - 1]; if (x.k && x.rs.some(r => r.n.length)) return this.enter(BIG[x.k] ? x.rs[0] : x.rs.at(-1)); return this.cut(1); }
    const u = this.r.up; if (!u) return this.root.n.length ? 0 : this.o.back?.(); const i = u.in.n.indexOf(u), before = u.rs.slice(0, u.rs.indexOf(this.r)).reduce((a, r) => a + r.n.length, 0), all = BIG[u.k] ? u.rs[0].n : SHP[u.k]?.body !== undefined ? u.rs[SHP[u.k].body].n : u.rs.flatMap(r => r.n); u.in.n.splice(i, 1); this.enter(u.in, i); put2(this.r, i, all); this.p = i + Math.min(before, all.length);
  }
  slot(d) { const u = this.r.up, i = u.rs.indexOf(this.r) + d; if (i < 0) return this.enter(u.in, u.in.n.indexOf(u)); if (i >= u.rs.length) return this.out(); this.enter(u.rs[i], d > 0 && !BIG[u.k] ? 0 : u.rs[i].n.length); }
  step(d) { const x = this.r.n[d < 0 ? this.p - 1 : this.p]; if (x?.k) { const rs = x.rs; return this.enter(d < 0 ? rs.at(-1) : rs[0], d < 0 ? undefined : 0); } if (x) return void (this.p += d); if (this.r.up) this.slot(d); }
  input(e) {
    if (e.inputType === 'insertCompositionText') return; e.preventDefault(); const t = e.inputType;
    if (t === 'insertText') for (const c of e.data || '') this.type(c); else if (t === 'insertFromPaste' || t === 'insertFromDrop') { this.clear(); const x = (e.data || e.dataTransfer?.getData('text') || '').replace(/\s+/g, ' ').trim(); this.ins(...readMaths(/\\[A-Za-z]/.test(x) ? fromTex(x.replace(/^\$+|\$+$|^\\[[(]|\\[\])]$/g, '')) : x, this.w).n); } else if (t.startsWith('deleteContentBackward') || t === 'deleteByCut' || t === 'deleteWordBackward') this.back(); else if (t.startsWith('deleteContentForward')) { if (this.from != null) this.clear(); else if (this.r.n[this.p]) { this.p++; this.back(); } } else if (t === 'historyUndo') return this.undo(); this.changed();
  }
  undo() { if (!this.past.length) return this.o.undo?.(); const t = this.past.pop(); this.set(t); this.o.change?.(t); }
  key(e) {
    const k = e.key, c = e.ctrlKey || e.metaKey; let go = true, keep = false; if (e.altKey && !c) return;
    if (c && k.toLowerCase() === 'z') this.undo(); else if (c && k.toLowerCase() === 'a') { this.enter(this.root); this.from = 0; keep = true; } else if (c && ['c', 'x'].includes(k.toLowerCase())) { const a = this.from == null ? this.root.n : this.r.n.slice(Math.min(this.from, this.p), Math.max(this.from, this.p)); navigator.clipboard?.writeText(writeMaths({ n: a }, this.w)).catch(() => { }); keep = true; if (k.toLowerCase() === 'x' && this.from != null) { this.clear(); this.changed(); } } else if (c) return;
    else if (k === 'ArrowLeft' || k === 'ArrowRight') { const d = k === 'ArrowLeft' ? -1 : 1; if (e.shiftKey) { this.from ??= this.p; this.p = Math.max(0, Math.min(this.r.n.length, this.p + d)); keep = true; } else if (this.from != null) this.p = d < 0 ? Math.min(this.from, this.p) : Math.max(this.from, this.p); else this.step(d); }
    else if (k === 'ArrowUp' || k === 'ArrowDown') { if (!this.climb(k === 'ArrowUp' ? -1 : 1)) this.o.move?.(k === 'ArrowUp' ? -1 : 1); } else if (k === 'Home') this.p = 0; else if (k === 'End') this.enter(this.root);
    else if (k === 'Tab' && !e.shiftKey && this.r.up) this.slot(1); else if (k === 'Enter') { e.stopPropagation(); this.tidy(); this.draw(); this.o.enter?.(e.shiftKey); } else if (k === 'Delete') { if (this.from != null) this.clear(); else if (this.r.n[this.p]) { this.p++; this.back(); } this.changed(); } else if (k === 'Backspace') { this.back(); this.changed(); } else go = false;
    if (go) { e.preventDefault(); if (!keep) this.from = null; this.draw(); }
  }

  // ---- places on the screen
  el2(a, id) { return this.v.querySelector(`[data-${a}="${id}"]`); }
  spot(r, p) { const e = this.el2('r', r.id); if (!e) return null; const b = e.getBoundingClientRect(), em = parseFloat(getComputedStyle(e).fontSize); let x = b.left + 1; if (r.n.length) { const q = this.el2('n', r.n[p ? p - 1 : 0].id)?.getBoundingClientRect(); if (!q) return null; x = p ? q.right : q.left; } const h = Math.max(b.height, em * .95), m = (b.top + b.bottom) / 2; return { r, p, x, t: m - h / 2 - 1, b: m + h / 2 + 1 }; }
  spots() { const o = [], go = r => { for (let p = 0; p <= r.n.length; p++) { const s = this.spot(r, p); if (s) o.push(s); } for (const x of r.n) x.rs?.forEach(go); }; go(this.root); return o; }
  hit(x, y) { let best = null, d = 1e9; for (const s of this.spots()) { const v = Math.abs(s.x - x) + 2 * Math.max(0, s.t - y, y - s.b) + (s.b - s.t) * .05; if (v < d) { d = v; best = s; } } if (best) this.enter(best.r, best.p); }
  climb(dir) { const s = this.spot(this.r, this.p); if (!s) return false; const m = (s.t + s.b) / 2; let best = null, d = 1e9; for (const q of this.spots()) { const dy = ((q.t + q.b) / 2 - m) * dir; if (dy < 4 || q.r === this.r) continue; const v = Math.abs(q.x - s.x) + dy * .6; if (v < d && Math.abs(q.x - s.x) < 60) { d = v; best = q; } } if (best) this.enter(best.r, best.p); return !!best; }
  draw() {
    const empty = !this.root.n.length; this.el.classList.toggle('empty', empty); this.v.innerHTML = empty ? `<span class="mf-h">${esc(this.o.hint || '')}</span>` : `<math>${drawMaths(this.root, this.r, this.w)}</math>`; this.k.value = this.text || '';
    const on = this.el.classList.contains('on'), c = this.caret; c.hidden = !on; if (!on) return; if (this.from != null) for (const x of this.r.n.slice(Math.min(this.from, this.p), Math.max(this.from, this.p))) this.el2('n', x.id)?.classList.add('sel');
    const b = this.el.getBoundingClientRect(), s = empty ? null : this.spot(this.r, this.p), L = this.el.scrollLeft; c.style.left = (s ? s.x - b.left + L - 1 : 13) + 'px'; c.style.top = (s ? s.t - b.top - this.el.clientTop : (this.el.clientHeight - 24) / 2) + 'px'; c.style.height = (s ? s.b - s.t : 24) + 'px'; c.style.animation = 'none'; void c.offsetWidth; c.style.animation = '';
    const x = parseFloat(c.style.left); if (x > L + this.el.clientWidth - 14) this.el.scrollLeft = x - this.el.clientWidth + 30; else if (x < L + 10) this.el.scrollLeft = Math.max(0, x - 30);
  }
}
function takeLen(f) { const n = f.r.n.length, x = takeOperand(f.r, f.p); f.p -= n - f.r.n.length; return x; }
const COARSE = matchMedia('(pointer:coarse)');

// ---------------------------------------------------------------- the keys under the line you are on
const mk = s => `<math><mrow>${s}</mrow></math>`, sq = '<mi class="sq" mathvariant="normal">□</mi>';
const KEYS = {
  frac: ['#frac', mk(`<mfrac>${sq}${sq}</mfrac>`), 'Fraction ( / )'], sq2: ['^2', mk(`<msup><mi>x</mi><mn>2</mn></msup>`), 'Squared'], pow: ['#sup', mk(`<msup><mi>x</mi>${sq}</msup>`), 'Power ( ^ )'], sqrt: ['#sqrt', mk(`<msqrt>${sq}</msqrt>`), 'Square root (type sqrt)'], root: ['#root', mk(`<mroot>${sq}${sq}</mroot>`), 'Other root'], abs: ['#abs', mk(`<mo stretchy="false">|</mo>${sq}<mo stretchy="false">|</mo>`), 'Modulus ( | )'],
  ex: ['e^', mk(`<msup><mi>e</mi>${sq}</msup>`), 'e to a power'], ln: ['ln', mk('<mi>ln</mi>'), 'Natural log'], logb: ['log_', mk(`<msub><mi>log</mi>${sq}</msub>`), 'Log to a base'], int: ['#int', mk(`<msubsup><mo>∫</mo>${sq}${sq}</msubsup>`), 'Integral'], dydx: ['d/dx', mk('<mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac>'), 'Derivative'],
  sum: ['#sum', mk(`<munderover><mo movablelimits="false">∑</mo>${sq}${sq}</munderover>`), 'Sum (type sum and a bracket)'], prod: ['#prod', mk(`<munderover><mo movablelimits="false">∏</mo>${sq}${sq}</munderover>`), 'Product'], ddx: ['ddx', mk('<mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac>'), 'Gradient of what follows'], sub1: ['#sub', mk(`<msub><mi>x</mi>${sq}</msub>`), 'Small letter or number ( _ )'],
  deriv: ['#deriv', mk(`<mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><msub><mo stretchy="false">|</mo><mrow><mi>x</mi><mo>=</mo>${sq}</mrow></msub>`), 'Gradient at a point'], ...Object.fromEntries(Object.entries(PAIR).map(([k, c]) => [k, ['#' + k, mk(`<mmultiscripts><mi mathvariant="normal">${c}</mi>${sq}<mrow></mrow><mprescripts></mprescripts><mrow></mrow>${sq}</mmultiscripts>`), k === 'nCr' ? 'Choose' : 'Arrange']])),
  br: ['()', mk('<mo stretchy="false">(</mo><mspace width=".2em"></mspace><mo stretchy="false">)</mo>'), 'Brackets'],
};
const plain = c => [c, /^[a-z]$/.test(c) ? mk(`<mi>${c}</mi>`) : c.length > 1 ? c : mk(/\d/.test(c) ? `<mn>${c}</mn>` : `<mo>${esc(c === '-' ? '−' : c)}</mo>`), ''];
const K = a => a.split(' ').map(k => KEYS[k] || plain(k));
const FIRST = { Ineq: 'x < ≤ > ≥ or and', Set: ', ±', Pt: '( , )', Vec: 'i j ( , )', Eqn: 'x y =', Num: '±', Mat: '- i', Cx: 'i , ±', wk: 'int dydx = ⇒ ≤ ≥' };
/** A key for a symbol, by its name, and one for a shape, drawn with its boxes empty. */
const symKey = s => { const own = Array.isArray(s), [c, n] = own ? [s[0], s[1]] : s.split(' '); return ['=' + c, mk(GLYPH.test(c) ? `<mi>${c}</mi>` : `<mo stretchy="false">${esc(c)}</mo>`), `${n[0].toUpperCase() + n.slice(1)} (type \\${own ? TYPED.get(c) : n})`]; }, ENTRY = new Map([...Object.values(OTHERS).flat(), ...Object.values(SYMBOLS).flat().reverse()].map(s => [Array.isArray(s) ? s[0] : s.split(" ")[0], s]));
const shapeKey = k => KEYS[k] || ['#' + k, mk(drawMaths(row([box(k, Array.from({ length: arity(k) }, (_, i) => readMaths(SHP[k]?.from?.[i] || '', true)))]), null, true)), SHP[k]?.says || k.replace(GRID, (m, g, a, b) => `${GRIDS[g][2]}, ${a} by ${b} (type ${k} and a bracket)`)];
/** A key for a whole piece of maths. */
const pieceKey = ([t, says]) => ['=~' + t, mk(drawMaths(readMaths(t, true), null, true)), says];
const S2 = (...l) => l.map(shapeKey), G2 = k => SYMBOLS[k].map(symKey), /** the rest of a kind, under a heading */ M2 = k => OTHERS[k] ? ['More', ...OTHERS[k].map(symKey)] : [];
const T2 = g => TEMPLATES[g].map(pieceKey), F2 = (...l) => l.map(k => ['#' + k, pieceKey([`${k}(A)`])[1], SHP[k].says]);
/** The last symbols used, newest first. */
const recent = [];
/** The tabs where words and maths are written together: notes, working and written answers. */
const everything = () => everything.o ||= [
  ['Calculus', [...S2('int', 'lim', 'limits', 'evalat', 'intover', 'iint', 'iiint', 'oint', 'oiint', 'deriv', 'nderiv'), ...K('dydx ddx'), ...S2('pderiv', 'pderivn', 'pmixed', 'dot', 'ddot', 'dddot', 'limsup', 'liminf', 'maxover', 'minover', 'supover', 'infover', 'argmax', 'argmin'), ...G2('Calculus'), 'Rules', ...T2('Calculus'), ...M2('Calculus')]],
  ['Set theory', [...S2('curly', 'setof', 'icc', 'ioo', 'ico', 'ioc'), ...G2('Set theory'), ...S2('union', 'inter', 'bigsqcup', 'biguplus'), 'Ready made', ...T2('Set theory'), ...M2('Set theory')]],
  ['Logic', [...G2('Logic'), ...S2('bigwedge', 'bigvee'), 'Ready made', ...T2('Logic'), ...M2('Logic')]],
  ['Sums', S2('sum', 'sumover', 'prod', 'prodover', 'union', 'inter', 'coprod', 'bigoplus', 'bigotimes', 'bigodot', 'bigwedge', 'bigvee', 'bigsqcup', 'biguplus')],
  ['Vectors', [...S2('vec', 'bold', 'uline', 'uvec', 'hat', 'harpoon', 'lvec', 'lrvec', 'segment', 'abs', 'norm', 'ijvec', 'ijkvec', 'mat2x1', 'mat3x1', 'mat4x1', 'mat1x2', 'mat1x3', 'dotp', 'crossp', 'triplep', 'projon', 'inner', 'vline', 'bra', 'ket', 'braket', 'commu'), ...T2('Vectors')]],
  ['Counting', [...S2('nCr', 'nPr', 'binom'), ...K('!'), ...S2('multichoose', 'nHr', 'subfactorial', 'fallbar', 'risebar', 'stira', 'stirb', 'eulern', 'qbinom', 'cyclep'), ...T2('Counting')]],
  ['Probability', [...S2('prob', 'pgiven', 'expect', 'egiven', 'variance', 'covar', 'normald', 'binomd', 'poissond', 'geomd', 'negbind', 'uniformd', 'expond'), ...T2('Probability')]],
  ['Functions', K(`sin cos tan sec cosec cot arcsin arccos arctan sinh cosh tanh ${ED.fm ? 'arsinh arcosh artanh sech cosech coth ' : ''}log logb ln ex exp root max min sup inf arg Re Im sgn det tr rank dim ker gcd hcf lcm mod erf`)],
  ['Greek', G2('Greek')], ['Relations', [...G2('Relations'), ...M2('Relations')]], ['Operators', [...G2('Operators'), ...M2('Operators')]], ['Arrows', [...S2('xto', 'xfrom', 'ximp', 'xiff', 'xeq', 'xmap', 'xrev'), ...G2('Arrows'), ...M2('Arrows')]], ['Geometry', [...S2('segment', 'vec', 'lrvec', 'arcover', 'widehat'), ...G2('Geometry'), ...M2('Geometry')]],
  ['Matrices', S2('mat2x1', 'mat3x1', 'mat2x2', 'mat3x3', 'mat2x3', 'mat3x2', 'mat3x4', 'mat4x4', 'det2x2', 'det3x3', 'aug2x3', 'aug3x4', 'sqm2x2', 'sqm3x3', 'nrm2x2', 'brc2x2', 'cases2x2', 'cases3x2', 'rcase2x1', 'stk2x1', 'stk3x1', 'stk2x2', 'grid2x2', 'grid3x3', 'grid2x5')],
  ['Brackets', [...S2('abs', 'norm', 'floor', 'ceil', 'nint', 'sq', 'curly', 'ang', 'dbl', 'lbrc', 'rbrc', 'setof', 'icc', 'ioo', 'ico', 'ioc'), ...M2('Brackets')]],
  ['Accents', S2('bar', 'hat', 'tilde', 'vec', 'dot', 'ddot', 'dddot', 'caron', 'breve', 'acute', 'grave', 'ringed', 'widehat', 'widetilde', 'arcover', 'uline', 'uuline', 'both', 'pre', 'corners', 'overset', 'underset', 'brace', 'overbrace', 'strike', 'cancelto', 'boxed', 'circled')],
  ['Numbers', [...S2('congmod', 'modn', 'legendre', 'mixedn', 'bevel', 'repeating', 'basen', 'longdiv'), ...G2('Numbers and signs'), ...M2('Numbers and signs')]], ['Alphabets', F2('bb', 'cal', 'frak', 'bold', 'boldit', 'boldcal', 'boldfrak', 'sans', 'boldsans', 'slant', 'mono', 'upright')], ['Formulas', T2('Formulas')], ['Letters', K('a b c d e f g h i j k l m n o p q r s t u v w x y z A B C D E F G H I J K L M N O P Q R S T U V W X Y Z')]];
const keys = document.createElement('div'); keys.className = 'kb'; let kbTab = 0, kbFull = COARSE.matches, kbFor = null;
const found = q => FINDER.filter(x => q.split(' ').every(w => x.low.some(y => y.startsWith(w)))).slice(0, 120).map(x => x.k[0] === '~' && x.k.length > 1 ? pieceKey([x.k.slice(1), x.w]) : x.k[0] === '#' && x.k.length > 1 ? shapeKey(x.k.slice(1)) : symKey(ENTRY.get(x.k)));
let keyHTML = null;
function drawKeys(f) {
  const row = keys.querySelector('.kb-t')?.scrollLeft || 0; kbFor = f; const kind = f.w ? 'wk' : f.o.kind || 'Num', vs = f.w ? 'x y' : (f.o.vars || []).join(' '), T = [['Maths', K(`frac sq2 pow sqrt abs br π ${kind === 'Expr' && vs ? vs + ' ' : ''}ex ln ${FIRST[kind] || ''}`.trim())], ['Functions', K(`sin cos tan sec cosec cot arcsin arccos arctan ${ED.fm ? 'sinh cosh tanh arsinh arcosh artanh ' : ''}log logb ln ex root θ ! nCr nPr`)], ['Letters', K('a b c d e f g h i j k l m n o p q r s t u v w x y z')]];
  if (f.o.calc) T.splice(0, 3, ['Maths', K(`${f.o.small ? '' : 'x = '}- frac sq2 pow sqrt abs br π ex ln ! ∞`)], ['Functions', K('sin cos tan arcsin arccos arctan sinh cosh tanh log logb root nCr nPr int deriv sum prod')], ...(f.o.small ? [] : [T[2]]));
  else if (f.o.graph) T.splice(0, 2, ['Maths', K("x y = < ≤ > ≥ frac sq2 pow sqrt abs br , { } : [ ] π θ ex ln sub1 '")], ['Functions', K('sin cos tan sec cosec cot arcsin arccos arctan sinh cosh tanh log logb ln ex root floor( ceil( round( sign( min( max( mod( ddx int sum prod !')], ['Statistics', K('mean( median( total( length( stdev( stdevp( min( max( sort( ~ normalpdf( normalcdf( binompdf( binomcdf( nCr( nPr( polygon( distance( midpoint(')], ['Greek', G2('Greek')]);
  else if (f.w === true) { T[0][1].push(...S2('lim', 'sum', 'vec', 'mat2x2'), ...['→ to', '∞ infinity', '∴ therefore', '∈ in', '≈ approx', '≡ equiv', '⇔ iff', '° degree'].map(symKey)); T.splice(1, 2, ...everything()); if (recent.length) T.unshift(['Recent', recent]); } else T.splice(2, 0, ['Greek', G2('Greek')]); kbTab = Math.min(kbTab, T.length - 1);
  const b = keyHTML = x => { if (typeof x === 'string') return `<small class="kb-h">${x}</small>`; const [k, h, t] = x; return `<button type="button" tabindex="-1" data-k="${esc(k)}"${t ? ` title="${esc(t)}" aria-label="${esc(t)}"` : ''}>${h}</button>`; };
  keys.innerHTML = `<div class="kb-t${f.w === true ? ' many' : ''}">${T.map((t, i) => `<button type="button" tabindex="-1" data-tab="${i}" aria-pressed="${i === kbTab}">${t[0]}</button>`).join('')}<span class="sp"></span>${f.w === true ? '<input class="kb-s" type="search" placeholder="Find a symbol" aria-label="Find a symbol" autocomplete="off" spellcheck="false">' : ''}<button type="button" tabindex="-1" data-full aria-pressed="${kbFull}">Number pad</button></div><div class="kb-b"><div class="kb-k">${T[kbTab][1].map(b).join('')}</div>${kbFull ? `<div class="kb-n">${K('7 8 9 + 4 5 6 - 1 2 3 × 0 . = /').map(b).join('')}<button type="button" tabindex="-1" data-k="left" aria-label="Left">${ic('back')}</button><button type="button" tabindex="-1" data-k="right" aria-label="Right">${ic('fwd')}</button><button type="button" tabindex="-1" data-k="del" aria-label="Delete">${ic('del')}</button><button type="button" tabindex="-1" data-k="done" class="go" aria-label="Done">${ic('ok')}</button></div>` : ''}</div>`;
  tabsAt(row);
}
/** The row of tabs stays where it was scrolled to, moved only as far as it takes to show the chosen tab and a bit of the next one. */
function tabsAt(x) { const t = keys.querySelector('.kb-t'), b = t.querySelector('[data-tab][aria-pressed=true]'); if (!b) return; const l = b.offsetLeft - t.offsetLeft; t.scrollLeft = Math.max(Math.min(x, l - 56), l + b.offsetWidth + 56 - t.clientWidth); }
keys.addEventListener('input', e => { if (!e.target.matches('.kb-s')) return; e.stopPropagation(); const q = e.target.value.trim().toLowerCase(), l = q ? found(q) : null; keys.querySelector('.kb-k').innerHTML = l ? l.map(keyHTML).join('') || '<span class="soft">Nothing by that name.</span>' : ''; if (!l) { drawKeys(kbFor); keys.querySelector('.kb-s').focus(); } });
keys.addEventListener('keydown', e => { if (!e.target.matches('.kb-s')) return; e.stopPropagation(); if (e.key === 'Enter') { e.preventDefault(); const b = keys.querySelector('.kb-k button'); if (b) { kbFor.press(b.dataset.k); sfx('key'); used(b); drawKeys(kbFor); } } else if (e.key === 'Escape') { drawKeys(kbFor); kbFor.focus(); } });
// A mouse presses a key at once. A finger may be about to scroll, so its key waits for the click, which only comes if the finger did not move.
let kbDone = false;
keys.addEventListener('pointerdown', e => { if (e.target.matches('.kb-s')) return; e.preventDefault(); kbDone = e.pointerType === 'mouse'; if (kbDone) hitKey(e.target.closest('button')); });
keys.addEventListener('click', e => { if (!kbDone || !e.detail) hitKey(e.target.closest('button')); });
function hitKey(b) { if (!b || !kbFor) return; const d = b.dataset; if (d.tab) { kbTab = +d.tab; drawKeys(kbFor); } else if ('full' in d) { kbFull = !kbFull; drawKeys(kbFor); } else { if (d.k === '()') { kbFor.focus(); kbFor.pair(); kbFor.changed(); } else kbFor.press(d.k); sfx('key'); used(b); } }
/** Remember a symbol that was picked. */
function used(b) { const k = b.dataset.k; if (kbFor.w !== true || !/^[=#]./.test(k)) return; const i = recent.findIndex(x => x[0] === k); if (i >= 0) recent.splice(i, 1); else if (!recent.length) kbTab++; recent.unshift([k, b.innerHTML, b.title]); recent.length = Math.min(recent.length, 24); }
/** Show the keys under a line. `after`: the element they go below. */
function keysAt(f, after) { if (kbFor !== f || !keys.isConnected) drawKeys(f); if (after.nextElementSibling !== keys) after.after(keys); }

// ---------------------------------------------------------------- sentences with maths in them
/** A written answer is kept as plain text, with each piece of maths between dollar signs: "so $x^2>0$". A real dollar sign is kept as \$. */
const PIECE = /\\\$|\$([^$\n]+)\$/g, ZW = /\u200b/g;
const chipMath = m => m.trim() ? `<math>${drawMaths(readMaths(m, true), null, true)}</math>` : '<span class="mf-h">maths</span>';
function pieces(s, words, chip) { let o = '', at = 0; for (const m of s.matchAll(PIECE)) { o += words(s.slice(at, m.index)) + (m[1] === undefined ? '$' : chip(m[1])); at = m.index + m[0].length; } return o + words(s.slice(at)); }
const proseHTML = s => pieces(s, esc, m => `<span class="chip">${chipMath(m)}</span>`);
const isChip = n => n?.nodeType === 1 && n.classList.contains('chip');
/** A box for a written answer: ordinary typing over as many lines as you like, with maths put into the sentence. */
class Writer {
  constructor(raw, hint) {
    this.raw = raw; this.past = []; this.next = []; this.at = null; this.stamp = 0; const e = this.el = document.createElement('div'); e.className = 'wr';
    e.innerHTML = `<div class="wr-e" contenteditable="true" role="textbox" aria-multiline="true" aria-label="Your answer" spellcheck="true" data-ph="${esc(hint)}"></div><div class="wr-b"><button type="button" class="sub" title="Put maths in your answer (Ctrl+M)">${mk('<msqrt><mi>x</mi></msqrt>')} Add maths</button><span class="cap">or press Ctrl+M</span></div><div class="wr-m" hidden></div>`; [this.e, this.bar, this.panel] = e.children; const b = this.bar.firstChild;
    b.addEventListener('pointerdown', x => x.preventDefault()); b.addEventListener('click', () => this.maths());
    this.e.addEventListener('beforeinput', x => this.before(x)); this.e.addEventListener('input', () => this.store()); this.e.addEventListener('keydown', x => this.key(x));
    this.e.addEventListener('pointerdown', x => { if (x.target.closest('.chip')) x.preventDefault(); }); this.e.addEventListener('click', x => { const c = x.target.closest('.chip'); if (c) this.maths(c); });
    for (const k of ['copy', 'cut']) this.e.addEventListener(k, x => { const s = getSelection(); if (s.isCollapsed) return; x.preventDefault(); x.clipboardData.setData('text/plain', this.read(s.getRangeAt(0).cloneContents())); if (k === 'cut') { this.at = this.pos(); s.getRangeAt(0).deleteContents(); this.store(); } });
    this.panel.addEventListener('keydown', x => { if (x.key === 'Escape') { x.stopPropagation(); this.done(true); } });
    e.addEventListener('focusout', () => setTimeout(() => { if (this.chip && document.hasFocus() && !e.contains(document.activeElement)) this.done(false); }));
    this.set(raw.value);
  }
  set(s) { this.done(false); this.e.innerHTML = pieces(s, esc, m => `\u200b<span class="chip" contenteditable="false" data-m="${esc(m)}">${chipMath(m)}</span>\u200b`) + (s.endsWith('\n') ? '\n' : ''); this.look(); }
  look() { this.e.classList.toggle('empty', !this.e.querySelector('.chip') && !this.e.textContent.replace(ZW, '')); }
  focus() { this.e.focus({ preventScroll: true }); if (!this.mine()) this.place(1e9); }
  /** What has been written, as text. */
  read(root = this.e) {
    let o = ''; const go = n => { for (const c of n.childNodes) if (c.nodeType === 3) o += c.data.replace(ZW, '').replace(/\u00a0/g, ' ').replace(/\$/g, '\\$'); else if (isChip(c)) { const m = c.dataset.m.trim(); if (m) o += `$${m}$`; } else if (c.nodeName === 'BR') o += '\n'; else { if (/^(DIV|P)$/.test(c.nodeName) && o && !o.endsWith('\n')) o += '\n'; go(c); } }; go(root); return o;
  }
  /** Save it. Quick typing is undone together; `same` is more of the change before. */
  store(same = false) {
    this.look(); const t = this.read().replace(/\s+$/, ''), old = this.raw.value, now = Date.now(); if (t === old) return; if (!same && (now - this.stamp > 700 || !this.past.length || this.cut)) { this.cut = false; this.past.push([old, this.at ?? 0]); if (this.past.length > 200) this.past.shift(); } this.next = []; if (!same) this.stamp = now; this.raw.value = t; tell(this.raw);
  }
  undo(a, b) { if (!a.length) return; this.done(false); const [t, c] = a.pop(); b.push([this.raw.value, this.pos()]); this.raw.value = t; this.set(t); this.focus(); this.place(c); this.stamp = 0; tell(this.raw); }

  // ---- where the cursor is, counted in letters, line breaks and pieces of maths
  mine() { const s = getSelection(); return s.rangeCount && this.e.contains(s.anchorNode) ? s.getRangeAt(0) : null; }
  pos() { const r = this.mine(); if (!r) return this.at; const q = document.createRange(); q.setStart(this.e, 0); q.setEnd(r.startContainer, r.startOffset); let k = 0; const go = n => { for (const c of n.childNodes) if (c.nodeType === 3) k += c.data.replace(ZW, '').length; else if (isChip(c) || c.nodeName === 'BR') k++; else go(c); }; go(q.cloneContents()); return k; }
  place(k) {
    const r = document.createRange(); r.selectNodeContents(this.e); r.collapse(false); const go = n => { for (const c of n.childNodes) { if (c.nodeType === 3) { const l = c.data.replace(ZW, '').length; if (k <= l && l) { let i = 0; while (k || c.data[i] === '\u200b') { if (c.data[i] !== '\u200b') k--; i++; } r.setStart(c, i); return true; } k -= l; } else if (isChip(c) || c.nodeName === 'BR') { if (!k) { r.setStartBefore(c); return true; } k--; } else if (go(c)) return true; } }; go(this.e); r.collapse(true); this.to(r);
  }
  to(r) { const s = getSelection(); s.removeAllRanges(); s.addRange(r); }
  after(n) { let t = n.nextSibling; if (t?.nodeType !== 3 || t.data[0] !== '\u200b') { t = document.createTextNode('\u200b'); n.after(t); } const r = document.createRange(); r.setStart(t, 1); r.collapse(true); this.to(r); }
  /** The piece of maths right beside the cursor, if there is one. */
  beside(d) { const s = getSelection(); if (!s.isCollapsed || !this.mine()) return null; let n = s.anchorNode, o = s.anchorOffset; const go = n => d < 0 ? n.previousSibling : n.nextSibling; if (n.nodeType === 3) { if ((d < 0 ? n.data.slice(0, o) : n.data.slice(o)).replace(ZW, '')) return null; n = go(n); } else n = n.childNodes[d < 0 ? o - 1 : o]; while (n?.nodeType === 3 && !n.data.replace(ZW, '')) n = go(n); return isChip(n) ? n : null; }

  // ---- typing
  before(e) {
    const t = e.inputType; this.at = this.pos(); if (t !== this.kind || /\s/.test(e.data || '')) this.cut = true; /* undo goes back a word at a time */ this.kind = t; const stop = f => { e.preventDefault(); f?.(); };
    if (t === 'insertParagraph' || t === 'insertLineBreak') stop(() => this.put('\n')); else if (t === 'insertFromPaste' || t === 'insertFromDrop') stop(() => this.put((e.dataTransfer?.getData('text/plain') || e.data || '').replace(/\r\n?/g, '\n'))); else if (t.startsWith('format')) stop(); else if (t === 'historyUndo') stop(() => this.undo(this.past, this.next)); else if (t === 'historyRedo') stop(() => this.undo(this.next, this.past));
    else if (/^delete(Content|Word)(Back|For)ward$/.test(t)) { const c = this.beside(t.includes('Back') ? -1 : 1); if (c) stop(() => { this.after(c); c.remove(); this.store(); }); }
  }
  put(s) {
    s = s.replace(PIECE, (m, x) => x && /\\[A-Za-z]/.test(x) ? `$${fromTex(x)}$` : m); const r = this.mine(); if (!r) return; r.deleteContents(); const d = document.createElement('template'); d.innerHTML = pieces(s, esc, m => `\u200b<span class="chip" contenteditable="false" data-m="${esc(m)}">${chipMath(m)}</span>\u200b`); const last = d.content.lastChild; if (!last) return this.store(); r.insertNode(d.content); r.setStartAfter(last); r.collapse(true);
    const q = document.createRange(); q.selectNodeContents(this.e); q.setStart(r.startContainer, r.startOffset); if (s.endsWith('\n') && !q.toString().replace(ZW, '') && !q.cloneContents().querySelector('.chip')) { const t = document.createTextNode('\n'); r.insertNode(t); r.setStart(t, 0); } /* a line with nothing on it yet still has to show */ r.collapse(true); this.to(r); this.store(); this.see(r);
  }
  see(r) { const b = r.getClientRects()[0] || r.startContainer.parentElement?.getBoundingClientRect(), v = this.e.getBoundingClientRect(); if (b && b.bottom > v.bottom - 6) this.e.scrollTop += b.bottom - v.bottom + 12; }
  key(e) {
    const c = (e.ctrlKey || e.metaKey) && !e.altKey, k = e.key.toLowerCase(), go = f => { e.preventDefault(); f(); };
    if (c && k === 'm') go(() => this.maths(this.beside(-1) || this.beside(1))); else if (c && k === 'enter') go(() => onward(this.raw)); else if (c && (k === 'y' || (k === 'z' && e.shiftKey))) go(() => this.undo(this.next, this.past)); else if (c && k === 'z') go(() => this.undo(this.past, this.next));
    else if (!c && !e.shiftKey && !e.altKey && (k === 'arrowleft' || k === 'arrowright')) { const d = k === 'arrowleft' ? -1 : 1, n = this.beside(d); if (n) go(() => { if (d > 0) return this.after(n); const r = document.createRange(); r.setStartBefore(n); r.collapse(true); this.to(r); }); }
  }

  // ---- maths
  /** Open a piece of maths to work on, or put a new one in at the cursor. Words that are selected become maths. */
  maths(chip) {
    if (chip && chip === this.chip) return this.f.focus(); this.done(false);
    if (!chip) { this.focus(); this.at = this.pos(); const r = this.mine(), s = this.read(r.cloneContents()).replace(/\\?\$/g, '').trim(); if (s.includes('\n') || s.length > 120) r.collapse(false); else r.deleteContents(); chip = document.createElement('span'); chip.className = 'chip'; chip.contentEditable = 'false'; chip.dataset.m = r.collapsed && s.length <= 120 && !s.includes('\n') ? s : ''; chip.innerHTML = chipMath(chip.dataset.m); r.insertNode(chip); chip.before('\u200b'); chip.after('\u200b'); this.look(); } else this.at = this.pos();
    this.stamp = 0; this.store(); this.chip = chip; this.first = !chip.dataset.m; chip.classList.add('on'); this.panel.hidden = false; this.panel.innerHTML = `<div class="wr-l"><i></i><button type="button" class="go">Done</button></div>`; const L = this.panel.firstChild, b = L.lastChild; b.addEventListener('pointerdown', e => e.preventDefault()); b.addEventListener('click', () => this.done(true));
    const f = this.f = new MathField({ value: chip.dataset.m, words: true, label: 'Maths in your answer', hint: 'Maths goes here', enter: () => this.done(true), focus: f => keysFor(f, L), change: v => { if (!this.chip) return; this.chip.dataset.m = v.replace(/\$/g, ''); this.chip.innerHTML = chipMath(this.chip.dataset.m); this.store(!this.first); this.first = false; } }); L.firstChild.replaceWith(f.el); f.draw(); f.focus();
  }
  done(back) { const c = this.chip; if (!c) return; this.f.tidy(); this.chip = null; c.classList.remove('on'); if (back) { this.e.focus({ preventScroll: true }); this.after(c); } this.panel.hidden = true; this.panel.innerHTML = ''; this.stamp = 0; if (!c.dataset.m.trim()) { c.remove(); this.store(true); } this.look(); }
}