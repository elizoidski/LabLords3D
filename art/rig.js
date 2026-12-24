// Portrait rig: builds a 640 x 800 graphic-novel portrait as SVG.
// The head is centred on (0, 0) inside the figure group: crown about -165, eyes -5, mouth 98, chin about 155.
const INK = '#0b0810';
const hex = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const mix = (a, b, k) => { const x = hex(a), y = hex(b); return '#' + x.map((v, i) => Math.round(v + (y[i] - v) * k).toString(16).padStart(2, '0')).join(''); };
const dark = (a, k) => mix(a, '#0a0614', k), lite = (a, k) => mix(a, '#ffffff', k);

/** Filled shape with an ink line. */
const p = (d, fill, o = {}) => `<path d="${d}" fill="${fill}" stroke="${o.s ?? INK}" stroke-width="${o.w ?? 5}" stroke-linejoin="round" stroke-linecap="round" ${o.f ? `filter="url(#${o.f})"` : ''} ${o.x ?? ''}/>`;
/** Shape without a line. */
const n = (d, fill, x = '') => `<path d="${d}" fill="${fill}" ${x}/>`;
/** Just a line. */
const l = (d, w = 5, col = INK, x = '') => `<path d="${d}" fill="none" stroke="${col}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" ${x}/>`;
const el = (cx, cy, rx, ry, fill, x = '') => `<ellipse cx="${cx}" cy="${cy}" rx="${rx}" ry="${ry}" fill="${fill}" ${x}/>`;
/** The same markup on both sides of the face. */
const both = f => f + `<g transform="scale(-1 1)">${f}</g>`;
const glow = (s, x = '') => `<g filter="url(#glow)" ${x}>${s}</g>`;

function headPath(h) {
  const { w, ck, j, ch, cy } = h;
  const half = s => `C ${s * w * .66} -168, ${s * w} -128, ${s * w} -55 C ${s * w} -15, ${s * ck} 0, ${s * ck} 25 C ${s * ck} 58, ${s * j} 82, ${s * j} 100 C ${s * (j - 4)} 124, ${s * (ch + 18)} ${cy}, ${s * ch} ${cy}`;
  // left half has to run backwards, so it is written out
  return `M 0 -168 ${half(1)} L ${-ch} ${cy} C ${-(ch + 18)} ${cy}, ${-(j - 4)} 124, ${-j} 100 C ${-j} 82, ${-ck} 58, ${-ck} 25 C ${-ck} 0, ${-w} -15, ${-w} -55 C ${-w} -128, ${-w * .66} -168, 0 -168 Z`;
}

/** One eye, drawn for the right-hand side; `m` is -1 for the left. */
function eye(e, m, blink, sh) {
  const x = m * (e.x ?? 49), y = e.y ?? -4, w = e.w ?? 27, o = blink ? 1 : (e.o ?? 11), t = (e.tilt ?? 3), iris = m < 0 ? e.iris : (e.iris2 ?? e.iris);
  const id = `ey${m < 0 ? 'l' : 'r'}`;
  const up = `M ${-w} ${t} C ${-w * .5} ${-o * 1.25}, ${w * .45} ${-o * 1.35 - t}, ${w} ${-t}`;
  const shape = `${up} C ${w * .5} ${o * .95}, ${-w * .4} ${o * 1.1}, ${-w} ${t} Z`;
  const look = e.look ?? 0;
  let s = `<g transform="translate(${x} ${y}) scale(${m} 1)">`;
  if (e.shadow) s += n(`M ${-w - 3} ${t} C ${-w * .5} ${-o * 2.6 - 6}, ${w * .7} ${-o * 2.6 - 10}, ${w + 14} ${-t - 12} L ${w} ${-t} Z`, e.shadow, 'opacity=".85"');
  if (blink) {
    s += l(`M ${-w} ${t} C ${-w * .4} ${9}, ${w * .5} ${7}, ${w} ${-t}`, 6);
  } else {
    s += `<clipPath id="${id}"><path d="${shape}"/></clipPath>` + n(shape, m > 0 ? mix('#f4ecdf', sh, .42) : '#f7f0e4');
    s += `<g clip-path="url(#${id})">` + el(m * look, -1, e.r ?? 11, e.r ?? 11, iris) + el(m * look, -1, (e.r ?? 11) * .5, (e.r ?? 11) * .5, INK)
      + l(`M ${m * look - (e.r ?? 11)} -1 a ${e.r ?? 11} ${e.r ?? 11} 0 1 0 ${2 * (e.r ?? 11)} 0 a ${e.r ?? 11} ${e.r ?? 11} 0 1 0 ${-2 * (e.r ?? 11)} 0`, 2.5)
      + n(`M ${-w} -30 H ${w} V ${-o * .35} H ${-w} Z`, sh, 'opacity=".35"') + `</g>`;
    s += el(m * look - 4 * m, -5, 3.4, 3.4, '#fff');
    s += l(up, e.lid ?? 7) + l(`M ${-w * .5} ${o * .85 + 1} C 0 ${o + 2}, ${w * .5} ${o * .7}, ${w * .85} ${o * .2}`, 2.5);
    if (e.crease !== 0) s += l(`M ${-w * .7} ${-o - 5} C ${-w * .2} ${-o - 11}, ${w * .5} ${-o - 12 - t}, ${w} ${-t - 9}`, 2.5);
  }
  if (e.wing) s += n(`M ${w - 8} ${-t - 5} L ${w + 17} ${-t - 13} L ${w} ${-t + 4} Z`, INK);
  if (e.bags) s += l(`M ${-w * .7} ${o + 9} C ${-4} ${o + 17}, ${w * .5} ${o + 14}, ${w * .8} ${o + 6}`, 3, sh);
  return s + '</g>';
}

/** Mouth shapes. `open` is the talking frame. */
function mouth(q, open, skin, sh) {
  const y = q.y ?? 99, w = q.w ?? 38, up = q.smile ?? 0, sk = q.skew ?? 0;
  const lip = q.lip ?? mix(skin, '#7a2230', .38), low = lite(lip, .12);
  const L = `${-w} ${y - up + sk}`, R = `${w} ${y - up - sk}`;
  if (open) {
    const d = q.big ?? 24;
    const hole = `M ${L} C ${-w * .4} ${y - 9}, ${w * .4} ${y - 9}, ${R} C ${w * .7} ${y + d}, ${-w * .7} ${y + d}, ${L} Z`;
    let s = `<clipPath id="mo"><path d="${hole}"/></clipPath>` + p(hole, '#3a0a16', { w: 5 });
    s += `<g clip-path="url(#mo)">` + n(`M ${-w} ${y - 20} H ${w} V ${y + 4} C ${w * .4} ${y + 7}, ${-w * .4} ${y + 7}, ${-w} ${y + 4} Z`, '#f6efe0') + el(4, y + d, w * .55, d * .55, '#b23a48')
      + (q.gap ? n(`M 6 ${y - 14} h 11 v 24 h -11 Z`, '#3a0a16') : '') + (q.gold ? n(`M -16 ${y - 14} h 12 v 20 h -12 Z`, '#f2c23a') : '') + `</g>`;
    if (q.full) s += p(`M ${L} C ${-w * .5} ${y - 17}, -9 ${y - 17}, 0 ${y - 11} C 9 ${y - 17}, ${w * .5} ${y - 17}, ${R} C ${w * .4} ${y - 8}, ${-w * .4} ${y - 8}, ${L} Z`, lip, { w: 3 }) + l(`M ${-w * .6} ${y + d * .78} C ${-w * .3} ${y + d * 1.12}, ${w * .3} ${y + d * 1.12}, ${w * .6} ${y + d * .78}`, 9, low);
    return s + l(`M ${-w * .4} ${y + d + 9} C -6 ${y + d + 14}, 8 ${y + d + 14}, ${w * .4} ${y + d + 9}`, 4, sh);
  }
  let s = '';
  if (q.grin) {
    const g = q.grin, d = `M ${L} C ${-w * .4} ${y - 1}, ${w * .4} ${y - 1}, ${R} C ${w * .6} ${y + g}, ${-w * .6} ${y + g}, ${L} Z`;
    s += `<clipPath id="mg"><path d="${d}"/></clipPath>` + p(d, '#f8f2e4', { w: 5 }) + `<g clip-path="url(#mg)">`;
    for (let i = -4; i <= 4; i++) s += l(`M ${i * w * .22} ${y - 12} V ${y + g}`, 2, '#b8a890');
    if (q.gap) s += n(`M 6 ${y - 14} h 11 v 40 h -11 Z`, '#3a0a16');
    if (q.gold) s += n(`M ${-w * .44} ${y - 14} h ${w * .22} v 40 h ${-w * .22} Z`, '#f2c23a');
    s += `</g>` + l(`M ${-w - 7} ${y - up + sk - 6} Q ${-w - 2} ${y - up + sk + 2} ${-w} ${y - up + sk}`, 4) + l(`M ${w + 7} ${y - up - sk - 6} Q ${w + 2} ${y - up - sk + 2} ${w} ${y - up - sk}`, 4);
  } else if (q.full) {
    s += n(`M ${L} C ${-w * .5} ${y - 13}, -9 ${y - 14}, 0 ${y - 8} C 9 ${y - 14}, ${w * .5} ${y - 13}, ${R} C ${w * .3} ${y + 2}, ${-w * .3} ${y + 2}, ${L} Z`, dark(lip, .22));
    s += n(`M ${L} C ${-w * .3} ${y + 1}, ${w * .3} ${y + 1}, ${R} C ${w * .55} ${y + 19}, ${-w * .55} ${y + 19}, ${L} Z`, low) + el(-10, y + 9, 9, 3, lite(low, .45), 'opacity=".8"');
    s += l(`M ${L} C ${-w * .35} ${y + 1}, -7 ${y - 2}, 0 ${y + 1} C 7 ${y - 2}, ${w * .35} ${y + 1}, ${R}`, 4);
  } else {
    s += l(`M ${L} C ${-w * .35} ${y + 2}, ${w * .35} ${y + 2}, ${R}`, 6) + l(`M ${-w * .45} ${y + 15} C -6 ${y + 20}, 8 ${y + 20}, ${w * .45} ${y + 14}`, 4, sh);
  }
  return s;
}

function face(c, f) {
  const h = { w: 100, ck: 102, j: 78, ch: 30, cy: 156, ...c.head }, skin = c.skin, sh = c.shade ?? mix(mix(skin, '#3a1238', .5), c.col, .08), hi = lite(skin, .28);
  const H = headPath(h);
  let s = '';
  // ears
  if (!c.noEars) s += [-1, 1].map(m => p(`M ${m * (h.w - 4)} -22 C ${m * (h.w + 24)} -36, ${m * (h.w + 24)} 6, ${m * (h.ck + 8)} 34 C ${m * h.ck} 42, ${m * (h.ck - 6)} 34, ${m * (h.ck - 8)} 24 Z`, m > 0 ? sh : skin) + l(`M ${m * (h.w + 9)} -12 C ${m * (h.w + 12)} 0, ${m * (h.w + 6)} 10, ${m * (h.w + 2)} 16`, 3, m > 0 ? dark(sh, .4) : sh)).join('');
  s += `<clipPath id="hd"><path d="${H}"/></clipPath>` + n(H, skin) + `<g clip-path="url(#hd)">`;
  // light planes on the near side
  s += n(`M -70 -150 C -96 -110, -94 -70, -80 -50 C -60 -62, -34 -62, -22 -56 C -20 -96, -30 -130, -70 -150 Z`, hi, 'opacity=".55"');
  s += n(`M -92 26 C -78 14, -52 18, -40 28 C -44 48, -58 60, -70 66 C -84 56, -90 44, -92 26 Z`, hi, 'opacity=".6"');
  // hard shadow down the far side, leaving a triangle of light on the cheek
  s += `<path fill-rule="evenodd" fill="${sh}" d="M 36 -175 C 56 -124, 52 -82, 32 -52 C 10 -42, 8 -12, 9 18 L 25 56 C 14 68, 6 70, 2 70 L 7 85 L 4 112 C 26 122, 24 144, 4 ${h.cy + 12} L 170 ${h.cy + 12} L 170 -175 Z M 34 24 L 84 15 C 82 42, 66 66, 50 76 C 40 62, 34 42, 34 24 Z"/>`;
  s += n(`M 60 -175 C 92 -120, 88 -40, ${h.w - 2} 30 C ${h.ck - 6} 80, ${h.j - 10} 120, 40 ${h.cy + 10} L 170 ${h.cy + 10} L 170 -175 Z`, dark(sh, .32));
  // brow and socket on the near side, under the nose, under the lip
  s += n(`M -88 -32 C -66 -46, -34 -42, -14 -30 L -11 4 C -22 -14, -56 -20, -88 -8 Z`, sh, 'opacity=".62"');
  s += n(`M -26 66 C -12 74, 6 72, 14 66 L 10 82 C -4 84, -16 80, -26 66 Z`, sh, 'opacity=".8"');
  if (c.gaunt) s += n(`M ${-h.ck - 5} 30 C -84 46, -64 60, -46 92 C -54 104, -58 118, -62 130 L -120 130 Z`, sh, 'opacity=".8"');
  if (c.stubble) s += n(`M ${-h.ck - 5} 44 C -84 70, -62 72, -46 82 C -20 70, 20 70, 46 82 C 66 72, 84 70, ${h.ck + 5} 44 L 120 190 L -120 190 Z`, dark(c.stubble, .1), 'opacity=".34"');
  s += c.paint ?? '';
  s += '</g>' + l(H, 6);
  // nose
  const N = { w: 25, y: 58, ...c.nose };
  s += l(`M 10 -26 C 6 0, 12 22, ${N.w - 5} ${N.y - 14} C ${N.w + 6} ${N.y - 4}, ${N.w + 2} ${N.y + 10}, ${N.w - 9} ${N.y + 9}`, 4.5)
    + l(`M ${-N.w + 1} ${N.y - 6} C ${-N.w - 5} ${N.y + 5}, ${-N.w + 2} ${N.y + 12}, ${-N.w + 9} ${N.y + 8} C -8 ${N.y + 5}, -6 ${N.y + 15}, 2 ${N.y + 14} C 8 ${N.y + 14}, 9 ${N.y + 8}, ${N.w - 9} ${N.y + 9}`, 4.5)
    + n(`M -9 -22 C -13 6, -13 30, -10 46 C -4 48, 2 46, 3 40 C 0 20, 0 -4, 1 -24 Z`, hi, 'opacity=".75"');
  // eyes and brows
  if (c.eyes) {
    s += eye(c.eyes, -1, f === 'blink', sh) + eye(c.eyes, 1, f === 'blink', sh);
    const b = { y: -39, t: 12, a: 0, col: '#1a1214', x: 0, ...c.brow };
    s += [-1, 1].map(m => { const r = m > 0 ? (b.raise ?? 0) : 0; return n(`M ${m * (17 + b.x)} ${b.y + b.a * .5 + 6 - r} C ${m * 38} ${b.y - 9 - r}, ${m * 62} ${b.y - 13 - b.a * .4 - r}, ${m * 88} ${b.y - b.a * .8 + 4 - r} C ${m * 66} ${b.y - 13 + b.t * .75 - b.a * .4 - r}, ${m * 40} ${b.y + b.t - 6 - r}, ${m * (18 + b.x)} ${b.y + b.a * .5 + b.t + 5 - r} Z`, b.col, `stroke="${INK}" stroke-width="2.5" stroke-linejoin="round"`); }).join('');
    if (b.a > 6) s += l(`M -7 -34 C -9 -26, -9 -22, -6 -16`, 3.5, sh) + l(`M 8 -36 C 9 -28, 8 -24, 6 -18`, 3.5, dark(sh, .4));
  }
  if (c.lines) s += l('M -36 66 C -50 78, -54 92, -52 106', 3.5, sh) + l('M 38 66 C 52 78, 56 92, 54 106', 3.5, dark(sh, .45)) + (c.lines > 1 ? l('M -52 -84 C -26 -92, 6 -92, 26 -86', 3, sh) + l('M -44 -102 C -22 -108, 2 -108, 18 -104', 3, sh) : '');
  if (c.mouth) s += mouth(c.mouth, f === 'talk', skin, sh);
  return s;
}

/** Neck and shoulders. `sw` is the shoulder half-width, `nw` the neck's. */
function body(c) {
  const b = { sw: 235, nw: 58, top: 212, drop: 60, ...c.body }, sh = c.shade ?? mix(mix(c.skin, '#3a1238', .5), c.col, .08);
  const neck = `M ${-b.nw} 60 C ${-b.nw + 4} 130, ${-b.nw - 2} 180, ${-b.nw - 40} ${b.top + 10} L 0 330 L ${b.nw + 40} ${b.top + 10} C ${b.nw + 2} 180, ${b.nw - 4} 130, ${b.nw} 60 Z`;
  let s = p(neck, c.skin) + `<clipPath id="nk"><path d="${neck}"/></clipPath><g clip-path="url(#nk)">` + n(`M -90 90 C -50 176, 10 186, 30 174 C 24 220, 20 260, 0 340 L 160 340 L 160 60 L -90 60 Z`, sh) + n(`M -90 80 C -40 160, 30 168, 90 90 V 60 H -90 Z`, dark(sh, .5)) + `</g>` + l(`M -36 200 C -26 226, -14 244, -4 250`, 4, sh) + l(`M 38 200 C 28 226, 16 244, 8 250`, 4, dark(sh, .4));
  return s;
}
const shoulders = (b, fill, f = 'cel') => { const q = { sw: 235, nw: 58, top: 212, drop: 60, ...b }; return p(`M ${-q.nw - 8} ${q.top - 20} C ${-q.nw - 50} ${q.top + 12}, ${-q.sw + 40} ${q.top + 26}, ${-q.sw} ${q.top + q.drop} C ${-q.sw - 34} ${q.top + 110}, ${-q.sw - 44} 400, ${-q.sw - 50} 500 L ${q.sw + 50} 500 C ${q.sw + 44} 400, ${q.sw + 34} ${q.top + 110}, ${q.sw} ${q.top + q.drop} C ${q.sw - 40} ${q.top + 26}, ${q.nw + 50} ${q.top + 12}, ${q.nw + 8} ${q.top - 20} C ${q.nw + 6} ${q.top + 50}, 30 ${q.top + 110}, 0 ${q.top + 150} C -30 ${q.top + 110}, ${-q.nw - 6} ${q.top + 50}, ${-q.nw - 8} ${q.top - 20} Z`, fill, { f }); };

function backdrop(c) {
  const a = c.col, b = c.col2 ?? '#ff3d9a', bg = c.bg ?? 'rays';
  const r = s => { const x = Math.sin(s * 127.1 + (c.seed ?? 1) * 31.7) * 43758.5453; return x - Math.floor(x); };
  let s = `<rect width="640" height="800" fill="url(#bg)"/>`;
  if (bg === 'rays') for (let i = 0; i < 18; i++) { const t = i * 20 * Math.PI / 180, u = t + 9 * Math.PI / 180; s += n(`M 320 330 L ${320 + 900 * Math.cos(t)} ${330 + 900 * Math.sin(t)} L ${320 + 900 * Math.cos(u)} ${330 + 900 * Math.sin(u)} Z`, a, 'opacity=".2"'); }
  if (bg === 'bars') for (let i = 0; i < 9; i++) s += n(`M ${-120 + i * 110} 0 h ${30 + r(i) * 40} l -190 800 h ${-30 - r(i) * 40} Z`, i % 3 ? a : b, 'opacity=".2"');
  if (bg === 'grid') { for (let i = 0; i <= 16; i++) s += l(`M ${i * 40} 0 V 800`, 2, a, 'opacity=".22"') + l(`M 0 ${i * 50} H 640`, 2, a, 'opacity=".22"'); for (let i = 0; i < 26; i++) s += `<rect x="${Math.floor(r(i) * 16) * 40}" y="${Math.floor(r(i + 40) * 16) * 50}" width="40" height="50" fill="${i % 4 ? a : b}" opacity="${.1 + r(i + 80) * .3}"/>`; }
  if (bg === 'smoke') for (let i = 0; i < 7; i++) s += l(`M ${r(i) * 640} 820 C ${r(i + 9) * 640} 600, ${r(i + 19) * 640} 420, ${r(i + 29) * 640} -20`, 40 + r(i + 39) * 60, i % 2 ? a : b, 'opacity=".12"');
  // a big sign behind the head
  const ring = { circle: el(320, 318, 238, 238, a, 'opacity=".9"'), halo: el(320, 300, 226, 226, 'none', `stroke="${a}" stroke-width="26" opacity=".95"`), diamond: n('M 320 28 L 600 318 L 320 608 L 40 318 Z', a, 'opacity=".9"'), hex: n('M 320 50 L 556 184 V 452 L 320 586 L 84 452 V 184 Z', a, 'opacity=".9"'), tri: n('M 320 20 L 640 590 H 0 Z', a, 'opacity=".9"'), split: n('M 60 60 H 580 L 460 600 H 60 Z', a, 'opacity=".88"') }[c.sign ?? 'circle'];
  s += ring + `<rect width="640" height="800" fill="url(#dots)" mask="url(#fade)"/>`;
  // rooftops with a few lit windows
  let x = -10, i = 0;
  while (x < 650) { const w = 46 + r(i + 200) * 60, h = 110 + r(i + 300) * 190; s += `<rect x="${x}" y="${800 - h}" width="${w}" height="${h}" fill="${dark(a, .86)}"/>`; for (let k = 0; k < 9; k++) if (r(i * 13 + k) < .4) s += `<rect x="${x + 8 + (k % 3) * (w - 16) / 3}" y="${812 - h + Math.floor(k / 3) * 26}" width="7" height="11" fill="${k % 2 ? b : a}" opacity=".85"/>`; x += w; i++; }
  for (let k = 0; k < 26; k++) { const t = r(k + 500) * 6.28, d = 230 + r(k + 600) * 130, z = 1.5 + r(k + 700) ** 3 * 13; s += el(320 + Math.cos(t) * d, 310 + Math.sin(t) * d, z, z, k % 3 ? a : b); }
  return s;
}

function portrait(c, frame = '') {
  const a = c.col, b = c.col2 ?? '#ff3d9a', y = c.y ?? 372, k = c.k ?? 1.14;
  const band = (id, sx, sy, sc, so, hx, hy, ho) => `<filter id="${id}" x="-20%" y="-20%" width="140%" height="140%" color-interpolation-filters="sRGB"><feOffset in="SourceAlpha" dx="${sx}" dy="${sy}" result="o"/><feComposite in="SourceAlpha" in2="o" operator="out" result="e"/><feFlood flood-color="${sc}" flood-opacity="${so}"/><feComposite in2="e" operator="in" result="S"/><feOffset in="SourceAlpha" dx="${hx}" dy="${hy}" result="o2"/><feComposite in="SourceAlpha" in2="o2" operator="out" result="e2"/><feFlood flood-color="#fff" flood-opacity="${ho}"/><feComposite in2="e2" operator="in" result="H"/><feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="S"/><feMergeNode in="H"/></feMerge></filter>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="800" viewBox="0 0 640 800"><defs>
  <radialGradient id="bg" cx=".5" cy=".4" r=".85"><stop offset="0" stop-color="${mix(a, '#160a24', .35)}"/><stop offset=".55" stop-color="${mix(a, '#120820', .74)}"/><stop offset="1" stop-color="#0a0612"/></radialGradient>
  <linearGradient id="fg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff"/><stop offset=".25" stop-color="#777"/><stop offset=".55" stop-color="#000"/></linearGradient>
  <linearGradient id="floor" x1="0" y1="0" x2="0" y2="1"><stop offset=".62" stop-color="#07040c" stop-opacity="0"/><stop offset="1" stop-color="#07040c" stop-opacity=".86"/></linearGradient>
  <mask id="fade"><rect width="640" height="800" fill="url(#fg)"/></mask>
  <pattern id="dots" width="16" height="16" patternUnits="userSpaceOnUse" patternTransform="rotate(35)"><circle cx="8" cy="8" r="4.4" fill="${INK}" opacity=".55"/></pattern>
  <filter id="glow" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="11" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
  ${band('cel', -26, -10, '#0a0420', .5, 9, 7, .2)}${band('celS', -11, -5, '#0a0420', .48, 5, 4, .26)}${band('gloss', -30, -8, '#000010', .62, 7, 9, .5)}
  <filter id="fig" x="-10%" y="-10%" width="120%" height="120%" color-interpolation-filters="sRGB"><feMorphology in="SourceAlpha" operator="dilate" radius="4" result="fat"/><feFlood flood-color="${INK}"/><feComposite in2="fat" operator="in" result="line"/>
   <feMorphology in="SourceAlpha" operator="erode" radius="4" result="in1"/><feOffset in="in1" dx="-10" dy="6" result="o"/><feComposite in="in1" in2="o" operator="out" result="e"/><feFlood flood-color="${lite(b, .12)}"/><feComposite in2="e" operator="in" result="R"/>
   <feOffset in="in1" dx="6" dy="5" result="o3"/><feComposite in="in1" in2="o3" operator="out" result="e3"/><feFlood flood-color="${lite(a, .45)}" flood-opacity=".8"/><feComposite in2="e3" operator="in" result="L"/>
   <feMerge><feMergeNode in="line"/><feMergeNode in="SourceGraphic"/><feMergeNode in="L"/><feMergeNode in="R"/></feMerge></filter>
  </defs>${backdrop(c)}
  <g filter="url(#fig)"><g transform="translate(320 ${y}) scale(${k})">${c.back ?? ''}${body(c)}${c.wear ?? ''}${c.mid ?? ''}${face(c, frame)}${c.front ?? ''}${c.mouthFront && frame === 'talk' ? mouth(c.mouthFront, true, c.skin, dark(c.skin, .6)) : ''}</g></g>
  <rect width="640" height="800" fill="url(#floor)"/><g transform="translate(320 ${y}) scale(${k})">${c.fx ?? ''}</g></svg>`;
}
