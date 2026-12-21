// Profile pictures: drawn ones, a maker, and the student's own picture made small. The Rust side decides which are unlocked.
'use strict';
const FACES = (() => {
  const bgd = c => `<path fill="${c}" d="M0 0H64V64H0z"/>`, st = (d, c, w = 3, x = '') => `<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" ${x}/>`, fl = (d, c) => `<path d="${d}" fill="${c}"/>`, o = (x, y, r, c) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`, oo = (x, y, r, c, w = 3) => `<circle cx="${x}" cy="${y}" r="${r}" fill="none" stroke="${c}" stroke-width="${w}"/>`;
  const plot = (f, a, b, n = 60) => Array.from({ length: n + 1 }, (_, i) => { const [x, y] = f(a + (b - a) * i / n); return (i ? 'L' : 'M') + x.toFixed(1) + ' ' + y.toFixed(1); }).join(''), T = Math.PI * 2;
  return {
    limit: bgd('#16325c') + st('M6 20H58', '#7fb2e8', 1.8, 'stroke-dasharray="4 4"') + st('M11 56C15 34 26 25 58 23', '#ffd640', 4.5),
    pi: bgd('#f3c98b') + o(32, 33, 21, '#b5622a') + o(32, 33, 17, '#f7e2b5') + fl('M32 33L50.500 23A21 21 0 0 1 51.500 41Z', '#f3c98b') + st('M22 28H41M27 28C27 35 26 39 23 42M36 28V38C36 41 38 42 40 41', '#8c4216', 3),
    root: bgd('#0f6d5d') + st('M10 35L16 32L24 50L33 15H55', '#e9fff8', 4.5) + o(44, 34, 8, '#ffd27a'),
    sigma: bgd('#5b3fa8') + st('M46 20V15H19L35 32L19 49H46V44', '#fff', 5),
    orbit: bgd('#101a38') + [0, 60, 120].map(a => `<ellipse cx="32" cy="32" rx="23" ry="9" fill="none" stroke="#86a3d0" stroke-width="2" transform="rotate(${a} 32 32)"/>`).join('') + o(32, 32, 5, '#ffd640') + o(55, 32, 3, '#ff8fa6') + o(20.500, 12.100, 3, '#7fdc9f'),
    wave: bgd('#e4f1ff') + st('M4 32H60', '#9bb8dd', 1.8) + st(plot(t => [t * 56 + 4, 32 - 17 * Math.sin(t * T * 1.25)], 0, 1), '#c02b4d', 4.5),
    tri: bgd('#ffe9b8') + fl('M13 50H52L13 17Z', '#e0663c') + st('M13 42H21V50', '#fff', 2.500),
    cube: bgd('#d9eee4') + fl('M32 10L52 21L32 32L12 21Z', '#5fc295') + fl('M12 21L32 32V55L12 44Z', '#1f7a4b') + fl('M52 21L32 32V55L52 44Z', '#2f9c66'),
    owl: bgd('#2d2358') + fl('M14 17L22 21H42L50 17V40A18 18 0 0 1 14 40Z', '#c9a26b') + fl('M23 41A9 11 0 0 0 41 41Z', '#ead2a8') + o(24, 31, 8, '#fff') + o(40, 31, 8, '#fff') + o(25, 31, 3.600, '#2d2358') + o(39, 31, 3.600, '#2d2358') + fl('M29 37H35L32 42Z', '#ff9d3c'),
    robot: bgd('#cfe0f5') + fl('M15 12H49A3 3 0 0 1 52 15V49A3 3 0 0 1 49 52H15A3 3 0 0 1 12 49V15A3 3 0 0 1 15 12Z', '#38496b') + fl('M17 17H47V31H17Z', '#bfe8c9') + o(26, 24, 2.800, '#1c2740') + o(38, 24, 2.800, '#1c2740') + [[20, 38, '#8fa6cf'], [28, 38, '#8fa6cf'], [36, 38, '#8fa6cf'], [44, 38, '#ffb13c'], [20, 46, '#8fa6cf'], [28, 46, '#8fa6cf'], [36, 46, '#8fa6cf'], [44, 46, '#ffb13c']].map(b => o(b[0], b[1], 2.600, b[2])).join(''),
    bell: bgd('#fbe2e5') + fl(plot(t => [t * 60 + 2, 50 - 34 * Math.exp(-((t - .5) ** 2) * 22)], 0, 1) + 'L62 50Z', '#e27389') + st(plot(t => [t * 60 + 2, 50 - 34 * Math.exp(-((t - .5) ** 2) * 22)], 0, 1), '#8f1f3a', 3) + st('M32 16V50', '#8f1f3a', 1.800, 'stroke-dasharray="3 3"'),
    venn: bgd('#f5f1ff') + `<circle cx="25" cy="32" r="15" fill="#7a4fc0" fill-opacity=".75"/><circle cx="39" cy="32" r="15" fill="#f09a3e" fill-opacity=".75"/>` + oo(25, 32, 15, '#4d2f86', 2) + oo(39, 32, 15, '#4d2f86', 2),
    rose: bgd('#14302a') + st(plot(t => { const r = 25 * Math.cos(2 * t); return [32 + r * Math.cos(t), 32 + r * Math.sin(t)]; }, 0, T, 160), '#ff9ec7', 3) + o(32, 32, 3.500, '#ffd640'),
    golden: bgd('#3b2a12') + st('M8 46H56V16H8ZM37.500 16V46M37.500 34.500H56', '#b98b3c', 1.600) + st('M8 46A29.500 30 0 0 1 37.500 16A18.500 18.500 0 0 1 56 34.500A11.500 11.500 0 0 1 44.500 46A7 7 0 0 1 37.500 39', '#ffd98a', 3.600),
    star: bgd('#173b6d') + st(Array.from({ length: 8 }, (_, i) => { const a = -T / 4 + i * 3 * T / 7; return (i ? 'L' : 'M') + (32 + 25 * Math.cos(a)).toFixed(1) + ' ' + (33 + 25 * Math.sin(a)).toFixed(1); }).join('') + 'Z', '#ffd640', 2.800),
    flame: bgd('#2a1220') + fl('M33 8C36 20 51 25 49 41A17 17 0 0 1 15 41C15 32 20 28 23 21C25 27 27 29 30 30C33 23 30 15 33 8Z', '#ff7a2f') + fl('M33 29C34 36 41 38 40 46A8 8 0 0 1 24 46C24 41 28 38 29 35C31 37 32 37 33 29Z', '#ffd25c'),
    mobius: bgd('#e6f7f7') + fl('M8 32C8 18 24 16 32 28C40 40 48 40 48 32H58C58 50 38 52 30 38C24 28 18 28 18 32Z', '#00737d') + fl('M58 32C58 18 42 15 35 25L40 32C44 27 48 28 48 32ZM8 32C8 46 22 50 30 39L25 32C22 37 18 36 18 32Z', '#58c0c4'),
    gauss: bgd('#d8c9a8') + fl('M10 64C12 50 22 47 32 47S52 50 54 64Z', '#39414f') + o(32, 33, 12.500, '#f1cfae') + fl('M17 33C14 13 50 13 47 33C46 26 41 24 32 24S18 26 17 33Z', '#efeae0') + fl('M18 20C20 7 44 7 46 20C38 16 26 16 18 20Z', '#262c38') + o(27.500, 33, 1.500, '#333') + o(36.500, 33, 1.500, '#333') + st('M28.500 39.500Q32 41.500 35.500 39.500', '#8a5a3c', 1.800) + fl('M27 47L32 53L37 47L34 45H30Z', '#fff'),
    crown: bgd('#5a1235') + fl('M11 22L22 33L32 15L42 33L53 22L48 49H16Z', '#ffd24d') + o(11, 21, 3, '#fff1bf') + o(32, 14, 3, '#fff1bf') + o(53, 21, 3, '#fff1bf') + o(32, 42, 3, '#c02b4d') + o(23, 42, 2.300, '#2c62bd') + o(41, 42, 2.300, '#2c62bd'),
    turing: bgd('#10261f') + fl('M0 25H64V45H0Z', '#f3ead0') + st('M14 25V45M34 25V45M54 25V45', '#10261f', 2) + oo(24, 35, 4.600, '#10261f', 3) + st('M44 30V40M6 30V40M61 30V40', '#10261f', 3.200) + fl('M24 23L16 10H32Z', '#ffd640') + st('M24 10V4M16 54H48', '#ffd640', 3) + o(16, 54, 2.600, '#7fe0c3') + o(32, 54, 2.600, '#ff8fa6') + o(48, 54, 2.600, '#7fb2e8'),
    duo: bgd('#3a1d4f') + o(22, 38, 14, '#ffd640') + o(43, 38, 14, '#7fe0c3') + o(18, 36, 1.900, '#3a1d4f') + o(27, 36, 1.900, '#3a1d4f') + o(39, 36, 1.900, '#3a1d4f') + o(48, 36, 1.900, '#3a1d4f') + st('M17.500 42Q22.500 47 27.500 42M38.500 42Q43.500 47 48.500 42', '#3a1d4f', 2.400) + fl('M32.500 20C27 16 26 13.500 26 11.500A3.300 3.300 0 0 1 32.500 10A3.300 3.300 0 0 1 39 11.500C39 13.500 38 16 32.500 20Z', '#ff8fa6'),
    infinity: `<defs><linearGradient id="inf"><stop stop-color="#ffd640"/><stop offset=".5" stop-color="#ff7fa8"/><stop offset="1" stop-color="#7fb2e8"/></linearGradient></defs>` + bgd('#0d0b1c') + st('M32 32C37 24 41 20 47 20C54 20 58 26 58 32S54 44 47 44C41 44 37 40 32 32C27 24 23 20 17 20C10 20 6 26 6 32S10 44 17 44C23 44 27 40 32 32Z', 'url(#inf)', 5),
  };
})();
/** The backgrounds of the maker: plain, rings, grid, waves, rays, dots, triangles, a spiral. */
const PATTERN = ['', [8, 16, 24, 32, 40].map(r => `M${32 - r} 32a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0`).join(''), 'M0 8H64M0 24H64M0 40H64M0 56H64M8 0V64M24 0V64M40 0V64M56 0V64', [6, 19, 32, 45, 58].map(y => `M-4 ${y}q9 -10 18 0t18 0t18 0t18 0`).join(''), Array.from({ length: 12 }, (_, i) => `M32 32L${(32 + 48 * Math.cos(i * Math.PI / 6)).toFixed(1)} ${(32 + 48 * Math.sin(i * Math.PI / 6)).toFixed(1)}`).join(''), Array.from({ length: 25 }, (_, i) => `M${4 + i % 5 * 14} ${4 + Math.floor(i / 5) * 14}h.01`).join(''), 'M0 64L32 8L64 64M0 46L32 -10L64 46M0 28L32 -28L64 28M0 82L32 26L64 82', 'M32 32C32 26 41 26 41 33C41 44 24 44 23 32C22 16 49 14 51 33C53 56 14 60 12 32C10 4 60 0 62 34',
  // diagonal stripes, zigzags, plus signs, nested squares, hexagons, axes with a parabola, a rose, sunrise
  'M-8 24L24 -8M-8 44L44 -8M-8 64L64 -8M-8 84L84 -8M12 84L84 12M32 84L84 32M52 84L84 52', [8, 22, 36, 50, 64].map(y => `M-4 ${y}l9 -8l9 8l9 -8l9 8l9 -8l9 8l9 -8l9 8`).join(''), Array.from({ length: 16 }, (_, i) => { const x = 8 + i % 4 * 16, y = 8 + Math.floor(i / 4) * 16; return `M${x - 3.5} ${y}h7M${x} ${y - 3.5}v7`; }).join(''), [6, 13, 20, 27].map(k => `M${k} ${k}H${64 - k}V${64 - k}H${k}Z`).join(''),
  [[32, 32], [32, 8], [32, 56], [11, 20], [11, 44], [53, 20], [53, 44]].map(([x, y]) => `M${x - 14} ${y}l7 -12h14l7 12l-7 12h-14z`).join(''), 'M6 50H58M16 58V6M22 10Q37 78 54 8', Array.from({ length: 121 }, (_, i) => { const t = i * Math.PI / 60, q = 29 * Math.cos(3 * t); return `${i ? 'L' : 'M'}${(32 + q * Math.cos(t)).toFixed(1)} ${(32 + q * Math.sin(t)).toFixed(1)}`; }).join(''), [12, 22, 32, 42, 52, 62].map(q => `M${32 - q} 64a${q} ${q} 0 0 1 ${2 * q} 0`).join('')];
const TYPE = ['"Asymptote Math","Cambria Math",serif', '"Bahnschrift","Segoe UI",system-ui,sans-serif', 'Georgia,"Times New Roman",serif', '"Cascadia Mono",Consolas,monospace'], TYPES = ['Maths', 'Plain', 'Book', 'Code'], WASH = ['One colour', 'Corner to corner', 'Top to bottom', 'From the middle'], FRAMES = ['None', 'Line', 'Double', 'Dots', 'Dashes', 'Axis marks'];
/** A made picture with every field the kind of thing it should be, whoever it came from. Fields at their usual setting may be missing. */
function cleanMade(p) { const hex = (c, d) => /^#[0-9a-f]{6}$/i.test(c) ? c : d, n = (v, lo, hi, d) => Number.isFinite(+v) && v !== null && v !== '' ? Math.max(lo, Math.min(hi, Math.round(+v))) : d; return { k: 'made', s: [...String(p.s ?? '')].slice(0, 3).join(''), a: hex(p.a, '#888888'), b: hex(p.b, '#888888'), c: hex(p.c, '#ffffff'), p: n(p.p, 0, PATTERN.length - 1, 0), a2: hex(p.a2, '#2c62bd'), g: n(p.g, 0, 3, 0), o: hex(p.o, ''), z: n(p.z, 40, 180, 100), r: n(p.r, -180, 180, 0), t: n(p.t, 0, 3, 0), w: n(p.w, 1, 9, 3), d: n(p.d, 10, 100, 100), f: n(p.f, 0, 5, 0), fc: hex(p.fc, '#ffffff') }; }
let faceId = 0;
function madeSVG(q) {
  const p = cleanMade(q), id = 'mg' + ++faceId, n = [...p.s].length, size = ([0, 40, 28, 21][n] || 21) * p.z / 100, stops = `<stop stop-color="${p.a}"/><stop offset="1" stop-color="${p.a2}"/>`, wash = p.g === 3 ? `<defs><radialGradient id="${id}" cx=".5" cy=".5" r=".55">${stops}</radialGradient></defs>` : p.g ? `<defs><linearGradient id="${id}" x2="${p.g === 1 ? 1 : 0}" y2="1">${stops}</linearGradient></defs>` : '';
  const ring = (r, w, x = '') => `<circle cx="32" cy="32" r="${r}" fill="none" stroke="${p.fc}" stroke-width="${w}" ${x}/>`, frame = ['', ring(30, 4), ring(30.7, 2.6) + ring(26, 1.8), ring(28.600, 3.200, 'stroke-linecap="round" stroke-dasharray=".01 7.487"'), ring(29.500, 4, 'stroke-dasharray="11.585 3.862"'), ring(31.200, 1.600) + ring(28, 6, 'stroke-dasharray="1.6 13.06" stroke-dashoffset=".8"')][p.f];
  return `<svg viewBox="0 0 64 64" aria-hidden="true">${wash}<path fill="${p.g ? `url(#${id})` : p.a}" d="M0 0H64V64H0z"/><path d="${PATTERN[p.p]}" fill="none" stroke="${p.b}" stroke-opacity="${p.d / 100}" stroke-width="${p.p === 5 ? p.w * 2 : p.w}" stroke-linecap="round" stroke-linejoin="round"/>${frame}<text x="32" y="${(32 + size * (n > 1 ? .32 : .325)).toFixed(1)}" text-anchor="middle" style="font-family:${esc(TYPE[p.t])}" font-size="${size}" fill="${p.c}"${p.r ? ` transform="rotate(${p.r} 32 32)"` : ''}${p.o ? ` stroke="${p.o}" stroke-width="${(size * .14).toFixed(1)}" paint-order="stroke" stroke-linejoin="round"` : ''}>${esc(p.s)}</text></svg>`;
}
/** A profile picture as HTML. Everything from a save is checked by the Rust side before it is stored, and escaped here. */
function face(p, size = 40) {
  const k = p?.k; let h; if (k === 'pic' && /^data:image\/(webp|jpeg|png);base64,[\w+/=]+$/.test(p.d)) h = `<img src="${p.d}" alt="">`; else if (k === 'made') h = madeSVG(p); else h = `<svg viewBox="0 0 64 64" aria-hidden="true">${FACES[p?.id] || FACES.limit}</svg>`;
  return `<span class="pfp" style="--s:${size}px">${h}</span>`;
}
/** A picture written as text, back as a file. */
const blobOf = d => { const i = d.indexOf(','); return new Blob([Uint8Array.from(atob(d.slice(i + 1)), c => c.charCodeAt(0))], { type: d.slice(5, d.indexOf(';')) }); };
/** Cut a picture to a square and make it small enough to travel with the save. See-through pictures stay see-through. */
async function fitPicture(file, size = 192, limit = 110000) {
  const b = await createImageBitmap(file), s = Math.min(b.width, b.height); let g = null;
  const draw = (n, fill) => { const c = document.createElement('canvas'); c.width = c.height = n; g = c.getContext('2d', { willReadFrequently: true }); g.imageSmoothingQuality = 'high'; if (fill) { g.fillStyle = fill; g.fillRect(0, 0, n, n); } g.drawImage(b, (b.width - s) / 2, (b.height - s) / 2, s, s, 0, 0, n, n); return c; };
  try {
    const c = draw(size), clear = g.getImageData(0, 0, size, size).data.some((v, i) => i % 4 === 3 && v < 250), ok = d => d.length < limit && d;
    if (clear || file.type === 'image/png') { const d = ok(c.toDataURL('image/png')); if (d) return d; }
    if (clear) { for (const q of [.9, .75, .5]) { const d = c.toDataURL('image/webp', q); if (d.startsWith('data:image/webp') && ok(d)) return d; } for (const k of [.75, .5]) { const d = ok(draw(Math.round(size * k)).toDataURL('image/png')); if (d) return d; } }
    const j = draw(size, '#fff'); for (const q of [.88, .72, .5]) { const d = ok(j.toDataURL('image/jpeg', q)); if (d) return d; } throw new Error('too large');
  } finally { b.close(); }
}

// ---------------------------------------------------------------- saying hello
/** Greetings for each part of the day. {n} is the student's name, and is left out with the comma before it if there is none. */
const HELLO = {
  morning: ['Good morning, {n}', 'Morning, {n}', 'Rise and shine, {n}', 'Bright and early, {n}', 'Up with the sun, {n}', 'Fresh page, {n}', 'Top of the morning, {n}', 'Hello, early bird', 'The day starts here, {n}', 'Morning, {n}. Kettle on?', 'New day, new domain, {n}', 'Wakey wakey, {n}'],
  afternoon: ['Good afternoon, {n}', 'Afternoon, {n}', 'Back for more, {n}?', 'Halfway round the clock, {n}', 'Hello again, {n}', 'Lunch done, {n}?', 'Nice to see you, {n}', 'Right on time, {n}', 'Perfect time for a proof, {n}', 'Afternoon, {n}. Shall we?', 'Peak of the parabola, {n}', 'The sun’s past its maximum, {n}'],
  evening: ['Good evening, {n}', 'Evening, {n}', 'Settling in, {n}?', 'Golden hour, {n}', 'Winding down, {n}?', 'One before dinner, {n}?', 'Lamps on, {n}', 'A quiet evening with calculus, {n}?', 'Evening, {n}. The board is yours', 'Good to have you back, {n}', 'Sunset, then substitution, {n}', 'Cosy weather for vectors, {n}'],
  late: ['Late night, {n}?', 'Still up, {n}?', 'Burning the midnight oil, {n}?', 'Night owl mode, {n}', 'The stars are out, {n}', 'Can’t sleep, {n}?', 'Moonlit maths, {n}?', 'Just one more, {n}?', 'Quiet, isn’t it, {n}?', 'The witching hour, {n}', 'Past your bedtime, {n}?', 'Approaching midnight, {n}. Never quite reaching it'],
};
const ASIDE = {
  morning: ['Three fresh quests are waiting.', 'A warm-up question goes well with breakfast.', 'Your gradient today: positive.', 'Start small. Epsilon small.', 'The first line of working is the hardest.', 'Today is differentiable everywhere.'],
  afternoon: ['A good hour for a mixed set.', 'Tea, biscuit, binomial expansion.', 'Keep the momentum. Conserve it, even.', 'Show your working and your snacks.', 'One section now is one less later.', 'Somewhere, a curve is nearing its asymptote.'],
  evening: ['A short set still counts towards your streak.', 'Let today converge nicely.', 'The lo-fi was made for this.', 'Tidy up one weak topic, then rest.', 'Integrate the day. Don’t forget the + c.', 'Finish a quest before it resets.'],
  late: ['One question, then sleep. That’s the theorem.', 'Rest is part of the method.', 'Tomorrow’s you would like some sleep too.', 'Your streak is safe. Your alarm is not.', 'Even limits have limits.', 'Great proofs have been found at this hour. So have silly mistakes.'],
};
const partOfDay = (h = new Date().getHours()) => h < 5 || h >= 22 ? 'late' : h < 12 ? 'morning' : h < 17 ? 'afternoon' : 'evening';
const hello = { part: '', name: null, until: 0, a: '', b: '', last: '' };
/** A greeting and a passing thought. It keeps still for a while, so going back to the title screen does not shuffle it. */
function greet() {
  const p = partOfDay(), one = (l, not) => { const o = l.filter(x => x !== not); return o[Math.floor(Math.random() * o.length)]; };
  if (p !== hello.part || Date.now() > hello.until) { hello.last = hello.raw; hello.raw = one(HELLO[p], hello.last); hello.b = one(ASIDE[p], hello.b); hello.part = p; hello.until = Date.now() + 900000; }
  const n = shell.name?.trim(), t = n ? hello.raw.replace('{n}', n) : hello.raw.replace(/, \{n\}/, ''), end = /[?.!]$/.test(t) ? '' : '.'; return `<p class="hello"><b>${esc(t + end)}</b> <span>${esc(hello.b)}</span></p>`;
}