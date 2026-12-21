// The opening. Loaded last, once every screen is in place.
'use strict';
ACT.winset = () => api('winset'); addEventListener('focus', async () => { const was = shell.win?.clear; await api('boot'); if (view === 'settings' && shell.win.clear !== was) again(); }); // Windows settings may have changed meanwhile

/** The opening: 0.9, 0.99, 0.999 and on, or for Cartesian a point on its way to the origin, while the curve draws. A click or key skips it. It waits for every script to be in place. */
addEventListener('DOMContentLoaded', async () => {
  await api('boot'); wakeSound(); await Promise.race([Promise.all([document.fonts.load('20px "Asymptote Math"', 'x∫'), Gemini.load()]), wait(1500)]).catch(() => { }); Scene.start(); Scene.set(); await api('ready'); if (document.hidden) await Promise.race([new Promise(r => document.addEventListener('visibilitychange', r, { once: true })), wait(1500)]);
  const still = shell.move === 'off', s = $('#splash'), lim = $('#lim'), end = ED.fm ? '(0, 0)' : '0.999… = 1'; let skip = null; const cut = new Promise(r => { skip = r; }); for (const k of ['pointerdown', 'keydown']) addEventListener(k, skip, { once: true });
  if (still) { lim.textContent = end; await Promise.race([cut, wait(350)]); } else await Promise.race([cut, (async () => { for (let i = 2; i < 11; i++) { await wait(60 + i * 12); lim.textContent = ED.fm ? `(${11 - i}, ${11 - i})` : '0.' + '9'.repeat(i); } await wait(160); lim.textContent = end; await wait(480); })()]);
  s.classList.add('bye'); document.body.classList.remove('opening'); go('title').then(nextToast).then(() => Cloud.load()).then(() => { if (Cloud.on && view === 'title') again(); }); await wait(still ? 0 : 600); s.remove();
});
