// Real past papers. Pearson keeps the papers; this lists them, times them beside the student's own copy and works out the grade.
'use strict';
let sitting = null, plv = null, pages = null;
ACT.pearson = async u => { if (shell.win?.web) open(u, '_blank', 'noopener'); else await api('pearson', { url: u }); };
const outs = l => l.map(x => btn('pearson', `${esc(x.name)}${ic('out')}`, x.url)).join('');
D.out ??= 'M8 4H4v12h12v-4M11 3.500h5.500V9M16.500 3.500L9 11';
V.past = async () => {
  const d = await api('past'), lvs = [...new Set(d.list.map(s => s.lv))]; if (!lvs.includes(plv)) plv = lvs[0]; const l = d.list.filter(s => s.lv === plv);
  return { h: `<header class="top"><div><p class="crumb">${btn('nav', 'Mock exams', 'mocks', 'link')}</p><h1>Past papers</h1><p class="soft">Every ${ED.fm ? 'Further Maths' : 'Maths'} paper Edexcel has set on this course. ${plural(d.n, 'paper')} done.</p></div></header>
  ${d.now ? `<section class="card"><h2>On your desk</h2><div class="lrow"><div><b>${esc(d.now.name)}</b><br><span class="soft">${mm(Math.max(0, d.now.left))} left</span></div><div class="row">${btn('sit', 'Carry on', d.now.k, 'go')}${btn('unsit', 'Put it away', '', 'sub')}</div></div></section>` : ''}
  <section class="card pphow"><ol class="steps"><li><div>Open the paper at Pearson and download it. Its mark scheme is on the same page.</div></li><li><div>Press <b>Sit it</b>. The clock starts when you do, and you can show your copy beside it.</div></li><li><div>Mark it with the mark scheme, then type your total. The grade uses that year’s own boundaries.</div></li></ol><p class="cap">The papers belong to Pearson, so they are not inside this app.</p></section>
  ${lvs.length > 1 ? `<div class="tabs" role="tablist">${lvs.map(v => `<button role="tab" data-act="plv" data-arg="${v}" aria-selected="${v === plv}">${v === 'AS' ? 'AS' : 'A level'}</button>`).join('')}</div>` : ''}
  ${stag('div', 'pps', l.map(s => `<section class="card pp"><header><h2>${s.name}</h2>${s.grade ? `<span class="ppg">Grade <b>${s.grade}</b>, ${s.sum}/${s.max}</span>` : s.done ? `<span class="soft">${s.done} of ${s.of} done</span>` : ''}</header>${s.locked ? '<p class="cap">Pearson keeps its newest papers for teachers for about nine months, so these may still be locked.</p>' : ''}
  ${s.papers.map(p => `<div class="ppr"><div class="ppn"><b>${esc(p.name)}</b><span class="soft">${esc(p.code)}, ${p.marks} marks, ${p.mins} minutes</span></div>${p.best === null ? '' : `<span class="ppb"><b>${p.best}/${p.marks}</b> ${p.grade}</span>`}<div class="row">${outs(p.links)}${btn('sit', p.runs ? 'Sit it again' : 'Sit it', p.k, 'go')}${btn('markit', 'Type a mark', p.k, 'sub')}</div></div>`).join('')}
  <details><summary>${s.known ? 'Grade boundaries that year' : 'Grade boundaries'}</summary><p class="num ppbs">${s.bounds.map(b => `<span><b>${b.g}</b> ${b.m}</span>`).join('')}<span class="soft">out of ${s.lv === 'AS' ? 160 : 300}</span></p>${s.known ? '' : '<p class="cap">We could not find this year’s boundaries, so June 2026’s are used.</p>'}</details></section>`))}` };
};
ACT.plv = v => { plv = v; go('past', null, 'upd'); }; ACT.sit = k => go('sit', k); ACT.markit = k => askMark(k);
ACT.unsit = async () => { if (await ask('Put this paper away?', 'Its clock will be cleared. Nothing you have marked is lost.', 'Put it away')) { await api('pastDrop'); go('past', null, 'upd'); } };

/** The clock, with the student's own copy of the paper beside it. */
V.sit = async k => {
  const p = sitting = await api('pastSit', { k }); p.t = performance.now(); p.run = false; if (pages && pages.k !== k) { URL.revokeObjectURL(pages.u); pages = null; } // a copy belongs to one paper
  return { cls: 'wide sit', h: `<header class="pbar"><b class="t">${esc(p.series)}, ${esc(p.name)}</b><span class="sp"></span><span class="clock" id="clock" role="timer">${mm(p.left)}</span>${btn('psgo', p.left < p.whole ? 'Carry on' : 'Start the clock', '', 'go')}${btn('psopen', 'Show my copy')}${btn('pshand', 'Finish and mark', '', p.left < p.whole ? '' : 'sub')}${btn('psleave', 'Leave')}</header>
  <div class="sitb">${pages ? '' : `<div class="card sitc"><h1>${esc(p.name)}</h1><p class="big">${p.marks} marks in ${Math.round(p.whole / 60)} minutes${p.extra ? ', with 25% extra time' : ''}.</p><p>Work on paper, as you will on the day. Black pen, formula booklet beside you, phone in another room.</p><p>If you have the PDF on this device, press <b>Show my copy</b> and it opens here beside the clock. It stays on your device.</p><div class="row">${outs(p.links)}${btn('psopen', 'Show my copy')}</div></div>`}</div>`, after() { if (pages) showPages(); timers.push(setInterval(ptick, 500)); } };
};
const pleft = () => sitting.run ? sitting.left - (performance.now() - sitting.t) / 1000 : sitting.left;
function hold(on) { const p = sitting; p.left = pleft(); p.t = performance.now(); p.run = on; return api('pastTick', { left: p.left, on }); }
let psaid = 0;
function ptick() {
  if (!sitting || view !== 'sit') return; const l = pleft(), c = $('#clock'); if (!c) return; c.textContent = l >= 0 ? mm(l) : '+' + mm(-l); c.classList.toggle('low', l < 600); if (!sitting.run) return; if (performance.now() - sitting.t > 5000) hold(true);
  if (l < 600 && !sitting.warned && l > 0) { sitting.warned = true; toast('Ten minutes left.'); } if (l <= 0 && !sitting.over) { sitting.over = true; sfx('time'); toast('Time is up.', '', 'Pens down. Anything after this would not count.'); }
}
ACT.psgo = async (_, b) => { const on = !sitting.run; await hold(on); b.textContent = on ? 'Pause' : 'Carry on'; b.classList.toggle('go', !on); if (on) sfx('start'); };
ACT.psleave = async () => { await hold(false); go('past'); };
ACT.psopen = async () => { const [f] = await chooseFile('application/pdf,image/*'); if (!f) return; if (pages) URL.revokeObjectURL(pages.u); pages = { k: sitting.k, u: URL.createObjectURL(f), pdf: f.type === 'application/pdf' }; showPages(); };
function showPages() { $('.sitb').innerHTML = pages.pdf ? `<iframe class="sitp" src="${pages.u}" title="Your copy of the paper"></iframe>` : `<div class="sitp"><img src="${pages.u}" alt="Your copy of the paper"></div>`; }
ACT.pshand = async () => { await hold(false); const b = $('[data-act=psgo]'); b.textContent = 'Carry on'; b.classList.add('go'); askMark(sitting.k, sitting); };

/** Ask for the total from the mark scheme. */
async function askMark(k, p) {
  p ||= (await api('past')).list.flatMap(s => s.papers.map(x => ({ ...x, series: s.name }))).find(x => x.k === k); const m = document.createElement('div'); m.id = 'modal';
  m.innerHTML = `<form class="dlg" role="dialog" aria-modal="true" aria-labelledby="ppq"><div><h2 id="ppq">How many marks?</h2><p>${esc(p.series)}, ${esc(p.name)}. Mark it with Pearson’s mark scheme, as strictly as an examiner would.</p><p class="ppin"><input inputmode="numeric" maxlength="3" autocomplete="off" aria-label="Marks"> <span>out of ${p.marks}</span></p><p class="bad" role="alert"></p>${p.links ? `<div class="row">${outs(p.links)}</div>` : ''}</div><div><button type="button" data-no>Not yet</button><button class="go">Save the mark</button></div></form>`; document.body.append(m); const f = $('input', m); f.focus(); const shut = () => { m.remove(); removeEventListener('keydown', esc1, true); }, esc1 = e => { if (e.key === 'Escape') { e.stopPropagation(); shut(); } }; addEventListener('keydown', esc1, true); $('[data-no]', m).onclick = shut;
  $('form', m).onsubmit = async e => { e.preventDefault(); if (!/^\d+$/.test(f.value.trim())) { $('.bad', m).textContent = `Type a whole number from 0 to ${p.marks}.`; return f.focus(); } try { const r = await api('pastMark', { k, got: +f.value }); shut(); pages = null; sitting = null; go('marked', r, 'next'); } catch (x) { $('.bad', m).textContent = x.message || x; f.focus(); } };
}
V.marked = async r => ({ cls: 'thin', h: `<section class="card score"><div class="grade"><span class="cap">Grade</span><b>${r.grade}</b></div><div><h1>${r.got} out of ${r.of}</h1><p class="big">${esc(r.name)}, ${r.pc}%. ${r.up}</p><div class="scale" style="--m:${100 * r.got / r.of}" aria-hidden="true"><i class="fill"></i>${r.bounds.map(b => `<span style="left:${b.pc}%" class="${b.g === r.grade ? 'on' : ''}">${b.g}</span>`).join('')}<i class="me2"></i></div>${r.xp ? `<p class="gain">+${r.xp} XP</p>` : ''}<p class="cap">${r.known ? `Worked out from the ${esc(r.series)} boundaries for the whole qualification, shared evenly across its papers.` : 'That year’s boundaries could not be found, so June 2026’s were used.'}${r.secs ? ` Time used: ${mm(r.secs)}.` : ''}</p><div class="row">${btn('past', 'Back to past papers', '', 'go')}${btn('mode', 'Practise your weak topics', 'clinic')}</div></div></section>`, after() { if (r.grade.startsWith('A')) { sfx('finish'); burst(); } else sfx('part'); } });
ACT.past = () => go('past');
