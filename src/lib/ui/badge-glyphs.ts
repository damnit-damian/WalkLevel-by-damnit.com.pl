// Badge glyphs (bieznia/gui/odznaki.py glyph) as simple SVG shapes in a -1..1 space.
// Drawn in currentColor: a 0.16 stroke with round caps (default), class "f" - fill without
// stroke, "fs" - fill with stroke, "d" - cut-out (badge background color), "c" - thinner stroke,
// "lava" - an exception in the data (volcano).

const n = (x: number) => +x.toFixed(3);
const pt = (x: number, y: number) => `${n(x)} ${n(y)}`;
const rad = (deg: number) => (deg * Math.PI) / 180;

const line = (x1: number, y1: number, x2: number, y2: number, k = '') =>
  `<path${k ? ` class="${k}"` : ''} d="M${pt(x1, y1)}L${pt(x2, y2)}"/>`;
const polygon = (points: number[][], k = 'fs') => `<path class="${k}" d="M${points.map(([x, y]) => pt(x, y)).join('L')}Z"/>`;
const circle = (x: number, y: number, r: number, k = '') => `<circle${k ? ` class="${k}"` : ''} cx="${n(x)}" cy="${n(y)}" r="${n(r)}"/>`;
const ellipse = (x: number, y: number, rx: number, ry: number, k = '') =>
  `<ellipse${k ? ` class="${k}"` : ''} cx="${n(x)}" cy="${n(y)}" rx="${n(rx)}" ry="${n(ry)}"/>`;
const rect = (x: number, y: number, w: number, h: number, k = 'f', rr = 0) =>
  `<rect class="${k}" x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}"${rr ? ` rx="${n(rr)}"` : ''}/>`;
const path = (d: string, k = '') => `<path${k ? ` class="${k}"` : ''} d="${d}"/>`;

/** Arc like QPainter.drawArc: rectangle (x, y, w, h), angles in degrees counterclockwise from 3 o'clock. */
function arc(x: number, y: number, w: number, h: number, start: number, span: number, k = '') {
  const cx = x + w / 2;
  const cy = y + h / 2;
  const rx = w / 2;
  const ry = h / 2;
  const a = rad(start);
  const b = rad(start + span);
  const large = Math.abs(span) > 180 ? 1 : 0;
  const sweep = span > 0 ? 0 : 1;
  return path(`M${pt(cx + rx * Math.cos(a), cy - ry * Math.sin(a))}A${n(rx)} ${n(ry)} 0 ${large} ${sweep} ${pt(cx + rx * Math.cos(b), cy - ry * Math.sin(b))}`, k);
}

const ENTITIES: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
// the glyph goes into {@html} in rarity-badge.svelte
export const textSvg = (text: string, size: number) =>
  `<text class="tx" x="0" y="0" font-size="${n(size)}" text-anchor="middle" dominant-baseline="central">${text.replace(/[&<>"']/g, (c) => ENTITIES[c])}</text>`;

function wreath(digits: string) {
  if (!/^\d+$/.test(digits)) return '';
  let s = arc(-0.75, -0.75, 1.5, 1.5, -200, 170) + arc(-0.75, -0.75, 1.5, 1.5, 30, 170);
  for (const side of [-1, 1]) {
    for (let k = 0; k < 4; k++) {
      const a = rad(side < 0 ? 200 - k * 38 : -20 + k * 38);
      s += circle(0.75 * Math.cos(a), -0.75 * Math.sin(a), 0.13, 'f');
    }
  }
  return s + textSvg(digits, 0.75);
}

const GLYPHS: Record<string, () => string> = {
  stopy: () => {
    let s = '';
    for (const [dx, dy] of [[-0.38, 0.25], [0.38, -0.3]]) {
      s += ellipse(dx, dy + 0.11, 0.22, 0.31, 'f');
      [[-0.17, -0.36], [-0.02, -0.44], [0.14, -0.4]].forEach(([tx, ty], i) => (s += circle(dx + tx, dy + ty, 0.085 - i * 0.008, 'f')));
    }
    return s;
  },
  kopula: () =>
    line(-0.95, 0.55, 0.95, 0.55) + arc(-0.8, -0.85, 1.6, 2.8, 0, 180) + arc(-0.45, -0.85, 0.9, 2.8, 0, 180, 'c') +
    polygon([[-0.05, -0.15], [0.12, -0.15], [-0.02, 0.12], [0.1, 0.12], [-0.12, 0.42], [-0.03, 0.16], [-0.14, 0.16]]),
  helm: () =>
    path('M-0.55 0.45C-0.6 -0.45 0.6 -0.45 0.55 0.45Z', 'f') +
    [-1, 1].map((z) => path(`M${pt(z * 0.45, 0.05)}C${pt(z * 0.85, 0)} ${pt(z * 0.95, -0.45)} ${pt(z * 0.8, -0.85)}C${pt(z * 0.75, -0.45)} ${pt(z * 0.6, -0.25)} ${pt(z * 0.4, -0.2)}Z`, 'f')).join('') +
    rect(-0.07, -0.05, 0.14, 0.55, 'd') + rect(-0.62, 0.42, 1.24, 0.14),
  miecz: () =>
    `<g transform="rotate(45)">${polygon([[-0.1, 0.3], [-0.1, -0.75], [0, -0.95], [0.1, -0.75], [0.1, 0.3]])}${line(-0.35, 0.32, 0.35, 0.32)}${line(0, 0.35, 0, 0.72)}${circle(0, 0.82, 0.1, 'fs')}</g>`,
  dycha: () => textSvg('10', 1.2),
  licznik: () => {
    let s = arc(-0.85, -0.7, 1.7, 1.7, 0, 180);
    for (let k = 0; k < 7; k++) {
      const a = rad(180 - k * 30);
      s += line(0.85 * Math.cos(a), 0.15 - 0.85 * Math.sin(a), 0.62 * Math.cos(a), 0.15 - 0.62 * Math.sin(a));
    }
    return s + line(0, 0.15, 0.5, -0.38) + circle(0, 0.15, 0.14, 'fs') + line(-0.6, 0.62, 0.6, 0.62);
  },
  luki: () =>
    [-0.45, 0, 0.45].map((dx) => line(dx, 0.85, dx, -0.55) + polygon([[dx - 0.18, -0.45], [dx, -0.9], [dx + 0.18, -0.45]]) + line(dx, 0.85, dx - 0.15, 0.6) + line(dx, 0.85, dx + 0.15, 0.6)).join(''),
  mur: () => {
    let s = '';
    for (let row = 0; row < 4; row++) {
      const y = -0.7 + row * 0.38;
      let x = -0.9 - (row % 2 === 0 ? 0 : 0.25);
      while (x < 0.9) {
        const x0 = Math.max(x, -0.9);
        const x1 = Math.min(x + 0.46, 0.9);
        if (x1 - x0 > 0.08) s += rect(x0 + 0.02, y, x1 - x0 - 0.04, 0.32);
        x += 0.5;
      }
    }
    return s + rect(-0.9, -0.95, 0.3, 0.22) + rect(-0.15, -0.95, 0.3, 0.22) + rect(0.6, -0.95, 0.3, 0.22);
  },
  lisc: () => {
    let s = path('M0 -0.95C0.75 -0.45 0.6 0.45 0 0.75C-0.6 0.45 -0.75 -0.45 0 -0.95Z', 'f') + line(0, -0.7, 0, 0.95, 'dl');
    for (let k = 0; k < 3; k++) {
      const y = -0.35 + k * 0.3;
      s += line(0, y + 0.12, -0.3, y - 0.05, 'dl') + line(0, y + 0.12, 0.3, y - 0.05, 'dl');
    }
    return s + line(0, 0.7, 0, 0.95, 'c');
  },
  gora: () =>
    polygon([[-0.95, 0.75], [-0.15, -0.45], [0.15, -0.1], [0.35, -0.3], [0.95, 0.75]]) +
    path('M-0.45 -0.7Q-0.2 -0.95 0 -0.72Q0.2 -0.95 0.45 -0.7', 'c'),
  wulkan: () =>
    polygon([[-0.95, 0.8], [-0.3, -0.35], [0.3, -0.35], [0.95, 0.8]]) +
    polygon([[-0.3, -0.35], [0.3, -0.35], [0.12, 0.05], [0, -0.1], [-0.15, 0.2]], 'lava') +
    circle(-0.2, -0.65, 0.11, 'f') + circle(0.15, -0.8, 0.09, 'f') + circle(0.35, -0.55, 0.07, 'f'),
  pudlo: () =>
    polygon([[-0.7, -0.35], [0, -0.7], [0.7, -0.35], [0.7, 0.45], [0, 0.8], [-0.7, 0.45]], '') +
    line(-0.7, -0.35, 0, 0) + line(0.7, -0.35, 0, 0) + line(0, 0, 0, 0.8) + line(-0.35, -0.52, 0.35, -0.17),
  wglab: () =>
    circle(0, 0, 0.85) + arc(-0.85, -0.3, 1.7, 0.6, 0, 180) + circle(0, 0.15, 0.25, 'fs') + line(0, -0.95, 0, -0.25) +
    polygon([[-0.15, -0.4], [0, -0.2], [0.15, -0.4]]),
  kostka: () =>
    polygon([[0, -0.9], [0.8, -0.45], [0, 0], [-0.8, -0.45]], 'f') +
    `<path class="f" fill-opacity="0.67" d="M-0.8 -0.45L0 0L0 0.9L-0.8 0.45Z"/><path class="f" fill-opacity="0.43" d="M0.8 -0.45L0 0L0 0.9L0.8 0.45Z"/>`,
  biegacz: () =>
    path('M-0.9 0.6C-0.4 -0.4 0.2 0.7 0.85 -0.55', 'dashes') + circle(-0.9, 0.6, 0.14, 'f') + polygon([[0.6, -0.75], [0.98, -0.65], [0.75, -0.3]], 'f'),
  glob: () =>
    circle(0, 0, 0.88) + ellipse(0, 0, 0.38, 0.88) + line(-0.88, 0, 0.88, 0) +
    arc(-0.8, -0.75, 1.6, 0.7, 180, 180) + arc(-0.8, 0.05, 1.6, 0.7, 0, 180),
  plomien: () =>
    path('M0 -0.95C0.2 -0.45 0.8 -0.2 0.6 0.35C0.5 0.75 0.2 0.9 0 0.9C-0.4 0.9 -0.7 0.6 -0.65 0.2C-0.6 -0.1 -0.3 -0.2 -0.25 -0.5C0.05 -0.3 0.05 -0.6 0 -0.95Z', 'f') +
    ellipse(0, 0.45, 0.25, 0.35, 'd'),
  pad: () =>
    rect(-0.9, -0.45, 1.8, 0.85, 'f', 0.35) + ellipse(-0.6, 0.35, 0.32, 0.42, 'f') + ellipse(0.6, 0.35, 0.32, 0.42, 'f') +
    rect(-0.62, -0.13, 0.36, 0.1, 'd') + rect(-0.49, -0.26, 0.1, 0.36, 'd') +
    [[0.45, -0.08], [0.62, -0.22], [0.62, 0.06], [0.79, -0.08]].map(([x, y]) => circle(x, y, 0.07, 'd')).join(''),
  portale: () => circle(-0.38, 0.22, 0.46) + circle(0.38, 0.22, 0.46) + circle(0, -0.42, 0.46),
  dom: () => polygon([[-0.85, 0], [0, -0.8], [0.85, 0]]) + rect(-0.6, 0, 1.2, 0.8, '') + rect(-0.15, 0.35, 0.3, 0.45, 'fs'),
  ksiezyc: () => `<path class="f" fill-rule="evenodd" d="M-0.8 0A0.8 0.8 0 1 0 0.8 0A0.8 0.8 0 1 0 -0.8 0Z"/>${circle(0.38, -0.25, 0.68, 'd')}`,
  slonce: () => {
    let s = circle(0, 0.25, 0.38, 'fs');
    for (let k = 0; k < 5; k++) {
      const a = rad(180 - k * 45);
      s += line(0.58 * Math.cos(a), 0.25 - 0.58 * Math.sin(a), 0.88 * Math.cos(a), 0.25 - 0.88 * Math.sin(a));
    }
    return s + line(-0.95, 0.72, 0.95, 0.72);
  },
  druzyna: () =>
    ([[-0.42, 0.8], [0.42, 0.8], [0, 1]] as const).map(([x, sc]) => circle(x, -0.35 * sc, 0.22 * sc, 'f') + rect(x - 0.36 * sc, 0, 0.72 * sc, 0.75 * sc, 'f', 0.3 * sc)).join(''),
  fala: () =>
    [0, 1, 2].map((k) => {
      const y = -0.5 + k * 0.5;
      return path(`M-0.9 ${n(y)}C-0.6 ${n(y - 0.3)} -0.3 ${n(y + 0.3)} 0 ${n(y)}C0.3 ${n(y - 0.3)} 0.6 ${n(y + 0.3)} 0.9 ${n(y)}`);
    }).join(''),
  portal: () =>
    rect(-0.7, -0.95, 0.2, 1.9) + rect(0.5, -0.95, 0.2, 1.9) + rect(-0.7, -0.95, 1.4, 0.2) + rect(-0.7, 0.75, 1.4, 0.2) +
    `<rect class="f" fill-opacity="0.45" x="-0.5" y="-0.75" width="1" height="1.5"/>` + arc(-0.3, -0.45, 0.6, 0.9, 30, 260, 'c'),
  brama: () => {
    const star = Array.from({ length: 10 }, (_, k) => {
      const r = k % 2 === 0 ? 0.24 : 0.1;
      const a = rad(-90 + 36 * k);
      return [r * Math.cos(a), -0.3 + r * Math.sin(a)];
    });
    return path('M-0.6 0.85L-0.6 -0.15A0.6 0.6 0 0 1 0.6 -0.15L0.6 0.85') + line(0, -0.15, 0, 0.85) + polygon(star, 'f');
  },
  drzwi: () => circle(0, 0, 0.78) + circle(0, 0, 0.55, 'f') + circle(0, 0, 0.12, 'd'),
  celownik: () =>
    circle(0, 0, 0.6) + line(0, -0.95, 0, -0.3) + line(0, 0.3, 0, 0.95) + line(-0.95, 0, -0.3, 0) + line(0.3, 0, 0.95, 0) + circle(0, 0, 0.08, 'fs'),
  cytadela: () => {
    let s = circle(0, -0.1, 0.25);
    for (let k = 0; k < 5; k++) {
      const a = rad(90 + k * 72);
      s += line(0.25 * Math.cos(a), -0.1 + 0.25 * Math.sin(a), 0.92 * Math.cos(a), -0.1 + 0.92 * Math.sin(a));
    }
    return s;
  },
  gwiazda: () => circle(0, 0, 0.85, 'f') + circle(-0.32, -0.3, 0.24, 'd') + rect(-0.85, -0.04, 1.7, 0.08, 'd') + circle(-0.32, -0.3, 0.08, 'd'),
  dysk: () => ellipse(0, 0.05, 0.95, 0.3) + ellipse(0, -0.325, 0.35, 0.225, 'fs') + [-0.5, 0, 0.5].map((x) => line(x, 0.4, x * 0.9, 0.85)).join(''),
  pierscien: () => ellipse(0, 0, 0.9, 0.45, 'gr') + ellipse(0, 0, 0.55, 0.25, 'c'),
  planeta: () => circle(0, 0, 0.8) + circle(-0.3, -0.25, 0.16, 'fs') + circle(0.3, 0.1, 0.22, 'fs') + circle(-0.15, 0.4, 0.1, 'fs'),
  wieza: () =>
    polygon([[-0.45, 0.9], [-0.45, -0.5], [0.45, -0.5], [0.45, 0.9]]) + [-0.45, -0.1, 0.25].map((x) => rect(x, -0.8, 0.2, 0.3, 'fs')).join('') +
    rect(-0.15, 0.35, 0.3, 0.55, 'd', 0.15),
  drzewo: () => circle(0, -0.4, 0.42, 'f') + circle(-0.4, -0.05, 0.35, 'f') + circle(0.4, -0.05, 0.35, 'f') + rect(-0.1, 0.1, 0.2, 0.8),
  kolo: () => {
    let s = circle(0, 0, 0.82);
    for (let k = 0; k < 8; k++) s += line(0, 0, 0.82 * Math.cos(rad(k * 45)), 0.82 * Math.sin(rad(k * 45)));
    return s + circle(0, 0, 0.16, 'fs');
  },
  czerw: () => {
    let s = circle(0, 0, 0.85);
    for (let k = 0; k < 12; k++) {
      const a = rad(k * 30);
      s += polygon([[0.35 * Math.cos(a), 0.35 * Math.sin(a)], [0.78 * Math.cos(a - 0.18), 0.78 * Math.sin(a - 0.18)], [0.78 * Math.cos(a + 0.18), 0.78 * Math.sin(a + 0.18)]], 'f');
    }
    return s;
  },
  radiacja: () => {
    let s = '';
    for (let k = 0; k < 3; k++) {
      const a = 60 + k * 120;
      const z = (deg: number, r: number) => pt(r * Math.cos(rad(deg)), -r * Math.sin(rad(deg)));
      s += path(`M${z(a, 0.3)}L${z(a, 0.9)}A0.9 0.9 0 0 0 ${z(a + 60, 0.9)}L${z(a + 60, 0.3)}A0.3 0.3 0 0 1 ${z(a, 0.3)}Z`, 'f');
    }
    return s + circle(0, 0, 0.18, 'f');
  },
  korona: () => polygon([[-0.85, 0.5], [-0.85, -0.4], [-0.42, 0], [0, -0.7], [0.42, 0], [0.85, -0.4], [0.85, 0.5]]) + line(-0.85, 0.72, 0.85, 0.72),
};

const cache = new Map<string, string>();

/** SVG content of a glyph (-1..1 space), or an empty string for an unknown name. */
export function glyphSvg(name: string): string {
  let s = cache.get(name);
  if (s === undefined) {
    s = name.startsWith('wieniec') ? wreath(name.slice(7)) : (GLYPHS[name]?.() ?? '');
    cache.set(name, s);
  }
  return s;
}

/** Names of all glyphs (component gallery). */
export const GLYPH_NAMES = [...Object.keys(GLYPHS), 'wieniec42'];
