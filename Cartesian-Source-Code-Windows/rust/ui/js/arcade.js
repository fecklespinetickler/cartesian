// The minigames. Rust deals each round and keeps the scores; this file plays them. Every game is scored out of 1000.
'use strict';
let G = null;
const PIC = { pairs: 'M4 4h5v12H4zM11 4h5v12h-5M6.500 8v4M13.500 8v4', order: 'M2.500 10h15M5 7.500v5M10 7.500v5M15 7.500v5', tf: 'M2.500 10.500l3 3 5-6M12.500 7.500l5 5M17.500 7.500l-5 5', curve: D.wave, slip: 'M3 5h9M3 10h6M3 15h7M13 10.500a3 3 0 1 0 0 .01M15.500 13l2.500 3', target: 'M10 2.500a7.500 7.500 0 1 0 0 15 7.500 7.500 0 0 0 0-15M10 6.500a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7M10 10v.01', aim: 'M3 16C6 16 8 5 17 5M3 12.500L16 2.500' }; for (const k in PIC) D['g-' + k] = PIC[k];
/** The minigames, shown under the practice modes. */
const arcList = d => `<h2 class="arch">Minigames</h2><p class="soft">Short rounds of one skill each. ${d.left > 0 ? `Up to ${d.left} more XP from them today.` : `You have had today’s ${d.daily} XP from them. Scores still count.`}</p>${stag('div', 'games', d.games.map(g => `<button class="card game ${g.own ? '' : 'shut'}" ${g.own ? `data-act="arc" data-arg="${g.id}"` : 'disabled'}><span class="gpic">${ic(g.own ? 'g-' + g.id : 'lock')}</span><span class="gtx"><b>${g.name}</b><span>${g.about}</span><small>${g.own ? (g.best ? `Best: ${g.best}` : 'Not played yet') : `Beat ${plural(g.need, 'level')} to unlock`}</small></span></button>`))}`;
ACT.arc = k => go('arcade', k);
V.arcade = async k => {
  const g = await api('arcGo', { k }); G = { ...g, at: 0, pts: 0, right: 0, t0: performance.now(), log: [], over: false };
  return { cls: 'thin arc', h: `<header class="qbar"><b>${esc(g.name)}</b><span id="gst" class="soft num"></span><span class="sp"></span><span id="gpt" class="num gpts">0</span>${btn('nav', 'Leave', 'play')}</header><div id="stage"></div>`, after() { PLAY[k](g.d); } };
};
const stage = h => { const s = $('#stage'); if (s) s.innerHTML = h; return s; };
const say = t => { const e = $('#gst'); if (e) e.textContent = t; };
const score = n => { G.pts = Math.max(0, G.pts + n); const e = $('#gpt'); if (!e) return; e.textContent = Math.round(G.pts); e.classList.remove('up'); void e.offsetWidth; e.classList.add('up'); };
const inGame = g => G === g && view === 'arcade' && !g.over;
/** The end of a game: keep the score and say how it went. */
async function over(line, more = '') {
  const g = G; if (g.over) return; g.over = true; const r = await api('arcEnd', { k: g.id, score: Math.min(1000, Math.round(g.pts)) }); if (G !== g || view !== 'arcade') return;
  if (r.new || r.score >= 900) { sfx('finish'); burst(); } else sfx('part'); say('');
  stage(`<section class="card score"><div class="grade"><b>${r.score}</b><span class="cap">out of 1000</span></div><div><h1>${r.new ? 'New best' : r.score >= 900 ? 'Superb' : r.score >= 600 ? 'Nicely done' : r.score >= 300 ? 'Getting there' : 'Have another go'}</h1><p class="big">${line}</p>${r.xp ? `<p class="gain">+${r.xp} XP</p>` : ''}<p class="soft">Your best is ${r.best}.</p><div class="row">${btn('arc', 'Play again', g.id, 'go', 'data-enter')}${btn('nav', 'Other games', 'play')}</div></div></section>${more}`); $('[data-enter]').focus({ preventScroll: true });
}
/** A countdown in the header. `done` is called once if the game is still going. */
function clock(s, done) { const g = G, end = performance.now() + s * 1000, f = () => { if (!inGame(g)) return; const l = (end - performance.now()) / 1000; say(mm(l)); if (l <= 0) done(); }; f(); timers.push(setInterval(f, 200)); }
const secs = () => (performance.now() - G.t0) / 1000;
/** One right or wrong answer in a game made of rounds: say why, then carry on. */
function verdict(ok, why, go1, label = 'Next') { sfx(ok ? 'right' : 'wrong'); if (ok) G.right++; const e = document.createElement('div'); e.className = `gwhy ${ok ? 'ok' : 'no'}`; e.innerHTML = `${ic(ok ? 'ok' : 'no')}<div>${why}</div><button class="go" data-enter>${label}</button>`; $('#stage').append(e); const b = $('button', e); b.onclick = go1; b.focus({ preventScroll: true }); e.scrollIntoView({ block: 'nearest', behavior: Scene.still ? 'auto' : 'smooth' }); }

/** A curve on axes, as a picture. The grid is one unit. */
function plotSVG(pts, o = {}) { const R = 6, S = 40, P = (x, y) => `${(S * (x + R)).toFixed(1)} ${(S * (R * .75 - y)).toFixed(1)}`, g = Array.from({ length: 11 }, (_, i) => i - 5).map(i => `M${P(i, 4.5)}V${S * 9}${Math.abs(i) < 5 ? `M${P(-6, i)}H${S * 12}` : ''}`).join(''); return `<svg class="gplot" viewBox="0 0 ${S * 12} ${S * 9}" role="img" aria-label="${o.label || 'A curve'}"><path class="gg" d="${g}"/><path class="ga" d="M${P(-6, 0)}H${S * 12}M${P(0, 4.5)}V${S * 9}"/>${pts.map(p => `<path class="gc" d="${p.map((q, i) => (i ? 'L' : 'M') + P(...q)).join('')}"/>`).join('')}${o.extra ? o.extra(P, S) : ''}</svg>`; }

const PLAY = {
  pairs(d) {
    const g = G; let up = [], found = 0, moves = 0, wait1 = false; stage(`<p class="soft gtip">${esc(d.deck)}. ${esc(g.about)}</p><div class="cards16">${d.cards.map((c, i) => `<button class="mem" data-i="${i}" aria-label="Card ${i + 1}, face down"><span class="mb" aria-hidden="true">${ic('wave')}</span><span class="mf2">${c.h}</span></button>`).join('')}</div>`); timers.push(setInterval(() => inGame(g) && say(`${mm(secs())}, ${plural(moves, 'move')}`), 250));
    for (const b of $$('.mem')) shrink($('.mf2', b)); $('.cards16').onclick = async e => {
      const b = e.target.closest('.mem'); if (!b || wait1 || b.classList.contains('up')) return; b.classList.add('up'); b.setAttribute('aria-label', `Card ${+b.dataset.i + 1}: ${b.textContent.trim()}`); sfx('tap'); up.push(b); if (up.length < 2) return; moves++; const [x, y] = up, ok = d.cards[x.dataset.i].p === d.cards[y.dataset.i].p; up = []; wait1 = true; await wait(ok ? 260 : 950); wait1 = false; if (!inGame(g)) return;
      if (ok) { for (const c of [x, y]) { c.classList.add('got'); c.disabled = true; } found++; sfx('right', Math.min(found, 9)); g.pts = Math.max(0, Math.round(1000 * found / 8 - Math.max(0, moves - 10) * 12 - Math.max(0, secs() - 45) * 2)); score(0); if (found === 8) { await wait(400); if (inGame(g)) over(`All 8 pairs in ${plural(moves, 'move')} and ${Math.round(secs())} seconds.`); } } else for (const c of [x, y]) { c.classList.remove('up'); c.setAttribute('aria-label', `Card ${+c.dataset.i + 1}, face down`); }
    };
  },
  order(d) {
    const g = G, next = () => {
      if (!inGame(g)) return; const v = d[g.at]; if (!v) return over(`${g.right} of ${d.length} lines in order.`); const want = v.map((x, i) => i).sort((a, b) => v[a].n - v[b].n), t0 = performance.now(); let got = []; say(`${g.at + 1} of ${d.length}`);
      stage(`<p class="gq">Smallest first</p><div class="ordv">${v.map((x, i) => `<button class="card ordc" data-i="${i}">${x.h}</button>`).join('')}</div><div class="numl" aria-live="polite"></div>`); $('.ordv').onclick = e => {
        const b = e.target.closest('.ordc'); if (!b || b.disabled || got.length === 5) return; const i = +b.dataset.i, ok = want[got.length] === i; if (!ok) { got = [5, 5, 5, 5, 5]; b.classList.add('no'); } else { got.push(i); b.disabled = true; b.classList.add('ok'); sfx('tap'); } if (got.length < 5) return; for (const c of $$('.ordc')) c.disabled = true; g.at++;
        if (ok) score(Math.round(1000 / d.length * (1 - Math.min(.4, Math.max(0, (performance.now() - t0) / 1000 - 8) / 60)))); const lo = v[want[0]].n, hi = v[want[4]].n; $('.numl').innerHTML = `<div class="nline">${want.map((i, k) => `<span class="${k % 2 ? 'low' : ''}" style="left:${(100 * (v[i].n - lo) / (hi - lo)).toFixed(1)}%"><b>${v[i].h}</b><small>${v[i].d.replace('-', '−')}</small></span>`).join('')}</div>`; verdict(ok, ok ? 'In order.' : 'Here is where they really go.', next);
      };
    }; next();
  },
  tf(d) {
    const g = G; let run = 0, shut = true; const ask1 = () => { shut = false; const x = d[g.at % d.length]; stage(`<div class="card tfc"><p>${x.h}</p></div><div class="tfb"><button data-v="1">${ic('ok')}True</button><button data-v="">${ic('no')}False</button></div><p class="cap gtip">You can use the left and right arrow keys.</p>`); $('.tfb').onclick = e => { const b = e.target.closest('button'); if (b) hit(!!b.dataset.v); }; };
    const hit = v => { if (shut || !inGame(g)) return; shut = true; const x = d[g.at], ok = x.ok === v; g.at++; g.log.push([x, ok]); run = ok ? run + 1 : 0; if (ok) g.right++; sfx(ok ? 'right' : 'wrong', Math.min(run, 9)); score(ok ? 40 + Math.min(run, 6) * 5 : -40); $('.tfc').classList.add(ok ? 'ok' : 'no'); if (g.at >= d.length) return end(); setTimeout(() => inGame(g) && ask1(), ok ? 170 : 420); };
    const end = () => { const bad = g.log.filter(l => !l[1]); over(`${g.right} right out of ${g.log.length}.`, bad.length ? `<section class="card"><h2>Worth another look</h2><ul class="tfl">${bad.map(([x]) => `<li><div>${x.h}</div><p class="soft"><b>${x.ok ? 'True' : 'False'}.</b> ${x.why}</p></li>`).join('')}</ul></section>` : ''); };
    g.key = e => { if (e.repeat) return; if (e.key === 'ArrowLeft') hit(true); else if (e.key === 'ArrowRight') hit(false); else return; e.preventDefault(); }; clock(60, end); ask1();
  },
  curve(d) {
    const g = G, next = () => { if (!inGame(g)) return; const x = d[g.at]; if (!x) return over(`${g.right} of ${d.length} curves matched.`); const t0 = performance.now(); say(`${g.at + 1} of ${d.length}`); stage(`<div class="card gfig">${plotSVG(x.pts)}</div><div class="opts4">${x.opts.map((h, i) => `<button data-i="${i}">${h}</button>`).join('')}</div>`);
      $('.opts4').onclick = e => { const b = e.target.closest('button'); if (!b || b.disabled) return; const ok = +b.dataset.i === x.ok; for (const c of $$('.opts4 button')) { c.disabled = true; if (+c.dataset.i === x.ok) c.classList.add('ok'); } if (!ok) b.classList.add('no'); g.at++; if (ok) score(Math.round(125 - Math.min(40, Math.max(0, (performance.now() - t0) / 1000 - 5) * 2))); verdict(ok, ok ? 'That is the one.' : `It is ${x.opts[x.ok]}`, next); }; }; next();
  },
  slip(d) {
    const g = G, next = () => { if (!inGame(g)) return; const x = d[g.at]; if (!x) return over(`${g.right} of ${d.length} slips found.`); const t0 = performance.now(); say(`${g.at + 1} of ${d.length}`); stage(`<section class="card"><p class="gq">${x.t}</p><p class="soft">Tap the first line that goes wrong.</p><ol class="slips">${x.lines.map((h, i) => `<li><button data-i="${i}"><span class="num">${i + 1}</span><span>${h}</span></button></li>`).join('')}</ol></section>`);
      $('.slips').onclick = e => { const b = e.target.closest('button'); if (!b || b.disabled) return; const ok = +b.dataset.i === x.bad; for (const c of $$('.slips button')) { c.disabled = true; if (+c.dataset.i === x.bad) c.classList.add('ok'); } if (!ok) b.classList.add('no'); g.at++; if (ok) score(Math.round(125 - Math.min(40, Math.max(0, (performance.now() - t0) / 1000 - 12) * 1.5))); verdict(ok, `Line ${x.bad + 1}. ${x.why}`, next); }; }; next();
  },
  target(d) {
    const g = G, OP = { '+': (a, b) => a + b, '−': (a, b) => a - b, '×': (a, b) => a * b, '÷': (a, b) => a / b }, next = () => {
      if (!inGame(g)) return; const x = d[g.at]; if (!x) return over(`${g.right} of ${d.length} targets made.`); const t0 = performance.now(); let n, past, a, op; say(`${g.at + 1} of ${d.length}`); const fresh = () => { n = x.n.map((v, i) => ({ v, i })); past = []; a = null; op = ''; };
      const show = v => Number.isInteger(v) ? String(v).replace('-', '−') : String(+v.toFixed(3)).replace('-', '−'), draw = () => { stage(`<div class="tgt"><span class="cap">Make</span><b>${x.t}</b></div><div class="nums4">${[0, 1, 2, 3].map(i => { const c = n.find(y => y.i === i); return c ? `<button class="card" data-n="${i}" aria-pressed="${a === i}">${show(c.v)}</button>` : '<span></span>'; }).join('')}</div><div class="ops4">${Object.keys(OP).map(o => `<button data-o="${o}" aria-pressed="${op === o}">${o}</button>`).join('')}</div><div class="row">${btn('', ic('undo') + 'Undo', '', 'sub', 'data-u')}<button data-skip class="sub">Give up</button></div><p class="cap gtip">Tap a number, an operation, then another number. Use all four.</p>`); };
      $('#stage').onclick = e => { const b = e.target.closest('button'); if (!b || !inGame(g) || $('.gwhy')) return; if ('u' in b.dataset) { const p = past.pop(); if (p) n = p; a = null; op = ''; return draw(); } if ('skip' in b.dataset) { g.at++; return verdict(false, `One way: ${esc(x.how)}`, next); } if (b.dataset.o) { if (a !== null) op = b.dataset.o; return draw(); } if (!b.dataset.n) return; const i = +b.dataset.n; if (a === null || !op) { a = a === i ? null : i; return draw(); } if (a === i) return; const p = n.find(y => y.i === a), q = n.find(y => y.i === i), v = OP[op](p.v, q.v); if (!Number.isFinite(v)) return sfx('wrong'); past.push(n); n = n.filter(y => y !== p && y !== q).concat({ v, i }); a = i; op = ''; sfx('tap'); draw(); if (n.length > 1) return; const ok = Math.abs(v - x.t) < 1e-9; if (!ok) { sfx('part'); say('Not quite. Undo and try again'); return; } g.at++; score(Math.round(200 - Math.min(90, Math.max(0, (performance.now() - t0) / 1000 - 20)))); verdict(true, 'Bang on.', next); }; fresh(); draw();
    }; next();
  },
  aim(d) {
    const g = G, next = () => { $('#stage').onpointerdown = null; if (!inGame(g)) return; const x = d[g.at]; if (!x) return over(`Your lines were ${g.err ? `about ${(g.err / d.length).toFixed(1)}°` : 'exactly'} ${g.err ? 'out on average' : 'right'}.`); say(`${g.at + 1} of ${d.length}`); let A = x.m > 0 ? -20 : 20, done = false;
      const line = (m, c) => { const a = Math.atan(m), L = 2.6, f = s => [x.x + s * L * Math.cos(a), x.y + s * L * Math.sin(a)]; return (P) => `<path class="${c}" d="M${P(...f(-1))}L${P(...f(1))}"/>`; }, fig = () => plotSVG(x.pts, { label: 'A curve with a line to turn', extra: P => (done ? line(x.m, 'gtr1')(P) : '') + line(Math.tan(A * Math.PI / 180), 'gl1')(P) + `<circle class="gp1" cx="${P(x.x, x.y).split(' ')[0]}" cy="${P(x.x, x.y).split(' ')[1]}" r="7"/>` });
      stage(`<div class="card gfig">${fig()}</div><div class="aimr"><input type="range" min="-89" max="89" step="0.5" value="${A}" aria-label="Turn the line"><button class="go" data-set>Set it</button></div>`); const F = $('.gfig'), R = $('.aimr input'), draw = () => { F.innerHTML = fig(); }; R.oninput = () => { A = +R.value; draw(); };
      const turn = e => { const b = $('svg', F).getBoundingClientRect(), k = b.width / 12, dx = (e.clientX - b.left) / k - 6 - x.x, dy = 4.5 - (e.clientY - b.top) / k - x.y; if (Math.hypot(dx, dy) < .15) return; A = Math.max(-89, Math.min(89, Math.atan(dy / (dx || 1e-9)) * 180 / Math.PI)); R.value = A; draw(); };
      F.onpointerdown = e => { if (done) return; F.setPointerCapture(e.pointerId); turn(e); F.onpointermove = turn; }; F.onpointerup = F.onpointercancel = () => { F.onpointermove = null; };
      $('[data-set]').onclick = () => { done = true; $('[data-set]').disabled = R.disabled = true; F.onpointermove = null; draw(); const off = Math.abs(A - Math.atan(x.m) * 180 / Math.PI); g.err = (g.err || 0) + off; g.at++; score(Math.round(1000 / d.length * Math.max(0, 1 - Math.max(0, off - .7) / 18))); verdict(off < 4, `${off < 1 ? 'Spot on' : `${off.toFixed(1)}° out`}. The curve is ${x.eq}, and its gradient there is ${x.g.replace('-', '−')}.`, next); }; }; next();
  },
};
/** Make maths fit the card it is on. */
function shrink(e) { const f = () => { const m = $('math', e); if (!m) return; const b = e.getBoundingClientRect(), w = m.getBoundingClientRect().width; if (w > b.width - 10 && b.width) e.style.fontSize = Math.max(8, parseFloat(getComputedStyle(e).fontSize) * (b.width - 10) / w) + 'px'; }; requestAnimationFrame(f); }
document.addEventListener('keydown', e => { if (view === 'arcade' && G && !G.over) G.key?.(e); });
