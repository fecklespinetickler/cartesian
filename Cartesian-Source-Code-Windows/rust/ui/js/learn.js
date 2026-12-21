// Learning: what there is to learn, and one topic at a time. Idea, method, example, then a question.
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

/** The four parts of a walkthrough. Each appears below the last, so nothing read so far goes away. */
const LPARTS = ['Idea', 'Method', 'Example', 'Your turn'];
V.lesson = async a => {
  const [id, s] = a.split(':'), sec = +s || 1, [d, e] = await Promise.all([api('lesson', { id, sec }), api('example', { id, sec })]); L = { ...d, at: 0, z: null }; ex = { id, sec, d: e, n: 0 };
  return { cls: 'lesson', h: `<header class="top"><div><p class="crumb">${btn('nav', 'Learn', 'learn', 'link')}${ic('right')}${btn('chapter', `Level ${d.n}: ${esc(d.ch)}`, id, 'link')}</p><h1>${esc(d.name)}</h1></div></header>
  <div class="lwrap"><nav class="ltopics" aria-label="Topics in this chapter">${d.secs.map((x, i) => `<button data-act="lesson" data-arg="${id}:${i + 1}"${i + 1 === sec ? ' aria-current="step"' : ''}><span class="lno">${x.on ? ic('ok') : i + 1}</span><span>${esc(x.name)}</span></button>`).join('')}</nav>
  <div class="lmain"><ol class="lbar" aria-label="Parts">${LPARTS.map((t, i) => `<li data-i="${i}">${t}</li>`).join('')}</ol>
  <section class="card lpart" data-l="0">${sec === 1 ? `<p class="lhook">${d.hook}</p>` : ''}<h2>The idea</h2><p class="big">${d.idea}</p></section>
  <section class="card lpart" data-l="1" hidden><h2>How to do it</h2><ol class="steps">${d.steps.map(x => `<li><div>${x}</div></li>`).join('')}</ol><div class="lwatch">${ic('info')}<p><b>Watch out.</b> ${d.watch}</p></div></section>
  <section class="card lpart" data-l="2" hidden id="ex"></section>
  <section class="card lpart" data-l="3" hidden id="lq"></section>
  <div class="row lnext">${btn('lnext', 'Next: the method', '', 'go', 'data-enter')}${d.done ? btn('lall', 'Show everything', '', 'sub') : ''}</div></div></div>`, after() { lmark(); } };
};
function lmark() { for (const x of $$('.lbar li')) { const i = +x.dataset.i; x.className = i < L.at ? 'was' : i === L.at ? 'now' : ''; } }
function lshow(i) { const e = $(`[data-l="${i}"]`); e.hidden = false; return e; }
const LSAY = ['Next: the method', 'Next: an example', 'Your turn: try one'];
ACT.lnext = once(async () => {
  L.at++; if (L.at === 2) { ex.n = 1; drawEx(); } if (L.at === 3) await lask(); const e = lshow(L.at); lmark(); const b = $('.lnext'); if (L.at < 3) { $('[data-act=lnext]', b).textContent = LSAY[L.at]; $('[data-act=lnext]', b).focus({ preventScroll: true }); } else b.hidden = true;
  e.scrollIntoView({ behavior: Scene.still ? 'auto' : 'smooth', block: 'start' }); if (L.at === 3) focusFirst(); sfx('tap');
});
ACT.lall = once(async () => { ex.n = 99; drawEx(); for (const i of [1, 2]) lshow(i); L.at = 3; await lask(); lshow(3); lmark(); $('.lnext').hidden = true; });
/** The question that ends a topic, marked on the spot. */
async function lask(not = '') { L.z = await api('learnQ', { id: L.id, sec: L.sec, not }); ldraw(); }
function ldraw() {
  const z = L.z, done = !!z.sol, all = done && z.got >= z.q.m, e = $('#lq');
  e.innerHTML = `<h2>Your turn</h2>${qHTML(z.q, { ro: done, after: done ? (p, k) => marked(z.sol[k], k, 'tickQ') : null })}${z.hint ? `<div class="hint"><b>Hint.</b> ${z.hint}</div>` : ''}${done ? yours(z.wkh, z.ink, z.wk) : working(0, z.wk, z.ink)}<div class="row">${done ? btn('ldone', all ? 'Finish this topic' : 'Finish anyway', '', all ? 'go' : '', all ? 'data-enter' : '') + btn('lretry', 'Try another', '', all ? '' : 'go', all ? '' : 'data-enter') : btn('lcheck', 'Check', '', 'go', 'data-enter') + btn('lhint', 'Hint', '', '', z.hint ? 'hidden' : '') + btn('ldone', 'Skip the question', '', 'sub')}</div>${done && !all ? '<p class="soft">Read the solution above against the method, then try a fresh one.</p>' : ''}`;
  mount(e); save = null; if (!done) startWorking(); else { $('[data-enter]', e).focus({ preventScroll: true }); autoMark(z.sol.map((s, k) => [0, s, k])); }
}
ACT.lcheck = once(async () => { const z = await sendQuiz(); if (!z.sol) return focusFirst(); L.z = z; const k = z.sol.filter(s => s.word).map(s => s.k), ok = k.every(x => x === 'good'); if (k.length) sfx(ok ? 'right' : k.some(x => x !== 'bad') ? 'part' : 'wrong'); ldraw(); });
ACT.lhint = async () => { const a = typed(), w = $('[data-wk]').value; const z = await api('hint'); z.wk = w; z.q.parts.forEach((p, k) => p.v = a[k] || ''); L.z = z; ldraw(); focusFirst(); };
ACT.lretry = once(async () => { const not = L.z.q.tpl; await api('quizEnd', {}); await lask(not); $('#lq').scrollIntoView({ behavior: Scene.still ? 'auto' : 'smooth', block: 'start' }); focusFirst(); });
ACT.ldone = once(async () => {
  const r = await api('learnDone', { id: L.id, sec: L.sec }), n = r.next || r.after; if (r.whole) burst(); else if (r.first) sfx('finish'); const e = $('#lq'), t = $$('.ltopics .lno')[L.sec - 1]; t.innerHTML = ic('ok'); L.at = 4; lmark();
  const fin = document.createElement('section'); fin.className = 'card lfin'; fin.innerHTML = `<span class="seal big">${ic('ok')}</span><div><h2>${r.next ? 'Topic learned' : 'Every topic in this chapter learned'}</h2><p>${r.first ? `+${r.xp} XP. ` : ''}${r.next ? `Next is ${esc(n.name)}.` : 'Practise it while it is fresh, then take the challenge to beat the level.'}</p><div class="row">${r.next ? btn('lesson', 'Next topic', `${n.id}:${n.sec}`, 'go', 'data-enter') + btn('practice', 'Practise this one', `${L.id}:${L.sec}`) : btn('practice', 'Practise the chapter', L.id + ':0', 'go', 'data-enter') + btn('challenge', 'Take the challenge', L.id) + (n ? btn('lesson', `Learn next: ${esc(n.name)}`, `${n.id}:${n.sec}`) : '')}</div></div>`;
  $('.row', e)?.remove(); e.after(fin); fin.scrollIntoView({ behavior: Scene.still ? 'auto' : 'smooth', block: 'nearest' }); $('[data-enter]', fin).focus({ preventScroll: true });
});
