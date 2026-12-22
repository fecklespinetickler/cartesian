// Learning: what there is to learn, and one topic at a time: the idea, the method, every kind of question, then your turn.
'use strict';
let lbook = null, L = null;
/** One dot for each topic of a chapter. Filled once it is learned. */
const dots = s => `<span class="ldots" aria-hidden="true">${s.map(x => `<i class="${x.on ? 'on' : ''}"></i>`).join('')}</span>`;
V.learn = async () => {
  const d = await api('learn'), n = d.next; if (!d.books.some(b => b.id === lbook)) lbook = (d.books.find(b => b.chs.some(c => c.id === n?.id)) || d.books[0]).id; const b = d.books.find(x => x.id === lbook);
  return { h: `<header class="top"><div><h1>Learn</h1><p class="soft">${d.n} of ${d.of} topics learned</p></div></header>
  ${n ? `<section class="card hero lhero"><div><p class="cap">${d.n ? 'Next' : 'Start here'}: ${esc(n.label)}</p><h2>${esc(n.name)}</h2><p>${n.hook}</p><div class="row">${btn('lesson', d.n ? 'Carry on learning' : 'Start learning', `${n.id}:${n.sec}`, 'go')}${btn('chapter', 'Open the level', n.id)}</div></div>${curve(d.n / d.of, true)}</section>` : `<section class="card hero"><div><h2>You have learned every topic</h2><p>Open any of them again below, or go on to practice and mock exams.</p></div>${curve(1, true)}</section>`}
  <div class="tabs" role="tablist">${d.books.map(x => { const k = x.chs.reduce((a, c) => a + c.learned, 0), m = x.chs.reduce((a, c) => a + c.secs.length, 0); return `<button role="tab" data-act="lbook" data-arg="${x.id}" aria-selected="${x.id === lbook}">${x.short} <span class="cap num">${k}/${m}</span></button>`; }).join('')}</div>
  ${stag('div', 'lchs', b.chs.map(c => `<article class="ch ${c.learned === c.secs.length ? 'done' : ''} ${c.id === n?.id ? 'open here' : ''}"><div class="ch-r"><span class="ch-n">${c.n}</span><button class="ch-t" data-act="secs2"><b>${esc(c.name)}</b><span class="cap">${c.learned === c.secs.length ? 'Every topic learned' : `${c.learned} of ${plural(c.secs.length, 'topic')} learned`}</span></button>${dots(c.secs)}<button class="sub chev" data-act="secs" aria-label="Topics in ${esc(c.name)}" aria-expanded="${c.id === n?.id}">${ic('down')}</button></div><div class="fold"><div>${c.secs.map((s, i) => `<div class="sec"><span class="n">${s.on ? `<span class="ltick">${ic('ok')}</span>` : `${c.n}.${i + 1}`}</span><span class="t">${esc(s.name)}</span>${btn('lesson', s.on ? 'Look again' : 'Learn', `${c.id}:${i + 1}`, s.on ? 'sub' : '')}</div>`).join('')}</div></div></article>`))}` };
};
ACT.lbook = id => { lbook = id; go('learn', null, 'upd'); }; ACT.secs2 = (_, b) => $('.chev', b.closest('.ch')).click();
ACT.lesson = a => go('lesson', a);

/** The parts of a walkthrough. Each appears below the last, so nothing read so far goes away. */
const LPARTS = ['Idea', 'Method', 'Every question', 'Your turn'];
const lwatch = (k, say, h) => `<div class="lwatch ${k}">${ic(k === 'ck' ? 'ok' : 'info')}<p><b>${say}</b> ${h}</p></div>`;
V.lesson = async a => {
  const [id, s] = a.split(':'), sec = +s || 1, d = await api('lesson', { id, sec }), n = d.kinds.length; L = { ...d, at: 0, z: null, k: 0, seen: new Set, right: new Set };
  return { cls: 'lesson', h: `<header class="top"><div><p class="crumb">${btn('nav', 'Learn', 'learn', 'link')}${ic('right')}${btn('chapter', `Level ${d.n}: ${esc(d.ch)}`, id, 'link')}</p><h1>${esc(d.name)}</h1></div></header>
  <div class="lwrap"><nav class="ltopics" aria-label="Topics in this chapter">${d.secs.map((x, i) => `<button data-act="lesson" data-arg="${id}:${i + 1}"${i + 1 === sec ? ' aria-current="step"' : ''}><span class="lno">${x.on ? ic('ok') : i + 1}</span><span>${esc(x.name)}</span></button>`).join('')}</nav>
  <div class="lmain"><ol class="lbar" aria-label="Parts">${LPARTS.map((t, i) => `<li data-i="${i}">${t}</li>`).join('')}</ol>
  <section class="card lpart" data-l="0">${sec === 1 ? `<p class="lhook">${d.hook}</p>` : ''}<h2>The idea</h2><p class="big">${d.idea}</p><h3>Why it works</h3><p class="lwhy">${d.why}</p><h3>In more depth</h3><p class="lwhy">${d.more}</p>${d.notes.length ? `<details class="lfacts" open><summary>Facts to remember for this chapter</summary><ul class="notes">${d.notes.map(x => `<li>${x}</li>`).join('')}</ul></details>` : ''}</section>
  <section class="card lpart" data-l="1" hidden><h2>How to do it</h2><ol class="steps">${d.steps.map(x => `<li><div>${x}</div></li>`).join('')}</ol>${lwatch('', 'Watch out.', d.watch)}${lwatch('ck', 'Check it.', d.check)}</section>
  <section class="card lpart" data-l="1" hidden><h2>Worked example, line by line</h2><p class="big">${d.ask}</p><ol class="llines">${d.lines.map(([a, b]) => `<li><div class="lm">${a}</div><p>${b}</p></li>`).join('')}</ol><h3>Common slips</h3><ul class="lslips">${d.slips.map(x => `<li>${ic('no')}<div>${x}</div></li>`).join('')}</ul><h3>In the exam, and beyond</h3><p class="lwhy">${d.exam}</p></section>
  <div class="lpart2" data-l="2" hidden><section class="card lpart"><h2>${n > 1 ? `The ${n} kinds of question` : 'The kind of question to expect'}</h2>${n > 1 ? `<p class="soft">Between them, these cover what is asked on this topic. Look at each one before you try your own.</p><div class="lkinds" role="tablist">${d.kinds.map((k, i) => `<button role="tab" data-act="lkind" data-arg="${i}"><span class="lno">${i + 1}</span><span>${k.look}</span></button>`).join('')}</div>` : ''}<div id="lk"></div></section>
  <section class="card lpart" id="ex"></section></div>
  <section class="card lpart" data-l="3" hidden id="lq"></section>
  <div class="row lnext">${btn('lnext', 'Next: the method', '', 'go', 'data-enter')}${btn('lturn', 'Go to your turn', '', 'sub', 'hidden')}${d.done ? btn('lall', 'Show everything', '', 'sub') : ''}</div></div></div>`, after() { lmark(); } };
};
function lmark() { for (const x of $$('.lbar li')) { const i = +x.dataset.i; x.className = i < L.at ? 'was' : i === L.at ? 'now' : ''; } }
function lshow(i) { const e = $$(`[data-l="${i}"]`); e.forEach(x => x.hidden = false); return e[0]; }
const lgo = (e, block = 'start') => e.scrollIntoView({ behavior: Scene.still ? 'auto' : 'smooth', block });
/** One kind of question: how to spot it, how to answer it, where the marks go, and an example of it. */
async function lkind(i, lines = 1) {
  const k = L.kinds[i], z = L; if (!k) return; const e = await api('example', { id: L.id, sec: L.sec, tpl: k.tpl }); if (L !== z) return; L.k = i; L.seen.add(i); ex = { id: L.id, sec: L.sec, d: e, n: lines, tpl: k.tpl };
  $$('.lkinds button').forEach((b, j) => { b.setAttribute('aria-selected', j === i); b.classList.toggle('seen', L.seen.has(j)); $('.lno', b).innerHTML = L.seen.has(j) && j !== i ? ic('ok') : j + 1; });
  $('#lk').innerHTML = `${L.kinds.length > 1 ? '' : `<p class="big">${k.look}</p>`}<p class="cap">Usually about ${plural(Math.round(k.m), 'mark')}${k.hard ? ', and one of the harder ones' : ''}</p><h3>How to answer it</h3><ol class="steps">${k.steps.map(x => `<li><div>${x}</div></li>`).join('')}</ol>${lwatch('', 'Where marks are won and lost.', k.watch)}`; drawEx(); lnextSay();
}
/** The next kind not looked at yet, or -1. */
const lleft = () => { for (let j = 1; j <= L.kinds.length; j++) { const i = (L.k + j) % L.kinds.length; if (!L.seen.has(i)) return i; } return -1; };
function lnextSay() { const b = $('.lnext'), n = $('[data-act=lnext]', b); if (!n || L.at > 2) return; const more = L.at === 2 && lleft() >= 0; n.textContent = L.at === 0 ? 'Next: the method' : L.at === 1 ? 'Next: every kind of question' : more ? `Next kind (${L.seen.size + 1} of ${L.kinds.length})` : 'Your turn: try one'; $('[data-act=lturn]', b).hidden = !more; }
const lturn = async () => { L.at = 3; await lask(0); const e = lshow(3); lmark(); $('.lnext').hidden = true; lgo(e); focusFirst(); };
ACT.lnext = once(async () => {
  sfx('tap'); if (L.at === 2) { const i = lleft(); if (i < 0) return lturn(); await lkind(i); lgo($('[data-l="2"]')); return $('[data-act=lnext]').focus({ preventScroll: true }); }
  L.at++; if (L.at === 2) await lkind(0); const e = lshow(L.at); lmark(); lnextSay(); $('[data-act=lnext]').focus({ preventScroll: true }); lgo(e);
});
ACT.lturn = once(lturn); ACT.lkind = once(async i => { await lkind(+i); });
ACT.lall = once(async () => { L.at = 3; await lkind(0, 99); for (const i of [1, 2]) lshow(i); await lask(0); lshow(3); lmark(); $('.lnext').hidden = true; });
/** The questions that end a topic, marked on the spot: one of whichever kind is chosen. */
async function lask(i) { L.q = i; L.z = await api('learnQ', { id: L.id, sec: L.sec, tpl: L.kinds[i]?.tpl || '' }); ldraw(); }
/** The next kind not answered fully right yet, starting after the one just done. */
const lnew = () => { const n = L.kinds.length; for (let j = 1; j <= n; j++) { const i = (L.q + j) % n; if (!L.right.has(i)) return i; } return (L.q + 1) % (n || 1); };
function ldraw() {
  const z = L.z, done = !!z.sol, all = done && z.got >= z.q.m, e = $('#lq'), n = L.kinds.length; if (all) L.right.add(L.q); const left = n - L.right.size;
  e.innerHTML = `<h2>Your turn</h2>${n > 1 ? `<div class="lpick" role="group" aria-label="Kind of question">${L.kinds.map((k, i) => `<button data-act="lpick" data-arg="${i}" aria-pressed="${i === L.q}" class="${L.right.has(i) ? 'ok' : ''}"><span class="lno">${L.right.has(i) ? ic('ok') : i + 1}</span></button>`).join('')}<span class="lwhat">${L.kinds[L.q].look}</span></div>` : ''}${qHTML(z.q, { ro: done, after: done ? (p, k) => marked(z.sol[k], k, 'tickQ') : null })}${z.hint ? `<div class="hint"><b>Hint.</b> ${z.hint}</div>` : ''}${done ? yours(z.wkh, z.ink, z.wk) : working(0, z.wk, z.ink)}<div class="row">${done ? (all && left && n > 1 ? btn('lretry', 'Try the next kind', '', 'go', 'data-enter') : '') + btn('ldone', all ? 'Finish this topic' : 'Finish anyway', '', all && (!left || n < 2) ? 'go' : '', all && (!left || n < 2) ? 'data-enter' : '') + (all && left && n > 1 ? '' : btn('lretry', all ? 'Another question' : 'Try one like it', '', all ? '' : 'go', all ? '' : 'data-enter')) : btn('lcheck', 'Check', '', 'go', 'data-enter') + btn('lhint', 'Hint', '', '', z.hint ? 'hidden' : '') + btn('ldone', 'Skip the question', '', 'sub')}</div>${done && !all ? '<p class="soft">Read the solution above against the method, then try a fresh one.</p>' : ''}`;
  mount(e); save = null; if (!done) startWorking(); else { $('[data-enter]', e).focus({ preventScroll: true }); autoMark(z.sol.map((s, k) => [0, s, k])); }
}
ACT.lcheck = once(async () => { const z = await sendQuiz(); if (!z.sol) return focusFirst(); L.z = z; const k = z.sol.filter(s => s.word).map(s => s.k), ok = k.every(x => x === 'good'); if (k.length) sfx(ok ? 'right' : k.some(x => x !== 'bad') ? 'part' : 'wrong'); ldraw(); });
ACT.lhint = async () => { const a = typed(), w = $('[data-wk]').value; const z = await api('hint'); z.wk = w; z.q.parts.forEach((p, k) => p.v = a[k] || ''); L.z = z; ldraw(); focusFirst(); };
const lfresh = async i => { await api('quizEnd', {}); await lask(i); lgo($('#lq')); focusFirst(); };
ACT.lretry = once(() => lfresh(L.right.has(L.q) ? lnew() : L.q)); ACT.lpick = once(i => lfresh(+i));
ACT.ldone = once(async () => {
  const r = await api('learnDone', { id: L.id, sec: L.sec }), n = r.next || r.after; if (r.whole) burst(); else if (r.first) sfx('finish'); const e = $('#lq'), t = $$('.ltopics .lno')[L.sec - 1]; t.innerHTML = ic('ok'); L.at = 4; lmark();
  const fin = document.createElement('section'); fin.className = 'card lfin'; fin.innerHTML = `<span class="seal big">${ic('ok')}</span><div><h2>${r.next ? 'Topic learned' : 'Every topic in this chapter learned'}</h2><p>${r.first ? `+${r.xp} XP. ` : ''}${r.next ? `Next is ${esc(n.name)}.` : 'Practise it while it is fresh, then take the challenge to beat the level.'}</p><div class="row">${r.next ? btn('lesson', 'Next topic', `${n.id}:${n.sec}`, 'go', 'data-enter') + btn('practice', 'Practise this one', `${L.id}:${L.sec}`) : btn('practice', 'Practise the chapter', L.id + ':0', 'go', 'data-enter') + btn('challenge', 'Take the challenge', L.id) + (n ? btn('lesson', `Learn next: ${esc(n.name)}`, `${n.id}:${n.sec}`) : '')}</div></div>`;
  $('.row', e)?.remove(); e.after(fin); fin.scrollIntoView({ behavior: Scene.still ? 'auto' : 'smooth', block: 'nearest' }); $('[data-enter]', fin).focus({ preventScroll: true });
});
