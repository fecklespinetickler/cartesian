// The only file that talks to the internet. Gemini marks written answers with the student's own key, and an account keeps
// the save in Firebase so it opens on any computer. Both are optional: without them nothing leaves this computer.
'use strict';
/** A request that gives up after a while. Gives {status, j}; status 0 means no answer at all. */
async function reach(url, o = {}, ms = 45000) { const c = new AbortController(), t = setTimeout(() => c.abort(), ms); try { const r = await fetch(url, { ...o, signal: c.signal, cache: 'no-store', credentials: 'omit', referrerPolicy: 'no-referrer' }); return { status: r.status, j: await r.json().catch(() => ({})) }; } catch { return { status: 0, j: {} }; } finally { clearTimeout(t); } }
const jsonPost = (b, h = {}) => ({ method: 'POST', headers: { 'Content-Type': 'application/json', ...h }, body: JSON.stringify(b) });

// ---------------------------------------------------------------- marking with Gemini
const Gemini = {
  key: '', from: '', model: 'gemini-3.8-flash', root: 'https://generativelanguage.googleapis.com/v1beta/', now: new Set(),
  get on() { return !!this.key && shell.ai; },
  get place() { return `saves/${Cloud.s.uid}/private/keys`; },
  /** Signed in, the key is kept in the account, so it works on every device and none of them holds a copy. A guest's stays on this computer, and moves to the account at the first sign-in. */
  async load() {
    const here = await api('secret', { k: 'gemini' }).catch(() => '') || '', me = Cloud.s?.uid; if (!me) { this.key = here; this.from = ''; return; } if (this.from === me) return;
    try { const d = await Cloud.get(this.place), k = d?.fields?.gemini?.stringValue || ''; if (Cloud.s?.uid !== me) return; if (!k && here) await this.store(here); if (Cloud.s?.uid !== me) return; this.key = k || here; this.from = me; if (here) { await api('secret', { k: 'gemini', v: null }); if (!k) toast('Your Gemini key has moved to your account.'); } if (view === 'settings') again(); } catch { this.key ||= here; }
  },
  store(k) { const name = `${Cloud.base}/${this.place}`; return Cloud.commit([k ? { update: { name, fields: { gemini: { stringValue: k } } } } : { delete: name }]); },
  async keep(k) { if (Cloud.s) { try { await this.store(k); } catch { throw new Error('Your account could not be reached, so the key was not changed. Check your connection and try again.'); } await api('secret', { k: 'gemini', v: null }); this.from = Cloud.s.uid; } else await api('secret', { k: 'gemini', v: k || null }); this.key = k; },
  /** What went wrong, in words the student can act on. */
  trouble(r) {
    const m = String(r.j.error?.message || ''); if (!r.status) return 'Gemini could not be reached. Check your internet connection, or mark it yourself.';
    if (r.status === 401 || r.status === 403 || /api key/i.test(m)) return 'Gemini did not accept your key. Check it in Settings. A new key can take a minute to start working.';
    if (r.status === 429) return 'Your Gemini key has reached its limit for now. Try again later, or mark it yourself.'; if (r.status >= 500) return 'Gemini is busy. Try again in a minute, or mark it yourself.'; return 'Gemini could not mark this one. You can mark it yourself.';
  },
  async send(body) {
    const h = { 'x-goog-api-key': this.key }; let moved = false;
    for (let n = 0; ; n++) {
      const r = await reach(`${this.root}models/${this.model}:generateContent`, jsonPost(body, h), 60000); if (r.status === 200) return r.j;
      if (r.status === 404 && !moved) { moved = true; const l = await reach(this.root + 'models?pageSize=200', { headers: h }), v = (l.j.models || []).map(m => /^models\/(gemini-(\d+)\.(\d+)-flash)$/.exec(m.name)).filter(Boolean).sort((a, b) => b[2] - a[2] || b[3] - a[3]); if (v.length) { this.model = v[0][1]; continue; } }
      if ((r.status === 429 || r.status >= 500) && n < 2) { await wait(1500 * 3 ** n); continue; } throw new Error(this.trouble(r));
    }
  },
  /** Have one written part marked. Gives the Rust side's view of it. */
  async mark(at, q, p) {
    const a = await api('aiAsk', { at, q, p }), parts = [{ text: a.text }]; if (a.strokes) parts.push({ inlineData: { mimeType: 'image/png', data: inkPicture(a.strokes) } });
    const r = await this.send({ systemInstruction: { parts: [{ text: a.rules }] }, contents: [{ role: 'user', parts }], generationConfig: { responseMimeType: 'application/json', responseJsonSchema: a.schema } }), c = r.candidates?.[0], text = (c?.content?.parts || []).filter(x => !x.thought).map(x => x.text || '').join('');
    if (!text || (c.finishReason && c.finishReason !== 'STOP')) throw new Error('Gemini gave no marks for this one. You can mark it yourself.'); return api('aiGive', { at, q, p, reply: text });
  },
  async test() { await this.send({ contents: [{ role: 'user', parts: [{ text: 'Reply with the word ready.' }] }] }); },
};
/** The drawing pad as a small picture, black on white. */
function inkPicture(s) { const h = Math.min(3000, bottom(s) + 40), c = document.createElement('canvas'); c.width = 1000; c.height = h; const g = c.getContext('2d'); g.fillStyle = '#fff'; g.fillRect(0, 0, 1000, h); g.strokeStyle = '#000'; g.lineWidth = 3; g.lineCap = g.lineJoin = 'round'; for (const t of strokes(s)) line(g, t); return c.toDataURL('image/png').split(',')[1]; }

// ---------------------------------------------------------------- accounts
const b64url = b => btoa(String.fromCharCode(...new Uint8Array(b))).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, ''), chance = n => b64url(crypto.getRandomValues(new Uint8Array(n)));
/** Text made small for sending, as base64, and back again. */
async function pack(text) { const b = new Uint8Array(await new Response(new Blob([text]).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer()); let s = ''; for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192)); return btoa(s); }
const unpack = async s => new Response(new Blob([Uint8Array.from(atob(s), c => c.charCodeAt(0))]).stream().pipeThrough(new DecompressionStream('gzip'))).text();
const WRONG = { EMAIL_EXISTS: 'There is already an account with that email. Sign in instead.', EMAIL_NOT_FOUND: 'That email and password do not match an account.', INVALID_PASSWORD: 'That email and password do not match an account.', INVALID_LOGIN_CREDENTIALS: 'That email and password do not match an account.', INVALID_EMAIL: 'That does not look like an email address.', MISSING_PASSWORD: 'Type your password.', WEAK_PASSWORD: 'Use a password of at least 8 characters.', USER_DISABLED: 'This account has been turned off.', TOO_MANY_ATTEMPTS_TRY_LATER: 'Too many tries. Wait a few minutes, then try again.', OPERATION_NOT_ALLOWED: 'This way of signing in is not turned on for this app yet.', TOKEN_EXPIRED: 'Please sign in again.', INVALID_REFRESH_TOKEN: 'Please sign in again.', USER_NOT_FOUND: 'This account no longer exists.', CREDENTIAL_TOO_OLD_LOGIN_AGAIN: 'For safety, sign out and in again first, then delete the account.' };
const Cloud = {
  s: null, token: '', until: 0, state: '', busy: null, timer: 0, stopped: false, ID: 'https://identitytoolkit.googleapis.com/v1/accounts:', SIZE: 700000,
  /** Accounts exist once accounts.js names a Firebase project. */
  get on() { return !!(ACCOUNTS.apiKey && ACCOUNTS.project); }, get base() { return `projects/${ACCOUNTS.project}/databases/(default)/documents`; }, get root() { return `https://firestore.googleapis.com/v1/${this.base}`; },
  /** The web version has no guests once accounts exist; the Windows app always does. */
  get needed() { return this.on && !this.s && !!shell.win?.web; },
  get google() { return this.on && !!(shell.win?.web ? ACCOUNTS.googleWebId && /^https?:$/.test(location.protocol) : ACCOUNTS.googleId); },
  async load() {
    if (!this.on) return; this.s = await api('secret', { k: 'session' }).catch(() => null); const h = new URLSearchParams(location.hash.slice(1)), want = sessionStorage.getItem(ED.id + '-google');
    if (shell.win.web && want && (h.get('id_token') || h.get('error'))) { // back from Google's page: the answer must carry the state and nonce this page made
      sessionStorage.removeItem(ED.id + '-google'); history.replaceState(null, '', location.pathname + location.search); const [state, nonce] = want.split(' '), id = h.get('id_token') || ''; let said = ''; try { said = JSON.parse(atob(id.split('.')[1].replace(/-/g, '+').replace(/_/g, '/'))).nonce; } catch { }
      if (h.get('state') === state && said === nonce) await this.idp(id).catch(e => toast(e.message, 'bad')); else toast('Google sign-in was not finished.', 'bad');
    } else if (this.s) { this.sync(); Gemini.load(); } await this.look();
    Social.start(); setInterval(() => this.sync(), 45000); addEventListener('online', () => this.sync()); document.addEventListener('visibilitychange', () => this.sync());
  },
  keep() { return api('secret', { k: 'session', v: this.s }); },
  async auth(act, body) { const r = await reach(`${this.ID}${act}?key=${encodeURIComponent(ACCOUNTS.apiKey)}`, jsonPost(body)); if (r.status === 200) return r.j; const c = String(r.j.error?.message || '').split(/[ :]/)[0], e = new Error(!r.status ? 'No internet connection. Your progress is still saved here.' : WRONG[c] || 'Signing in did not work. Try again in a moment.'); e.code = c; throw e; },
  take(r) { this.token = r.idToken || r.id_token; this.until = Date.now() + (+(r.expiresIn || r.expires_in) - 120) * 1000; },
  /** A pass for the next request, renewed when the last one runs out. */
  async pass() {
    if (this.token && Date.now() < this.until) return this.token; const r = await reach(`https://securetoken.googleapis.com/v1/token?key=${encodeURIComponent(ACCOUNTS.apiKey)}`, { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ grant_type: 'refresh_token', refresh_token: this.s.refresh }).toString() });
    if (r.status !== 200) { const c = String(r.j.error?.message || '').split(/[ :]/)[0], e = new Error(WRONG[c] || 'offline'); e.code = c; throw e; } this.take(r.j); if (r.j.refresh_token && r.j.refresh_token !== this.s.refresh) { this.s.refresh = r.j.refresh_token; await this.keep(); } return this.token;
  },
  async signIn(email, password) { const r = await this.auth('signInWithPassword', { email, password, returnSecureToken: true }); await this.enter(r, 'email'); },
  async signUp(email, password) { if (password.length < 8) throw new Error(WRONG.WEAK_PASSWORD); const r = await this.auth('signUp', { email, password, returnSecureToken: true }); this.auth('sendOobCode', { requestType: 'VERIFY_EMAIL', idToken: r.idToken }).catch(() => { }); await this.enter(r, 'email'); },
  forgot(email) { return this.auth('sendOobCode', { requestType: 'PASSWORD_RESET', email }); },
  async idp(id) { const r = await this.auth('signInWithIdp', { postBody: new URLSearchParams({ id_token: id, providerId: 'google.com' }).toString(), requestUri: 'http://localhost', returnSecureToken: true, returnIdpCredential: false }); await this.enter(r, 'google'); },
  /** Google's own page opens in the student's browser; it sends a one-time code back to this app, which only this app can use. */
  async withGoogle() {
    const state = chance(24), u = new URL('https://accounts.google.com/o/oauth2/v2/auth'), set = o => { for (const k in o) u.searchParams.set(k, o[k]); };
    if (shell.win.web) { const nonce = chance(16); sessionStorage.setItem(ED.id + '-google', `${state} ${nonce}`); set({ client_id: ACCOUNTS.googleWebId, redirect_uri: location.origin + location.pathname.replace(/\/index\.html$/, '/'), response_type: 'id_token', scope: 'openid email profile', nonce, state, prompt: 'select_account' }); location.assign(u.href); return new Promise(() => { }); }
    const code_verifier = chance(48), redirect_uri = `http://127.0.0.1:${location.port}/signin`; set({ client_id: ACCOUNTS.googleId, redirect_uri, response_type: 'code', scope: 'openid email profile', code_challenge: b64url(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(code_verifier))), code_challenge_method: 'S256', state, prompt: 'select_account' });
    await api('oauthOpen', { url: u.href, state }); this.stopped = false; let code = null; for (let n = 0; n < 240 && !code && !this.stopped; n++) { await wait(1000); code = await api('oauthCode'); } await api('oauthCode', { stop: true }); if (!code || code === 'no') throw new Error(this.stopped ? '' : 'Google sign-in was not finished.');
    const r = await reach('https://oauth2.googleapis.com/token', { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ client_id: ACCOUNTS.googleId, client_secret: ACCOUNTS.googleSecret, code: decodeURIComponent(code), code_verifier, grant_type: 'authorization_code', redirect_uri }).toString() });
    if (!r.j.id_token) throw new Error('Google sign-in did not finish. Try again.'); await this.idp(r.j.id_token);
  },
  /** Is someone signed in to the other app on this computer? Then one press is enough here. */
  async look() { const o = this.s ? null : await api('secret', { k: 'other' }).catch(() => null); this.near = o?.uid && o.refresh ? o : null; },
  async same() {
    const o = this.near, r = await reach(`https://securetoken.googleapis.com/v1/token?key=${encodeURIComponent(ACCOUNTS.apiKey)}`, { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ grant_type: 'refresh_token', refresh_token: o.refresh }).toString() });
    if (r.status !== 200) { if (r.status) this.near = null; throw new Error(r.status ? `That sign-in has ended in ${ED.other}. Sign in here instead.` : 'No internet connection. Your progress is still saved here.'); } await this.enter({ id_token: r.j.id_token, expires_in: r.j.expires_in, refreshToken: r.j.refresh_token || o.refresh, localId: o.uid, email: o.email }, o.via);
  },
  /** Open the account's own save here, and fill it from the cloud or from what this computer already had. */
  async enter(r, via) {
    this.take(r); Social.forget(); const had = shell.ready ? await api('export') : null; await settle(); await api('profile', { uid: r.localId }); this.s = { uid: r.localId, email: r.email || '', refresh: r.refreshToken, via, time: '', rev: -1 }; await this.keep();
    const head = await this.head().catch(() => undefined); if (head) await this.sync(); // an account can have a save with nothing in it yet
    if (head !== undefined && had && !shell.ready && (!head || this.state === 'ok') && await ask('Bring your progress with you?', 'This account has no progress yet. It can start with the progress already on this computer, which also stays here for guests.', 'Bring it', false, 'Start fresh')) await api('import', { text: had.text });
    await this.sync(); await Shared.sync(true).catch(() => { }); await Gemini.load(); swapped('Signed in.'); Social.tick(true);
  },
  async gone(words) { this.s = null; this.token = ''; this.state = ''; Gemini.key = Gemini.from = ''; await api('secret', { k: 'session', v: null }); await api('profile', { uid: '' }); await Gemini.load(); Social.forget(); Shared.forget(); await this.look(); swapped(words); },
  async leave() { await this.sync(); await this.gone('Signed out.'); },
  /** Delete the account. Nothing is sent while this runs, so nothing deleted can be written back. */
  async erase() { this.erasing = true; try { await Promise.all([this.busy, Social.busy, Shared.busy].map(p => p?.catch(() => { }))); await this.wipe(); } finally { this.erasing = false; } },
  async wipe() { const idToken = await this.pass(), me = `saves/${this.s.uid}`; await Board.clear(true).catch(e => { if (e.message !== 'refused') throw e; }); await Social.wipe(); await this.commit(['private/keys', 'shared/me'].map(x => ({ delete: `${this.base}/${me}/${x}` }))); for (const at of [me + '/editions/fm', me]) for (let n = 0; n < 50; n++) { const l = (await this.get(`${at}/parts?pageSize=100&mask.fieldPaths=none`))?.documents || []; await this.commit([...l.map(x => ({ delete: x.name })), { delete: `${this.base}/${at}` }]); if (l.length < 100) break; } await this.auth('delete', { idToken }); await this.gone('Your account and everything it kept online are deleted.'); },

  // ---- the save itself: one small record that names the parts holding it, replaced in a single step
  async get(path) { const r = await reach(`${this.root}/${path}`, { headers: { Authorization: 'Bearer ' + await this.pass() } }); if (r.status === 404) return null; if (r.status !== 200) throw new Error(r.status === 403 || r.status === 401 ? 'refused' : 'offline'); return r.j; },
  /** Documents that match a question, as plain values. `at` is the document they sit under. */
  async query(at, q) { const r = await reach(`${this.root}${at ? '/' + at : ''}:runQuery`, jsonPost({ structuredQuery: q }, { Authorization: 'Bearer ' + await this.pass() })); if (r.status === 200) return r.j.filter(x => x.document).map(x => FV.doc(x.document)); throw new Error(r.status === 403 || r.status === 401 ? 'refused' : 'offline'); },
  /** Where this app keeps its save. One account holds both apps, each with a save of its own. */
  get at() { return `saves/${this.s.uid}${ED.fm ? '/editions/fm' : ''}`; },
  async head() { const d = await this.get(this.at); if (!d) return null; const f = d.fields || {}; return { time: d.updateTime, g: f.g?.stringValue || '', n: +(f.n?.integerValue || 0) }; },
  async text(h) { const p = await Promise.all(Array.from({ length: h.n }, (_, i) => this.get(`${this.at}/parts/${h.g}-${i}`))); if (!h.n || p.some(x => !x)) throw new Error('offline'); return unpack(p.map(x => x.fields.d.stringValue).join('')); },
  async commit(writes) { const r = await reach(`${this.root}:commit`, jsonPost({ writes }, { Authorization: 'Bearer ' + await this.pass() })); if (r.status === 200) return r.j; const e = new Error(r.status === 403 || r.status === 401 ? 'refused' : 'offline'); e.clash = r.status === 409 || r.j.error?.status === 'FAILED_PRECONDITION' || r.j.error?.status === 'ABORTED'; throw e; },
  async push(was) {
    const { text, rev } = await api('export'), z = await pack(text), g = chance(9), n = Math.ceil(z.length / this.SIZE), at = `${this.base}/${this.at}`, old = was ? Array.from({ length: was.n }, (_, i) => ({ delete: `${at}/parts/${was.g}-${i}` })) : [];
    const r = await this.commit([...Array.from({ length: n }, (_, i) => ({ update: { name: `${at}/parts/${g}-${i}`, fields: { d: { stringValue: z.slice(i * this.SIZE, (i + 1) * this.SIZE) } } } })), { update: { name: at, fields: { g: { stringValue: g }, n: { integerValue: String(n) }, at: { integerValue: String(Date.now()) } } }, currentDocument: was ? { updateTime: was.time } : { exists: false } }, ...old]);
    this.s.time = r.writeResults[n].updateTime; this.s.rev = rev; await this.keep();
  },
  async pull(h) { await api('import', { text: await this.text(h) }); const { rev } = await api('export'); this.s.time = h.time; this.s.rev = rev; await this.keep(); },
  /** Make both sides the same. Changes on one side only are copied across; if both changed, the student chooses. */
  sync() { if (!this.s || this.erasing || (document.body.classList.contains('exam') && !document.hidden)) return Promise.resolve(); return this.busy ||= this.even().finally(() => { this.busy = null; }); },
  async even() {
    const me = this.s; try {
      this.say('Syncing'); await api('saved'); const h = await this.head(), here = shell.rev !== me.rev; if (this.s !== me) return;
      if (!h || h.time === me.time) { if (!h || here) await this.push(h); }
      else if (!here || !shell.ready) { const on = me.rev >= 0; await this.pull(h); if (on) swapped('Your progress from another device is now here.'); }
      else {
        const there = await this.text(h), mine = (await api('export')).text, core = t => { try { return JSON.stringify(JSON.parse(t).data); } catch { return t; } }; if (core(there) === core(mine)) { me.time = h.time; me.rev = shell.rev; await this.keep(); me.ok = Date.now(); this.say('ok'); return; }
        const [a, b] = await api('brief', { texts: [mine, there] }), tell = x => x ? `XP level ${x.level}, ${plural(x.done, 'level')} beaten, saved ${when(x.at)}` : 'not readable';
        const keepMine = await ask('Which progress do you want?', `This account was used on two devices at once. <b>This device:</b> ${tell(a)}. <b>The other:</b> ${tell(b)}. The one you leave is kept under Backups in Settings.`, 'Use this device’s', false, 'Use the other');
        await api('import', { text: there }); if (keepMine) { await api('import', { text: mine }); await this.push(h); } else { const { rev } = await api('export'); me.time = h.time; me.rev = rev; await this.keep(); } swapped('Both devices will now match.');
      }
      me.ok = Date.now(); this.say('ok'); if (Gemini.from !== me.uid) Gemini.load(); Board.push().catch(() => { }); Shared.sync().catch(() => { });
    } catch (e) { if (e.clash) { this.say('wait'); return; } if (['TOKEN_EXPIRED', 'INVALID_REFRESH_TOKEN', 'USER_NOT_FOUND', 'USER_DISABLED'].includes(e.code)) { this.say('out'); return; } console.warn(e); this.say(e.message === 'refused' ? 'refused' : 'offline'); }
  },
  say(s) { this.state = s; const e = document.getElementById('sync'); if (e) e.textContent = this.words(); },
  words() { const t = this.s?.ok ? `Saved to your account ${when(this.s.ok)}.` : 'Not saved to your account yet.'; return { Syncing: 'Saving to your account…', ok: t, wait: 'Saving again shortly.', out: 'Your sign-in has ended. Sign out and in again to carry on syncing. Your progress is still saved here.', refused: 'The account service refused the save. Your progress is still saved here.', offline: 'No connection. Your progress is saved here and will sync later.' }[this.state] || t; },
  /** Called after every change. Waits for a quiet moment, so a busy session costs few requests. */
  soon() { if (!this.s || shell.rev === this.s.rev) return; clearTimeout(this.timer); this.timer = setTimeout(() => this.sync(), 8000); },
};

// ---------------------------------------------------------------- one account, two apps
/** Your name, picture, friend code and which chats you have read are the same in Asymptote and Cartesian. They are kept once in the account; Rust decides which side is newer. XP, streaks, levels and saves stay apart. */
const Shared = {
  busy: null, at: 0, was: '', uid: '',
  forget() { this.at = 0; this.was = this.uid = ''; },
  /** Changes whenever something shared has changed here, so that it is sent at once. */
  key() { const s = shell.soc || {}, p = shell.pfp; return JSON.stringify([shell.name, p?.k === 'pic' ? p.d.length + p.d.slice(-40) : p, s.on, s.mute, s.code, s.nick, s.read]); },
  sync(now) { if (!Cloud.s || Cloud.erasing || document.body.classList.contains('exam') || (!now && this.uid === Cloud.s.uid && Date.now() - this.at < 3 * 60000 && this.key() === this.was)) return Promise.resolve(); return this.busy ||= this.even().finally(() => { this.busy = null; }); },
  async even() {
    const me = Cloud.s.uid, at = `saves/${me}/shared/me`, d = await Cloud.get(at); if (Cloud.s?.uid !== me) return; const { code, on } = shell.soc, r = await api('shared', { there: d ? FV.open(d.fields) : null }); if (Cloud.s?.uid !== me) return;
    if (r.put) { try { await Cloud.commit([{ update: { name: `${Cloud.base}/${at}`, fields: FV.fields(r.put) }, currentDocument: d ? { updateTime: d.updateTime } : { exists: false } }]); } catch (e) { if (e.clash) return; throw e; } if (Cloud.s?.uid !== me) return; await api('shared', { there: r.put }); }
    this.uid = me; this.at = Date.now(); this.was = this.key(); if (!r.changed.length) return;
    if (code && code !== shell.soc.code) await Cloud.commit([Social.drop('codes/' + code)]).catch(() => { }); // two apps had a code each, and now there is one
    if (on && !shell.soc.on) Social.forget(); else if (shell.soc.on && !on) Social.tick(true); if (['title', 'me', 'friends', 'leaders'].includes(view) && $('#modal').hidden && !document.activeElement?.matches('input,textarea')) again();
  },
};