// Which of the two apps this is. Asymptote is A-level Maths; Cartesian is A-level Further Maths. Loaded first.
'use strict';
const ED = document.documentElement.dataset.ed === 'cartesian'
  ? { id: 'cartesian', fm: true, name: 'Cartesian', other: 'Asymptote', tag: 'Further Maths, from Asymptote', theme: 'cartesian', subject: 'Further Maths', about: 'Edexcel AS and A-level Further Maths: Core Pure and every option, chapter by chapter, with mock exams as long as the real ones.', AS: 'AS (8FM0)', A2: 'Full A-level (9FM0)' }
  : { id: 'asymptote', fm: false, name: 'Asymptote', other: 'Cartesian', tag: '', theme: 'paper', subject: 'Maths', about: 'Edexcel AS and A-level Maths, chapter by chapter, with mock exams as long as the real ones.', AS: 'AS (8MA0)', A2: 'Full A-level (9MA0)' };
if (ED.fm) document.getElementById('lim').textContent = '(10, 10)'; // where its opening starts
// what every other script may use while it loads
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
/** One at a time: a second press while the first is still working is ignored. */
let busy = false; const once = f => async (...a) => { if (busy) return; busy = true; try { await f(...a); } finally { busy = false; } };
