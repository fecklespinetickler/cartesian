// Only in the web version: starts the Rust logic inside the page and looks after the save.
// Each save is written to two places in this browser: one of two local slots in turn, so a failed write can
// never touch the last good copy, and a database that also holds daily backups. Every copy has a number
// and a checksum, and the newest whole one is opened. A file on the computer can be kept in step too.
'use strict';
const PRE = ED.id + '-', OLD = PRE + 'progress', enc = new TextEncoder(), dec = new TextDecoder();
const local = { get(k) { try { return localStorage.getItem(k) || ''; } catch { return ''; } }, set(k, v) { try { localStorage.setItem(k, v); return localStorage.getItem(k) === v; } catch { return false; } } };
let rust = null, program = null, frozen = false, slot = 0, daily = 0, news = '', linked = null, linkDue = 0; const last = { at: 0, ok: true };

// Each account has its own copies. With nobody signed in, these are the plain names that earlier versions used.
let who = /^\w{0,128}$/.test(local.get(PRE + 'who')) ? local.get(PRE + 'who') : '', SLOTS = [], mark = ''; const belong = () => { mark = who ? who + ':' : ''; SLOTS = ['a', 'b'].map(x => PRE + 'save-' + x + (who ? '-' + who : '')); }; belong();
// ---------------------------------------------------------------- the browser's database
const db = new Promise(ok => { setTimeout(() => ok(null), 2500); try { const r = indexedDB.open(ED.id, 1); r.onupgradeneeded = () => { for (const s of ['saves', 'songs', 'link']) r.result.createObjectStore(s); }; r.onsuccess = () => ok(r.result); r.onerror = () => ok(null); } catch { ok(null); } });
async function disk(store, mode, f) { const d = await db; if (!d) return null; return new Promise((ok, no) => { const t = d.transaction(store, mode), q = f(t.objectStore(store)); t.oncomplete = () => ok(q?.result ?? null); t.onerror = t.onabort = () => no(t.error); }); }
const read = (s, k) => disk(s, 'readonly', o => o.get(k)).catch(() => null), write = (s, k, v) => disk(s, 'readwrite', o => o.put(v, k)).then(x => x !== null, () => false), drop = (s, k) => disk(s, 'readwrite', o => { o.delete(k); }).catch(() => { });
const all = async s => { const k = await disk(s, 'readonly', o => o.getAllKeys()).catch(() => null) || [], v = await disk(s, 'readonly', o => o.getAll()).catch(() => null) || []; return k.map((id, i) => ({ id, v: v[i] })); };

/** The saves that belong to whoever is using the page, without the part of the name that says whose they are. */
const mine = async () => (await all('saves')).filter(x => who ? String(x.id).startsWith(mark) : !String(x.id).includes(':')).map(x => ({ id: String(x.id).slice(mark.length), v: x.v }));
// ---------------------------------------------------------------- the Rust side
const put = s => { const b = enc.encode(s), p = rust.room(b.length); new Uint8Array(rust.memory.buffer, p, b.length).set(b); return [p, b.length]; };
const got = r => { r = BigInt.asUintN(64, r); const p = Number(r >> 32n), n = Number(r & 0xffffffffn); if (!n) return ''; const s = dec.decode(new Uint8Array(rust.memory.buffer, p, n)); rust.free_text(p, n); return s; };
const ask1 = (name, body) => JSON.parse(got(rust.call(...put(name + '\n' + JSON.stringify(body)))));
async function wakeRust(text) {
  const page = { now: () => Date.now(), today: () => Math.floor((Date.now() - new Date().getTimezoneOffset() * 60000) / 86400000), random: () => crypto.getRandomValues(new Uint32Array(1))[0] };
  rust = (await WebAssembly.instantiate(program, { page })).exports; return rust.start(...put(text)) === 1;
}
/** Every copy that can be read, newest first. */
const ranked = list => { const b = ask1('brief', { texts: list.map(x => x.v) }).d; return list.map((x, i) => ({ ...x, b: b[i] })).filter(x => x.b).sort((x, y) => y.b.rev - x.b.rev || y.b.at - x.b.at); };
async function newest() {
  const main = [...SLOTS.map(id => ({ id, v: local.get(id) })), { id: 'latest', v: await read('saves', mark + 'latest') || '' }].filter(x => x.v), good = ranked(main); let hurt = good.length < main.length;
  if (good.length) { slot = good[0].id === SLOTS[0] ? 1 : 0; last.at = good[0].b.at; if (good[0].b.v < 4) await write('saves', mark + 'before-gauss', good[0].v); /* Gauss starts afresh and keeps this one as a backup */ if (hurt) news = 'One copy of your save was damaged, so the newest good one was opened.'; return good[0].v; }
  const back = ranked((await mine()).filter(x => x.id !== 'latest' && x.id !== 'before-gauss')); if (back.length) { news = 'Your last save was damaged or missing, so the newest backup was opened.'; return back[0].v; }
  const old = who ? '' : local.get(OLD); if (old && ranked([{ id: OLD, v: old }]).length) { await write('saves', 'before-gauss', old); return old; } if (hurt || old) news = 'Your save in this browser could not be read. If you have a saved file, open it in Settings.'; return '';
}
/** The engine. From a website it is compiled while it downloads; a page opened from a folder may not read files, so there it comes as a script. */
async function engineFile() {
  if (window.EARLY) try { const r = await EARLY; delete window.EARLY; if (!r.ok) throw new Error(r.status); const copy = r.clone(); try { return await WebAssembly.compileStreaming(r); } catch { return await WebAssembly.compile(await copy.arrayBuffer()); } } catch (e) { console.warn(e); }
  if (!window.PACKED) await new Promise((ok, no) => { const s = document.createElement('script'); s.src = document.documentElement.dataset.packed; s.onload = ok; s.onerror = no; document.head.append(s); });
  const bytes = Uint8Array.from(atob(window.PACKED), c => c.charCodeAt(0)); delete window.PACKED; return WebAssembly.compile(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
}
const started = (async () => {
  program = await engineFile();
  await wakeRust(''); const s = await newest(); if (s && !await wakeRust(s)) await wakeRust(''); linked = await read('link', 'file');
})();
started.catch(e => { console.error(e); document.getElementById('lim').textContent = window.PACKED === undefined && !document.documentElement.dataset.packed ? 'Some files are missing. Keep the app folder beside this page.' : 'This page could not start. Keep the app folder beside it, and use an up-to-date Chrome, Edge, Firefox or Safari.'; });

// ---------------------------------------------------------------- saving
/** Write the save if anything has changed. The local slot is written before the screen hears back, so a crash or closed tab loses nothing. */
function keepSave(r) {
  if (frozen || !rust) return; const s = got(rust.save(0)); if (!s) return; local.set(PRE + 'look', r?.shell?.look || shell.look || 'system');
  const a = local.set(SLOTS[slot], s); if (a) slot = 1 - slot; const today = new Date().toLocaleDateString('en-CA');
  const b = write('saves', mark + 'latest', s); b.then(b => { const was = last.ok; last.ok = a || b; if (last.ok) last.at = Date.now(); else if (was) toast('This browser has no room to save your progress. Go to Settings and save a file now.', 'bad'); });
  if (Date.now() - daily > 120000) { daily = Date.now(); write('saves', mark + 'day-' + today, s).then(prune); } if (linked) { clearTimeout(linkDue); linkDue = setTimeout(writeLink, 3000); }
}
async function prune() { const k = (await mine()).map(x => x.id).filter(x => x !== 'before-gauss'); for (const [p, n] of [['day-', 14], ['before-', 6]]) for (const id of k.filter(x => x.startsWith(p)).sort((a, b) => a.localeCompare(b, 'en', { numeric: true })).slice(0, -n)) await drop('saves', mark + id); }
/** A copy made before anything is erased or replaced. */
async function before() { const s = got(rust.save(1)), id = 'before-' + Date.now(); if (!await write('saves', mark + id, s)) local.set(PRE + 'before', s); await prune(); }
const backups = async () => { const l = (await mine()).filter(x => x.id !== 'latest'), b = who ? '' : local.get(PRE + 'before'); if (b) l.push({ id: 'before-local', v: b }); return ranked(l).map(x => ({ ...x.b, id: x.id, v: x.v, before: x.id.startsWith('before') })).sort((a, b) => b.at - a.at); };

// A file on the computer that is rewritten after each change (browsers that allow it: Chrome and Edge).
async function writeLink() { try { if (!linked || frozen || await linked.queryPermission({ mode: 'readwrite' }) !== 'granted') return; const w = await linked.createWritable(); await w.write(got(rust.save(1))); await w.close(); local.set(PRE + 'filed', String(Date.now())); } catch (e) { console.warn(e); } }
window.LINK = {
  can: 'showSaveFilePicker' in window, get name() { return linked?.name || ''; }, filed: () => +local.get(PRE + 'filed') || 0, noteFile: () => local.set(PRE + 'filed', String(Date.now())),
  async choose() { let h; try { h = await showSaveFilePicker({ suggestedName: ED.id + '-progress.json', types: [{ description: ED.name + ' progress', accept: { 'application/json': ['.json'] } }] }); } catch { return false; } linked = h; await write('link', 'file', h); await writeLink(); return true; },
  async stop() { linked = null; await drop('link', 'file'); },
};
// the browser asks again after a restart whether the page may write the file; it needs a click first
addEventListener('pointerup', async () => { await started.catch(() => { }); if (linked) try { if (await linked.queryPermission({ mode: 'readwrite' }) === 'prompt') await linked.requestPermission({ mode: 'readwrite' }); } catch { } if (shell.ready) navigator.storage?.persist?.().catch(() => { }); }, { once: true });

// ---------------------------------------------------------------- commands the page answers itself
const HERE = {
  saved: async () => ({ at: last.at, ok: last.ok, busy: false }), backups: async () => (await backups()).map(({ v, ...x }) => x),
  ost: async () => Array.from({ length: +document.documentElement.dataset.ost || 0 }, (_, i) => ({ src: `music/${String(i + 1).padStart(2, '0')}.webm` })),
  // a browser has nowhere locked to keep these, so they stay in its own storage and never go into a save or a file
  secret: async ({ k, v }) => { if (k === 'other') try { return JSON.parse(local.get(ED.other.toLowerCase() + '-session') || 'null'); } catch { return null; } const id = PRE + (k === 'session' ? 'session' : 'gemini'); if (v === undefined) try { return JSON.parse(local.get(id) || 'null'); } catch { return null; } if (v === null) try { localStorage.removeItem(id); } catch { } else local.set(id, JSON.stringify(v)); return true; },
};
/** Change to an account's own save, or back to the plain one. */
async function changeTo(uid) { if (!/^\w{0,128}$/.test(uid)) return { error: 'That account has an unexpected name.' }; keepSave(); frozen = true; who = uid; belong(); local.set(PRE + 'who', who); slot = daily = 0; news = ''; const s = await newest(); if (!s || !await wakeRust(s)) await wakeRust(''); frozen = false; return ask1('boot', {}); }
window.ENGINE = async (name, body) => {
  await started; if (name === 'profile') return changeTo(body.uid || ''); if (HERE[name]) return { d: await HERE[name](body) }; let r;
  if (name === 'restore') { const b = (await backups()).find(x => x.id === body.id); if (!b) return { error: 'That backup is no longer there.' }; name = 'import'; body = { text: b.v }; } if (name === 'reset' || name === 'import') await before();
  try { r = ask1(name, body); } catch (e) { console.error(e); await wakeRust(await newest()); r = { error: 'Something went wrong with that. Try again, or go back and choose another question.' }; }
  if (news) { (r.toasts ||= []).push({ msg: news, kind: 'bad' }); news = ''; } keepSave(r); return r;
};
addEventListener('pagehide', keepSave); document.addEventListener('visibilitychange', () => { if (document.hidden) keepSave(); });
// two tabs would overwrite each other, so the one used last keeps the save
addEventListener('storage', e => { if (SLOTS.includes(e.key) && !frozen) { frozen = true; toast(ED.name + ' is open in another tab, so this one has stopped saving. Reload this page to carry on here.', 'bad'); } });
// On a website the app is kept by the browser after the first visit, so it opens at once and works with no connection.
if (location.protocol !== 'file:' && isSecureContext && 'serviceWorker' in navigator) addEventListener('load', () => { navigator.serviceWorker.register('sw.js').catch(() => { }); const l = document.createElement('link'); l.rel = 'manifest'; l.href = 'manifest.webmanifest'; document.head.append(l); });