// The frame every screen sits in: asking Rust for things, icons and small pieces, moving between screens, and keys.
'use strict';
const TOKEN = new URLSearchParams(location.search).get('t') || '';
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];

const wait = ms => new Promise(r => setTimeout(r, ms)), plural = (n, w) => `${n} ${w}${n === 1 ? '' : 's'}`;
let shell = {}, view = '', arg = null, seq = 0, timers = [];

async function api(name, body = {}) {
  let r; try { r = window.ENGINE ? await ENGINE(name, body) : await (await fetch('/api/' + name, { method: 'POST', headers: { 'X-Token': TOKEN, 'Content-Type': 'application/json' }, body: JSON.stringify(body) })).json(); } catch (e) { toast(ED.name + ' is not responding. Close it and open it again.', 'bad'); throw e; }
  if (r.shell) { shell = r.shell; dress(); Cloud.soon(); if (shell.unsaved) later('saved', checkSaved, 1000); } for (const t of r.toasts || []) toast(t.msg, t.kind, t.sub);
  if (r.error) { toast(r.error, 'bad'); throw new Error(r.error); } return r.d;
}
/** Work that can wait a moment, such as saving what is being typed. Sent early if the screen changes. */
const waiting = new Map();
function later(key, fn, ms = 250) { clearTimeout(waiting.get(key)?.t); waiting.set(key, { fn, t: setTimeout(() => { waiting.delete(key); fn(); }, ms) }); }
async function settle() { const w = [...waiting.values()]; waiting.clear(); await Promise.all(w.map(x => { clearTimeout(x.t); return x.fn(); })); }

// ---------------------------------------------------------------- pieces
const D = { sun: 'M10 6.500a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7M10 2v1.500M10 16.500V18M2 10h1.500M16.500 10H18M4.300 4.300l1.100 1.100M14.600 14.600l1.100 1.100M4.300 15.700l1.100-1.100M14.600 5.400l1.100-1.100', moon: 'M16.500 12A7 7 0 1 1 8 3.500a5.500 5.500 0 0 0 8.500 8.500M14 3v3M12.500 4.500h3', shape: 'M3 10.500h7v7H3zM13.500 7.500a4 4 0 1 0 0-.01M8 3L4.500 8h7z', skull: 'M10 2.500a6.500 6.500 0 0 0-4 11.600V17h8v-2.900a6.500 6.500 0 0 0-4-11.600M7.500 9v.01M12.500 9v.01M8.700 17v-2M11.300 17v-2M10 11.500l-.7 1h1.400z', learn: 'M10 5.500C8.500 4 6 3.500 2.500 3.800V15c3.500-.3 6 .2 7.500 1.700C11.500 15.200 14 14.700 17.500 15V3.800C14 3.500 11.500 4 10 5.500M10 5.500v11.200', course: 'M5 3h9.5v14H6a1.5 1.5 0 0 1-1.5-1.5V4.5A1.5 1.5 0 0 1 6 3M4.5 15.5A1.5 1.5 0 0 1 6 14h8.5M7.5 6.5h4', mocks: 'M3 5l1.3 1.3L6.5 4M3 10l1.3 1.3L6.5 9M3 15l1.3 1.3L6.5 14M9.5 5H17M9.5 10H17M9.5 15H17', play: 'M6.5 5.5h7a4.5 4.5 0 0 1 0 9h-7a4.5 4.5 0 0 1 0-9M6.7 8.3v3.4M5 10h3.4M12.5 11.2v.01M14.5 8.8v.01', calc: 'M5.5 2.5h9a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1v-13a1 1 0 0 1 1-1M7 5h6v2.5H7zM7.3 10.5v.01M10 10.5v.01M12.7 10.5v.01M7.3 14v.01M10 14v.01M12.7 14v.01', progress: 'M3 3v14h14.5M3 12l4-4.5 3.5 3L17 6v11', rewards: 'M6 3h8v5a4 4 0 0 1-8 0zM6 4.500H3.500V6A2.500 2.500 0 0 0 6 8.500M14 4.500h2.500V6A2.500 2.500 0 0 1 14 8.500M10 12v3M6.500 17.500c0-1.600 1.500-2.500 3.500-2.500s3.500.9 3.500 2.500z', settings: 'M3 6h7M14 6h3M3 14h3M10 14h7M12 4a2 2 0 1 0 0 4 2 2 0 0 0 0-4M8 12a2 2 0 1 0 0 4 2 2 0 0 0 0-4', down: 'M4 7l6 6 6-6', right: 'M7 4l6 6-6 6', ok: 'M3.5 10.5l4 4 9-9', no: 'M4.5 4.5l11 11M15.5 4.5l-11 11', part: 'M4 10h12', info: 'M10 2.5a7.5 7.5 0 1 0 0 15 7.500 7.500 0 0 0 0-15M10 9v5M10 6.300v.01', lock: 'M5 8.5h10v8H5zM7 8.5V6a3 3 0 0 1 6 0v2.5', star: 'M10 2.800l2.200 4.600 5 .7-3.600 3.500.9 5L10 14.200l-4.500 2.400.9-5L2.800 8.100l5-.7z', back: 'M16 10H4M9 5l-5 5 5 5', fwd: 'M4 10h12M11 5l5 5-5 5', del: 'M7 4.500h10v11H7L2.500 10zM10 8l4 4M14 8l-4 4', note: 'M7.500 15V4.500l8-1.500v10M7.500 15a2 2 0 1 1-4 0 2 2 0 0 1 4 0M15.500 13a2 2 0 1 1-4 0 2 2 0 0 1 4 0', mute: 'M7.500 15V9M7.500 5.500v-1l8-1.500v10M7.500 15a2 2 0 1 1-4 0 2 2 0 0 1 4 0M3 3l14 14', focus: 'M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4M10 8.500a1.500 1.500 0 1 0 0 3 1.500 1.500 0 0 0 0-3', flame: 'M10 2.500c.5 3 4.500 4.500 4.500 9a4.500 4.500 0 0 1-9 0c0-2 1-3 1.800-4 .3 1.300 1 1.800 1.700 2 .2-2.500-.5-4.500 1-7z', quest: 'M4 17.500V3l11 3.500L4 10.500', plus: 'M10 4v12M4 10h12', undo: 'M7.500 4.500L4 8l3.500 3.500M4 8h7.500a4 4 0 0 1 0 8H8', redo: 'M12.500 4.500L16 8l-3.500 3.500M16 8H8.500a4 4 0 0 0 0 8H12', folder: 'M3 5.500h5l1.500 2H17v8H3z', chevL: 'M12.500 4.500L7 10l5.500 5.500M16 4.500v11', chevR: 'M7.500 4.500L13 10l-5.500 5.500M4 4.500v11', keys: 'M2.500 5h15v10h-15zM5.500 8v.01M8.500 8v.01M11.500 8v.01M14.500 8v.01M6.500 12h7', gear: 'M10 7.200a2.800 2.800 0 1 0 0 5.600 2.800 2.800 0 0 0 0-5.600M10 2.500v2M10 15.500v2M2.500 10h2M15.500 10h2M4.700 4.700l1.400 1.400M13.900 13.900l1.400 1.400M4.700 15.300l1.400-1.400M13.900 6.100l1.400-1.400', home: 'M3 10l7-6.500L17 10M5 8.500V16.500h10V8.500', dots: 'M5 10v.01M10 10v.01M15 10v.01', text: 'M4 5h12M4 9h12M4 13h7', play2: 'M7 4.500l8.500 5.500L7 15.500z', pause: 'M7 5v10M13 5v10', spots: 'M5 14a1 1 0 1 0 0 .01M10 8a1 1 0 1 0 0 .01M15 11a1 1 0 1 0 0 .01', area: 'M3 15c3-9 6-9 8-5s4 3 6-3v8zM6 14l3-4M10 14.500l2-2.500', wave: 'M2.500 10c2.500-8 5-8 7.500 0s5 8 7.500 0', copy: 'M7 7h9.500v9.500H7zM4 13H3.500V3.500H13V4', image: 'M3 4h14v12H3zM3 13l4-4 4 4 2.500-2.500L17 14M13 7.500v.01', pen: 'M4 16l1-4L13.500 3.500l3 3L8 15zM11.500 5.500l3 3', marker: 'M6 11l6.500-7 4 3.500L10 14.500H7.500zM6 11l1.500 3.500M3 17.500h14', rubber: 'M8 16l-4.500-4.500L11 4l5.500 5.500L10 16zM7 8l5.500 5.500M8 16h9', bin: 'M4 6h12M8 6V4h4v2M5.500 6l.8 10.500h7.400L14.500 6M8.500 9v4.500M11.500 9v4.500', pad: 'M5 3.500h10v13H5zM3.500 6.500h3M3.500 10h3M3.500 13.500h3M9 7h3.500M9 10h3.500', level: 'M3 16C4 8 8 4.500 17 4M3 2.500h14', friends: 'M7.500 9.500a2.800 2.800 0 1 0 0-5.600 2.800 2.800 0 0 0 0 5.600M2.500 16.500c0-3 2.200-4.800 5-4.800s5 1.800 5 4.800M12.700 9.400a2.500 2.500 0 1 0-.6-4.900M14 11.900c2.100.4 3.500 2 3.500 4.600', bolt: 'M11 2.500L4.500 11.500H9.500L9 17.500L15.500 8.500H10.500z', heart: 'M10 16.500C4 12.500 2.500 9.800 2.500 7.300A3.700 3.700 0 0 1 10 6a3.700 3.700 0 0 1 7.500 1.300c0 2.500-1.500 5.200-7.500 9.200z', chat: 'M3 4h14v9.500H9.500L6 16.500v-3H3zM6.500 7.500h7M6.500 10h4.500', seal: 'M10 2l2 1.500 2.500-.1.700 2.400 2 1.500-.9 2.300.9 2.300-2 1.500-.7 2.400-2.500-.1-2 1.500-2-1.500-2.500.1-.7-2.400-2-1.500.9-2.300-.9-2.300 2-1.500.7-2.400 2.500.1zM7 9.700l2.100 2.100 4.100-4.200' };
const ic = k => `<span class="ic" aria-hidden="true"><svg viewBox="0 0 20 20"><path d="${D[k]}"/></svg></span>`;
const btn = (act, text, a = '', cls = '', more = '') => `<button class="${cls}" data-act="${act}" data-arg="${esc(a)}" ${more}>${text}</button>`;
const bar = m => `<span class="bar"><i style="--m:${100 * (m || 0)}"></i></span>`;
const pc = m => `${Math.round(100 * m)}%`;
/** Progress drawn as a curve that closes in on its asymptote. */
const curve = (m, big) => big ? `<svg class="mc" viewBox="0 0 200 60" preserveAspectRatio="none" aria-hidden="true"><path class="asy" d="M0 5H200" vector-effect="non-scaling-stroke"/><path class="bg" pathLength="100" vector-effect="non-scaling-stroke" d="M2 57C14 22 50 9 198 7"/><path class="fg" pathLength="100" style="--m:${100 * (m || 0)}" d="M2 57C14 22 50 9 198 7"/></svg>` : `<svg class="mc" viewBox="0 0 64 20" aria-hidden="true"><path class="asy" d="M0 2H64"/><path class="bg" pathLength="100" d="M2 18C6 8 16 5 62 4"/>${m ? `<path class="fg" pathLength="100" style="--m:${100 * m}" d="M2 18C6 8 16 5 62 4"/>` : ''}</svg>`;
const stars = n => `<span class="stars" role="img" aria-label="${n || 0} of 3 stars">${'★'.repeat(n || 0)}<i>${'★'.repeat(3 - (n || 0))}</i></span>`;
/** The badge for full mastery. */
const sealed = (on, t = 'Completed') => on ? `<span class="seal">${ic('seal')}${t}</span>` : '';
const seg = (name, opts, cur, off) => `<div class="seg" role="radiogroup">${opts.map(o => `<label><input type="radio" name="${name}" value="${esc(o[0])}" data-chg="${name}"${o[0] === cur ? ' checked' : ''}${off ? ' disabled' : ''}><span>${o[1]}</span></label>`).join('')}</div>`;
const stag = (tag, cls, list) => `<${tag} class="stag ${cls}">${list.map((h, i) => h.replace(/^<(\w+)/, `<$1 style="--i:${i}"`)).join('')}</${tag}>`;
/** Messages at the bottom. Prizes queue up, so none is lost when several arrive at once. */
const queue = []; const PRIZE = { ach: 'rewards', quest: 'quest', level: 'level', gift: 'heart', full: 'seal' };
function toast(msg, kind = '', sub = '') { queue.push({ msg, kind, sub }); nextToast(); }
function nextToast() {
  const b = $('#toasts'); if (!queue.length || b.children.length > 1 || document.body.classList.contains('opening')) return; const { msg, kind, sub } = queue.shift(), e = document.createElement('div'); e.className = 'toast ' + kind; e.innerHTML = ic(PRIZE[kind] || (kind === 'bad' ? 'info' : 'ok')) + `<span>${PRIZE[kind] ? `<b>${esc(msg)}</b>` : esc(msg)}${sub ? `<small>${esc(sub)}</small>` : ''}</span>`; b.append(e);
  if (PRIZE[kind]) { sfx(kind); const r = e.getBoundingClientRect(); burst(r.left + 40, r.top + 10, kind === 'full' ? 90 : kind === 'level' ? 60 : 20); } setTimeout(() => { e.classList.add('bye'); setTimeout(() => { e.remove(); nextToast(); }, 200); }, PRIZE[kind] ? 4200 : 5200); if (queue.length) setTimeout(nextToast, 500);
}
/** The small "Saved" in the corner, which stays and turns red if saving stops working. */
async function checkSaved() { const s = await api('saved'), e = $('#saved'); if (s.busy && s.ok) return later('saved', checkSaved, 600); e.className = s.ok ? 'on' : 'bad'; e.innerHTML = s.ok ? ic('ok') + 'Saved' : ic('info') + 'Not saved yet'; if (s.ok) later('savedOff', () => e.classList.remove('on'), 1600); else later('saved', checkSaved, 3000); }
const ring = (d = 54) => `<span class="ring" style="--d:${d}px;--m:${Math.max(0.5, 100 * shell.xp / shell.of)}"><svg viewBox="0 0 36 36" aria-hidden="true"><circle cx="18" cy="18" r="15.9155"/><circle cx="18" cy="18" r="15.9155"/></svg><b>${shell.sym}</b></span>`;
const me64 = (d = 54) => `<span class="ring me1" style="--d:${d}px;--m:${Math.max(0.5, 100 * shell.xp / shell.of)}"><svg viewBox="0 0 36 36" aria-hidden="true"><circle cx="18" cy="18" r="15.9155"/><circle cx="18" cy="18" r="15.9155"/></svg>${face(shell.pfp, Math.round(d * .76))}<b>${shell.sym}</b></span>`;
function ask(title, text, yes, danger, no = 'Cancel') {
  return new Promise(done => {
    const m = $('#modal'), was = document.activeElement; m.innerHTML = `<div class="dlg" role="alertdialog" aria-modal="true" aria-labelledby="dt"><div><h2 id="dt">${title}</h2><p>${text}</p></div><div><button class="${danger ? '' : 'go'}" data-y>${yes}</button><button data-n>${no}</button></div></div>`; m.hidden = false;
    const end = v => { Motion.fade(m); m.hidden = true; m.onkeydown = null; was?.focus?.(); done(v); }; $('[data-y]', m).onclick = () => end(true); $('[data-n]', m).onclick = () => end(false); $(danger ? '[data-n]' : '[data-y]', m).focus();
    m.onkeydown = e => { e.stopPropagation(); if (e.key === 'Escape') end(false); if (e.key === 'Tab') { e.preventDefault(); $(document.activeElement.matches('[data-y]') ? '[data-n]' : '[data-y]', m).focus(); } };
  });
}

// ---------------------------------------------------------------- the app's own icon, in the colours of the theme
const LOGO = ED.fm ? '<svg class="lgo" viewBox="0 0 64 64" aria-hidden="true"><rect width="64" height="64" rx="13"/><path class="a" d="M8 47H56M18 8V56" stroke-width="2.4"/><path d="M10 53C22 53 25 14 35 14S44 37 56 30" stroke-width="5.4"/></svg>'
  : '<svg class="lgo" viewBox="0 0 48 48" aria-hidden="true"><rect width="48" height="48" rx="10"/><path class="a" d="M6 11.5H42" stroke-width="2" stroke-dasharray="5 3" style="stroke-linecap:butt"/><path d="M8 40C13 22 22 16 41 14.5" stroke-width="4"/></svg>';
/** The same drawing for the browser tab, with the colours written into it. */
function tabIcon() {
  const c = document.createElement('canvas').getContext('2d'), hex = k => { const p = document.createElement('i'); p.style.cssText = `display:none;color:var(${k})`; document.body.append(p); c.fillStyle = '#000'; c.fillStyle = getComputedStyle(p).color; p.remove(); c.fillRect(0, 0, 1, 1); return '#' + [...c.getImageData(0, 0, 1, 1).data].slice(0, 3).map(n => n.toString(16).padStart(2, '0')).join(''); };
  const svg = LOGO.replace('<svg class="lgo"', '<svg xmlns="http://www.w3.org/2000/svg" fill="none" stroke-linecap="round"').replace('<rect', `<rect fill="${hex('--lgb')}"`).replace('class="a"', `stroke="${hex('--lga')}"`).replace(/<path (?=d)/, `<path stroke="${hex('--lgc')}" `); $('link[rel=icon]').href = 'data:image/svg+xml,' + encodeURIComponent(svg);
}

// ---------------------------------------------------------------- frame
const ACT = {}, CHG = {}, V = {}; let calc = null, notes = null;
const NAV = [['learn', 'Learn'], ['course', 'Course'], ['mocks', 'Mock exams', 'Mocks'], ['play', 'Practice modes', 'Modes'], ['friends', 'Friends'], ['calc', 'Calculator', 'Calc'], ['progress', 'Progress'], ['rewards', 'Achievements and rewards', 'Rewards'], ['settings', 'Settings']];
const HOME = { lesson: 'learn', chapter: 'course', quiz: 'course', done: 'course', passed: 'course', cover: 'mocks', review: 'mocks', result: 'mocks', script: 'mocks', placed: 'course', log: 'settings', me: 'settings', chat: 'friends', leaders: 'friends', arcade: 'play', past: 'mocks', sit: 'mocks', marked: 'mocks' }, BARE = ['title', 'welcome', 'baseline', 'paper', 'sit'], WITHCALC = ['quiz', 'baseline', 'paper', 'sit', 'chapter', 'lesson'], EARLY = ['title', 'welcome', 'baseline', 'settings', 'me', 'log'];
const night = matchMedia('(prefers-color-scheme: dark)'); night.addEventListener('change', () => { dress(); wait(300).then(() => api('boot')); }); let dressed = '', tuned = '';
function dress() {
  const r = document.documentElement, w = shell.win || {}; r.toggleAttribute('data-night', Dark.on && !Dark.hades); r.dataset.mode = Dark.on || Dark.hades || shell.look === 'dark' || (shell.look === 'system' && night.matches) ? 'dark' : 'light'; r.dataset.theme = Dark.hades ? 'hades' : shell.theme; Pointer.dress(); r.classList.toggle('glass', !!w.glass && !w.web); r.classList.toggle('web', !!w.web);
  $('#me').innerHTML = `${me64()}<span class="cap">XP level ${shell.level}</span>${shell.streak ? `<span class="cap flame" title="${plural(shell.streak, 'day')} in a row">${ic('flame')}${shell.streak}</span>` : ''}`;
  const s = [r.dataset.mode, r.dataset.theme, Dark.on, shell.bg, shell.bgk, shell.bgf, shell.move].join('|'), t = [shell.music, shell.mvol, Dark.on, shell.crick, shell.cvol, shell.rain, shell.rvol, shell.sound, shell.vol].join('|'); if (s !== dressed) { dressed = s; if (!$('.brand svg')) $('.brand').innerHTML = LOGO; tabIcon(); Scene.set(); calc?.restyle(); notes?.restyle(); } if (t !== tuned) { tuned = t; music.tune(); Air.tune(); showTune(); }
}
function showTune() {
  const on = shell.music, T = $('#tools'); T.innerHTML = btn('notes', ic('pad'), '', '', 'title="Notepad (Ctrl+J)" aria-label="Notepad"') + btn('night', ic(Dark.on ? 'moon' : 'sun'), '', '', `aria-pressed="${Dark.on}" title="${Dark.on ? 'Turn night mode off' : 'Night mode: darker, with crickets and rain'}" aria-label="Night mode"`) + btn('music', ic(on ? 'note' : 'mute'), '', '', `aria-pressed="${!!on}" title="${on ? 'Turn music off' : 'Turn music on'}" aria-label="Music"`) + btn('focus', ic('focus'), '', '', 'title="Focus mode: full screen, no music" aria-label="Focus mode"');
  const n = $('.tunes'); if (n) n.innerHTML = `${btn('music', ic(on ? 'note' : 'mute') + (on ? ' Music on' : ' Music off'), '', 'sub', `aria-pressed="${!!on}"`)}${btn('night', ic(Dark.on ? 'moon' : 'sun') + ' Night mode', '', 'sub', `aria-pressed="${Dark.on}"`)}${btn('focus', ic('focus') + ' Focus mode', '', 'sub')}<span class="sp"></span>${btn('nav', `${ED.name} ${LOG[0].name} ${LOG[0].v}: what’s new`, 'log', 'sub')}`;
}
ACT.night = async () => { await api('set', { k: 'night', v: Dark.on ? 'off' : 'on' }); if (view === 'settings') again(); };
ACT.music = async () => { await api('set', { k: 'music', v: !shell.music }); if (view === 'settings') again(); };
/** Focus mode: full screen, nothing around the work, and no music. Esc or the button leaves it. */
ACT.focus = async (_, b, e, on = !document.body.classList.contains('focus')) => { document.body.classList.toggle('focus', on); music.tune(); Air.tune(); Scene.calm(); try { if (shell.win.web) { if (on) await document.documentElement.requestFullscreen(); else if (document.fullscreenElement) await document.exitFullscreen(); } else await api('full', { on: on || document.body.classList.contains('full') }); } catch { } setTimeout(() => { pill(); fitPads(); }, 300); };
/** F11 in the Windows app: full screen and nothing more. In focus mode it leaves both. */
async function fullScreen() { const b = document.body.classList; if (b.contains('focus')) { b.remove('full'); return ACT.focus(); } await api('full', { on: b.toggle('full') }); setTimeout(() => { pill(); fitPads(); }, 300); }
document.addEventListener('fullscreenchange', () => { if (!document.fullscreenElement && document.body.classList.contains('focus')) ACT.focus('', null, null, false); });
function pill() { const cur = HOME[view] || view, n = $('#nav'); if (!n.children.length) n.innerHTML = NAV.map(([k, t, s]) => `<button data-act="nav" data-arg="${k}" title="${t}">${ic(k)}<span>${s || t}</span></button>`).join('') + '<i class="pill"></i>'; Social.badge(); for (const b of $$('button', n)) if (b.dataset.arg === cur) { b.setAttribute('aria-current', 'page'); const p = $('.pill', n).style; p.setProperty('--nx', b.offsetLeft + 'px'); p.setProperty('--ny', b.offsetTop + 'px'); p.setProperty('--nw', b.offsetWidth + 'px'); p.setProperty('--nh', b.offsetHeight + 'px'); } else b.removeAttribute('aria-current'); }
/** Show a screen. `how` is the motion: '' for a new page, 'next' within a sequence, 'upd' for the same page. */
async function go(v, a = null, how = '') {
  if (!shell.ready && !EARLY.includes(v)) v = 'welcome'; const me = ++seq, old = $('.view'); timers.forEach(clearInterval); timers = []; closePad(); await settle(); if (how !== 'upd' && old) { if (how === 'next') old.classList.add('next'); old.classList.add('leave'); }
  let r; try { [r] = await Promise.all([V[v](a), how === 'upd' ? 0 : wait(90)]); } catch (e) { if (me === seq) old?.classList.remove('leave'); throw e; } if (me !== seq) return; if (r.to) return go(...r.to);
  view = v; arg = a; const m = $('#main'), y = m.scrollTop; $('#app').className = BARE.includes(v) || !shell.ready ? 'bare' : ''; document.body.classList.toggle('exam', v === 'paper' || v === 'sit'); document.body.classList.toggle('busy', v === 'quiz' || v === 'baseline'); Scene.calm(); music.tune(); Dark.look(); pill(); if (v === 'calc' || !WITHCALC.includes(v)) dock(false);
  const snap = Motion.before(m, how); m.innerHTML = `<div class="view ${r.cls || ''} ${how}">${r.h}</div>`; m.scrollTop = how === 'upd' ? y : 0; mount(m); r.after?.(); Motion.after(m, how, snap); Discord.tell(); if (how !== 'upd' && !m.contains(document.activeElement) && !$('#dock').contains(document.activeElement)) m.focus({ preventScroll: true });
}
const again = () => go(view, arg, 'upd');

document.addEventListener('click', e => { const b = e.target.closest('[data-act]'); if (b && !b.disabled) ACT[b.dataset.act]?.(b.dataset.arg, b, e); });
document.addEventListener('change', e => { const t = e.target; if (t.dataset.chg) CHG[t.dataset.chg]?.(t.type === 'checkbox' ? t.checked : t.value, t); });
document.addEventListener('keydown', e => {
  if (e.ctrlKey && !e.altKey && e.key.toLowerCase() === 'g') { e.preventDefault(); ACT.calc(); return; } if (e.ctrlKey && !e.altKey && e.key.toLowerCase() === 'j') { e.preventDefault(); ACT.notes(); return; }
  if (e.key === 'Escape' && $('#modal').hidden) { const f = document.activeElement; if (view === 'calc' && f.closest('.gr')) return f.blur(); if (!$('#dock').hidden && $('#dock').contains(document.activeElement)) return dock(false); if (document.body.classList.contains('focus')) return ACT.focus(); if (view !== 'title' && !BARE.includes(view) && view !== 'quiz') return go('title'); }
  if (e.key === 'F11' && !shell.win?.web) { e.preventDefault(); if (!e.repeat) fullScreen(); return; }
  if (view === 'title' && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) { const b = $$('.menu button'), i = b.indexOf(document.activeElement); e.preventDefault(); b[(i + (e.key === 'ArrowDown' ? 1 : -1) + b.length) % b.length].focus(); sfx('tap'); }
  if (e.key === 'Enter' && e.target.matches('main input[data-p]:not([type=radio])')) { e.preventDefault(); onward(e.target); }
});
ACT.nav = v => go(v);
/** Enter goes to the next empty answer, or presses the main button. */
function onward(t) { const all = $$('main [data-p]:not([type=radio]):not([readonly])'), n = all[all.indexOf(t) + 1], b = $('[data-enter]'); if (n && (!b || !n.value)) (n._mf || n).focus(); else b?.click(); }

// the calculator can sit beside a question or fill its own page
const getCalc = () => calc ||= new Calculator();
const docked = () => !$('#dock').hidden && !$('#dock').classList.contains('bye');
function dock(on) { const d = $('#dock'); if (on === docked()) return; if (on) { d.className = ''; d.innerHTML = `<div class="chead phead"><b>Calculator</b>${Panels.tools('calc', btn('calc', ic('no'), '', 'sub pnb', 'aria-label="Close calculator" title="Close (Ctrl+G)"'))}</div>${Panels.grips}`; d.append(getCalc().el); d.hidden = false; calc.show(); } else if (Scene.still || view === 'calc') d.hidden = true; else { d.classList.add('bye'); setTimeout(() => { if (d.classList.contains('bye')) { d.hidden = true; d.classList.remove('bye'); } }, 260); } Panels.lay(); }
ACT.calc = () => { if (view !== 'calc' && view !== 'welcome') dock(!docked()); };
/** The notepad opens over or beside anything. In a mock it opens that paper's own page. */
ACT.notes = () => { if (view === 'welcome') return; notes ||= new Notepad(); notes.toggle(view === 'paper' ? ($('.pbar b.t')?.textContent || 'Paper').slice(0, 60) : ''); };

V.calc = async () => ({ cls: 'wide', h: `<h1 class="gsay">Calculator</h1><div id="calcpage"></div>`, after() { dock(false); $('#calcpage').append(getCalc().el); calc.show(); } });
