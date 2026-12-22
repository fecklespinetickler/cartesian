// The leaderboard: friends side by side, a weekly board for everyone who chooses to be on it, and your own past weeks.
// The weekly board holds a nickname, never the name from the profile, and never a photo.
'use strict';
const Board = {
  was: '', at: 0, rows: null, week: 0, got: 0,
  get on() { return !!Cloud.s && !!shell.soc?.all && !!shell.soc.nick; }, me: () => Cloud.s?.uid || '',
  path: (w, id = ED.id) => `board/${id}-${w}`,
  /** Send this week's XP. Now and then while studying, and at once when the board is opened. */
  async push(now) {
    if (!this.on || Cloud.erasing || document.body.classList.contains('exam')) return; const c = await api('card'), w = c.week.w, p = shell.pfp, xp = Math.min(60000, Math.round(c.week.xp || 0)), row = { name: shell.soc.nick, pfp: JSON.stringify(p && p.k !== 'pic' ? p : { k: 'set', id: 'limit' }), sym: c.sym, level: c.level, streak: c.streak, xp }, key = JSON.stringify([w, row]), age = Date.now() - this.at;
    if (!xp || key === this.was || age < (now ? 11000 : 5 * MIN)) return; const old = this.was ? [] : [1, 2, 3, 4].map(n => Social.drop(`${this.path(w - n)}/rows/${this.me()}`)); const last = this.at; this.at = Date.now(); try { await Cloud.commit([Social.put(`${this.path(w)}/rows/${this.me()}`, row), ...old]); this.was = key; } catch (e) { this.at = last; throw e; }
  },
  async load() {
    const { w } = await api('ranks'); if (this.week === w && Date.now() - this.got < 30000) return; const hide = new Set((await Social.loadBlocked().catch(() => [])).map(b => b.id));
    this.rows = (await Cloud.query(this.path(w), { from: [{ collectionId: 'rows' }], orderBy: [{ field: { fieldPath: 'xp' }, direction: 'DESCENDING' }], limit: 50 })).filter(d => !hide.has(d.id)).map(d => ({ ...tidy(d, true), id: d.id, v: Math.max(0, Math.round(+d.xp || 0)) })); this.week = w; this.got = Date.now();
  },
  /** Take every row of yours off the boards. */
  async clear(both) { const { w } = await api('ranks'); await Cloud.commit((both ? ['asymptote', 'cartesian'] : [ED.id]).flatMap(id => Array.from({ length: 10 }, (_, n) => Social.drop(`${this.path(w - n, id)}/rows/${this.me()}`)))); this.was = ''; this.at = this.got = 0; },
};
/** The Friends page and the leaderboard sit side by side. */
const socTabs = cur => `<div class="tabs" role="tablist">${[['friends', 'Friends'], ['leaders', 'Leaderboard']].map(([k, t]) => `<button role="tab" data-act="nav" data-arg="${k}" aria-selected="${k === cur}">${t}</button>`).join('')}</div>`;
let lbWho = '', lbBy = 'xp';
const LB = { xp: ['XP this week', v => `${v.toLocaleString('en-GB')} XP`], level: ['XP level', v => `Level ${v}`], streak: ['Streak', v => plural(v, 'day')], done: ['Levels beaten', v => plural(v, 'level')] };
/** One line each, best first. Equal scores share a place. */
function leadList(rows, show, more) {
  let place = 0; return `<ol class="lead stag">${rows.map((r, i) => { if (!i || r.v !== rows[i - 1].v) place = i + 1; return `<li class="${r.you ? 'you' : ''}" style="--i:${i}"><span class="n num">${place}</span>${face(r.pfp, 42)}<span class="t"><b>${esc(r.name || 'Someone')}${r.you ? ' (you)' : ''}</b><span class="cap">XP level ${r.level}${r.streak > 1 ? `, ${plural(r.streak, 'day')} in a row` : ''}</span></span><span class="v num">${show(r.v)}</span>${more && !r.you ? btn('lbMore', ic('dots'), r.id, 'sub sq', `aria-label="More about ${esc(r.name)}"`) : ''}</li>`; }).join('')}</ol>`;
}
const needsRules = 'The account service is not set up for the leaderboard yet. Whoever runs this copy of the app needs to publish its newest rules.';
async function lbFriends(r) {
  if (!Social.on) return `<section class="card empty"><h2>See how your friends are doing</h2><p>${Cloud.s ? 'Turn on friends, then add people with their code.' : 'Sign in, then add people with their code.'}</p><div class="row">${btn('nav', Cloud.s ? 'Set up friends' : Cloud.on ? 'Sign in' : 'About accounts', Cloud.s ? 'friends' : 'me', 'go')}</div></section>`;
  const c = await api('card'), val = (x, wk) => lbBy === 'xp' ? (wk?.w === r.w ? Math.round(wk.xp || 0) : 0) : x[lbBy] || 0, rows = [{ you: true, name: shell.name || 'You', pfp: shell.pfp, level: c.level, streak: c.streak, v: val(c, c.week) }, ...[...new Set([...Social.friends.map(Social.other), ...(Social.party?.who || []).filter(u => u !== Social.me)])].map(u => Social.cards.get(u)).filter(x => x && !x.away && x.level).map(x => ({ ...x, v: val(x, x.wk) }))].sort((a, b) => b.v - a.v || b.level - a.level);
  return `${seg('lbby', Object.entries(LB).map(([k, v]) => [k, v[0]]), lbBy)}<section class="card">${leadList(rows, LB[lbBy][1])}</section>${rows.length < 2 ? `<p class="soft">Only you so far. ${btn('nav', 'Add a friend', 'friends', 'link')} to have someone to race.</p>` : ''}`;
}
async function lbAll(r) {
  if (!Cloud.s) return `<section class="card empty"><h2>The weekly board needs an account</h2><p>Your own weeks are still kept here, under You.</p><div class="row">${btn('nav', Cloud.on ? 'Sign in' : 'About accounts', 'me', 'go')}</div></section>`;
  let no = ''; try { await Board.push(true); await Board.load(); } catch (e) { if (e.message !== 'refused' && e.message !== 'offline') console.warn(e); no = e.message === 'refused' ? needsRules : 'No connection. Try again in a moment.'; }
  const me = Board.me(), rows = no ? [] : Board.rows.map(x => ({ ...x, you: x.id === me })), mine = r.weeks.at(-1).xp, out = Board.on && mine > 0 && !no && !rows.some(x => x.you);
  return `${no ? `<div class="info warn">${ic('info')}<p>${no}</p></div>` : ''}${Board.on ? '' : `<section class="card setr"><div><b>Join the weekly board</b><p class="soft">Everyone who uses ${ED.name} can see it. It shows a nickname you choose, your drawn picture, XP level, streak and XP this week. Never your real name, email, photo, answers or marks. You can leave at any time.</p></div>${btn('lbJoin', 'Join', '', 'go')}</section>`}
  ${no ? '' : rows.length ? `<section class="card">${leadList(rows, LB.xp[1], true)}${out ? `<ol class="lead"><li class="you gap"><span class="n">–</span>${me64(42)}<span class="t"><b>${esc(shell.soc.nick)} (you)</b><span class="cap">Not in the top 50 yet</span></span><span class="v num">${LB.xp[1](mine)}</span></li></ol>` : ''}</section>` : `<section class="card empty"><h2>Nobody yet this week</h2><p>${Board.on ? 'Earn some XP and you will be first.' : 'Join, earn some XP, and you will be first.'}</p></section>`}
  ${Board.on ? `<section class="card setr"><div><b>You are on the board as ${esc(shell.soc.nick)}</b><p class="soft">${mine ? '' : 'You appear once you earn XP this week. '}Leaving removes you straight away.</p></div><div class="row" style="margin:0">${btn('lbName', 'Change nickname')}${btn('lbLeave', 'Leave the board', '', 'sub')}</div></section>` : ''}`;
}
function lbYou(r) {
  const top = Math.max(1, ...r.weeks.map(w => w.xp)); return `<section class="card"><h2>Your last twelve weeks</h2><div class="weeks" role="img" aria-label="XP each week, oldest first: ${r.weeks.map(w => w.xp).join(', ')}">${r.weeks.map(w => `<div title="${w.ago ? plural(w.ago, 'week') + ' ago' : 'This week'}: ${w.xp} XP, ${plural(w.full, 'question')} fully right"><span class="num">${w.xp ? w.xp >= 10000 ? Math.round(w.xp / 1000) + 'k' : w.xp : ''}</span><i style="height:${Math.round(100 * w.xp / top)}%"></i></div>`).join('')}</div><p class="cap">XP each week. This week is on the right.</p></section>
  <section class="card"><h2>Your bests</h2>${r.bests.length ? `<dl class="bests">${r.bests.map(b => `<div><dt>${esc(b.t)}</dt><dd class="num">${esc(b.v)}</dd></div>`).join('')}</dl>` : '<p class="soft">Finish a practice set, a mock or a minigame, and your bests start here.</p>'}</section>`;
}
V.leaders = async () => {
  const r = await api('ranks'); lbWho ||= Social.on && Social.friends.length ? 'friends' : Cloud.s ? 'all' : 'you'; const body = lbWho === 'friends' ? await lbFriends(r) : lbWho === 'all' ? await lbAll(r) : lbYou(r);
  return { cls: 'thin', h: `<header class="top"><div><h1>Leaderboard</h1><p class="soft">A new week starts every Monday. ${plural(r.left, 'day')} left in this one.</p></div></header>${socTabs('leaders')}${seg('lbwho', [['friends', 'Friends'], ['all', 'Everyone'], ['you', 'You']], lbWho)}${body}` };
};
CHG.lbwho = async v => { lbWho = v; await again(); keep('lbwho', v); }; CHG.lbby = async v => { lbBy = v; await again(); keep('lbby', v); };
const nick = async (title, yes) => { const n = await askFor(title, 'Other students will see this, so use something that does not give away who you are.', 'Nickname', yes, 24, shell.soc.nick || ''); if (n) await api('soc', { k: 'nick', v: n }); return !!n; };
ACT.lbJoin = tryIt(async () => { if (!await nick('Choose a nickname', 'Join')) return; await api('soc', { k: 'all', v: true }); Board.got = 0; sfx('unlock'); await again(); }, needsRules);
ACT.lbName = tryIt(async () => { if (!await nick('Change your nickname', 'Use it')) return; const rest = () => Board.at + 11050 - Date.now(); if (rest() > 0) toast('The board will show your new nickname in a few seconds.'); while (rest() > 0) await wait(rest()); Board.got = 0; if (view === 'leaders') await again(); }, needsRules); // the database takes one change every ten seconds
ACT.lbLeave = tryIt(async () => { if (!await ask('Leave the board?', 'Your row is removed now. Your own weeks stay here.', 'Leave')) return; await Board.clear(); await api('soc', { k: 'all', v: false }); await again(); }, needsRules);
ACT.lbMore = tryIt(async u => { const r = Board.rows.find(x => x.id === u), v = await choose(esc(r.name), [['hide', 'Hide and block'], ['report', 'Report this nickname']]); if (v === 'hide') { await Social.block(u, r.name); Board.got = 0; await again(); } if (v === 'report') { await Social.report(u, 'Leaderboard nickname', r.name); toast('Report sent.'); } });
