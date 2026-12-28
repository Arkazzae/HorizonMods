// Drawing kit for the README banners: a 200 x 56 pixel canvas, materials, light and the cast.
import { writeFileSync } from 'node:fs';

const ROOT = new URL('../../', import.meta.url);
const { encodePng } = await import(new URL('mods/furnitureanddecor/design/lib/png.mjs', ROOT));

export const W = 200;
export const H = 56;
const SCALE = 8;
export const INK = '#1a0f14';
export const CREAM = '#fff8ee';

export const rgb = (c) => (typeof c === 'string' ? [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)) : c);
export const mix = (a, b, t) => {
  const from = rgb(a);
  const to = rgb(b);
  const k = Math.max(0, Math.min(1, t));
  return from.map((v, i) => v + (to[i] - v) * k);
};
export const hash = (x, y = 0, seed = 0) => {
  let n = Math.imul(x + 1, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(seed + 3, 1274126177);
  n = Math.imul(n ^ (n >>> 13), 1274126177);
  return ((n ^ (n >>> 16)) >>> 0) / 4294967296;
};
const BAYER = [0, 2, 3, 1].map((v) => (v + 0.5) / 4);
const bayer = (x, y) => BAYER[(y & 1) * 2 + (x & 1)];
// Flat steps with a narrow dithered seam between them.
export const step = (t, x, y) => {
  const base = Math.floor(t);
  return base + ((t - base - 0.36) / 0.28 > bayer(x, y) ? 1 : 0);
};

// Three by five capitals for everything the cast says.
const SMALL = {
  A: '010101111101101',
  B: '110101110101110',
  C: '011100100100011',
  D: '110101101101110',
  E: '111100110100111',
  F: '111100110100100',
  H: '101101111101101',
  I: '11111',
  K: '101101110101101',
  L: '100100100100111',
  M: '1000111011101011000110001',
  N: '10011101101110011001',
  O: '111101101101111',
  P: '111101111100100',
  Q: '01101001100110100101',
  R: '110101110101101',
  S: '011100010001110',
  T: '111010010010010',
  U: '101101101101111',
  X: '101101010101101',
  Y: '101101010010010',
  Z: '111001010100111',
  0: '111101101101111',
  2: '110001010100111',
  4: '101101111001001',
  5: '111100110001110',
  6: '011100111101111',
  7: '111001010010010',
  '/': '001001010100100',
  '?': '110001010000010',
  '!': '11101',
  '.': '00001',
};
const small = (ch) => {
  const bits = SMALL[ch];
  const w = bits.length / 5;
  return [0, 1, 2, 3, 4].map((r) => bits.slice(r * w, r * w + w));
};

const linear = (v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4);
const lab = (c) => {
  const [r, g, b] = c.map(linear);
  const l = Math.cbrt(0.4122 * r + 0.5363 * g + 0.0515 * b);
  const m = Math.cbrt(0.2119 * r + 0.6807 * g + 0.1074 * b);
  const s = Math.cbrt(0.0883 * r + 0.2817 * g + 0.63 * b);
  return [0.2105 * l + 0.7936 * m - 0.0041 * s, 1.978 * l - 2.4286 * m + 0.4506 * s, 0.0259 * l + 0.7828 * m - 0.8087 * s];
};
const distance = (a, b) => (a[0] - b[0]) ** 2 + 1.6 * ((a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2);

export class Layer {
  d = new Float32Array(W * H * 4);

  set(x, y, c, a = 1) {
    x = Math.round(x);
    y = Math.round(y);
    if (x < 0 || y < 0 || x >= W || y >= H || a <= 0) return this;
    const i = (y * W + x) * 4;
    const p = rgb(c);
    const under = this.d[i + 3] * (1 - a);
    for (let k = 0; k < 3; k++) this.d[i + k] = (p[k] * a + this.d[i + k] * under) / (a + under);
    this.d[i + 3] = a + under;
    return this;
  }
  has(x, y) {
    return x >= 0 && y >= 0 && x < W && y < H && this.d[(y * W + x) * 4 + 3] > 0.5;
  }
  each(f) {
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) f(x, y);
    return this;
  }
  rect(x, y, w, h, c, a = 1) {
    for (let j = 0; j < h; j++) {
      for (let i = 0; i < w; i++) this.set(x + i, y + j, typeof c === 'function' ? c(x + i, y + j, i, j) : c, a);
    }
    return this;
  }
  line(x0, y0, x1, y1, c, width = 1) {
    const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
    for (let i = 0; i <= n; i++) this.rect(Math.round(x0 + ((x1 - x0) * i) / n), Math.round(y0 + ((y1 - y0) * i) / n), width, width, c);
    return this;
  }
  art(rows, x, y, colours) {
    rows.forEach((row, j) => [...row].forEach((ch, i) => colours[ch] && this.set(x + i, y + j, colours[ch])));
    return this;
  }
  outline(c = INK) {
    const add = [];
    this.each((x, y) => {
      if (!this.has(x, y) && (this.has(x - 1, y) || this.has(x + 1, y) || this.has(x, y - 1) || this.has(x, y + 1))) add.push([x, y]);
    });
    for (const [x, y] of add) this.set(x, y, c);
    return this;
  }
  onto(target, clip = () => true) {
    return this.each((x, y) => {
      const i = (y * W + x) * 4;
      if (this.d[i + 3] && clip(x, y)) target.set(x, y, [this.d[i], this.d[i + 1], this.d[i + 2]], this.d[i + 3]);
    });
  }
  text(str, x, y, c) {
    for (const ch of str) {
      if (ch !== ' ') this.art(small(ch), x, y, { 1: c });
      x += ch === ' ' ? 2 : small(ch)[0].length + 1;
    }
    return this;
  }
  // Multiplies every pixel by the ambient colour plus the light that reaches it.
  light(ambient, lights = []) {
    return this.each((x, y) => {
      const i = (y * W + x) * 4;
      const m = [...(typeof ambient === 'function' ? ambient(x, y) : ambient)];
      for (const l of lights) {
        const n = l.steps ?? 3;
        const v = step((1 - Math.hypot(x - l.x, y - l.y) / l.r) * n, x, y) / n;
        if (v > 0 && (l.clip?.(x, y) ?? true)) l.c.forEach((q, k) => (m[k] += q * v * (l.p ?? 1)));
      }
      for (let k = 0; k < 3; k++) this.d[i + k] = Math.min(255, this.d[i + k] * m[k]);
    });
  }
  // Snaps the picture to a few colours. Pinned ones keep the cast the same in every banner.
  reduce(size = 34) {
    const count = new Map();
    const at = (i) => [0, 1, 2].map((k) => Math.max(0, Math.min(255, Math.round(this.d[i + k]))));
    for (let i = 0; i < W * H * 4; i += 4) {
      const key = at(i)
        .map((v) => Math.min(255, Math.round(v / 6) * 6))
        .join();
      count.set(key, (count.get(key) ?? 0) + 1);
    }
    const points = [...count]
      .filter(([, v]) => v > 1)
      .map(([key, v]) => {
        const c = key.split(',').map(Number);
        return { c, l: lab(c), v: Math.sqrt(v) };
      });
    const pins = PINS.map(rgb);
    let centres = pins.map(lab);
    while (centres.length < size) {
      let best;
      let far = -1;
      for (const p of points) {
        const d = Math.min(...centres.map((c) => distance(c, p.l))) * Math.min(7, p.v);
        if (d > far) [far, best] = [d, p];
      }
      centres.push(best.l);
    }
    const nearest = (l) => centres.reduce((b, c, n) => (distance(c, l) < distance(centres[b], l) ? n : b), 0);
    let colours = [];
    for (let round = 0; round < 12; round++) {
      const sums = centres.map(() => ({ c: [0, 0, 0], v: 0 }));
      for (const p of points) {
        const s = sums[nearest(p.l)];
        s.v += p.v;
        p.c.forEach((v, k) => (s.c[k] += v * p.v));
      }
      colours = sums.map((s, n) => (n < pins.length ? pins[n] : s.v ? s.c.map((v) => Math.round(v / s.v)) : (colours[n] ?? [0, 0, 0])));
      centres = colours.map(lab);
    }
    const memo = new Map();
    for (let i = 0; i < W * H * 4; i += 4) {
      const c = at(i);
      const key = c.join();
      if (!memo.has(key)) memo.set(key, colours[nearest(lab(c))]);
      memo.get(key).forEach((v, k) => (this.d[i + k] = v));
    }
    return this;
  }
  save(path) {
    const w = W * SCALE;
    const big = new Uint8Array(w * H * SCALE * 4);
    for (let y = 0; y < H * SCALE; y++) {
      for (let x = 0; x < w; x++) {
        const i = (Math.floor(y / SCALE) * W + Math.floor(x / SCALE)) * 4;
        big.set([this.d[i], this.d[i + 1], this.d[i + 2], 255], (y * w + x) * 4);
      }
    }
    writeFileSync(path, encodePng(w, H * SCALE, big));
  }
}

export const textWidth = (str) => [...str].reduce((n, ch) => n + (ch === ' ' ? 2 : small(ch)[0].length + 1), -1);
export function outlined(L, draw, edge = INK) {
  const T = new Layer();
  draw(T);
  T.outline(edge).onto(L);
}
export const stamp = (L, rows, x, y, colours, flip, edge) =>
  outlined(L, (T) => T.art(flip ? mirrored(rows) : rows, x, y - rows.length, colours), edge);
const mirrored = (rows) => {
  const w = Math.max(...rows.map((r) => r.length));
  return rows.map((r) => [...r.padEnd(w, '.')].reverse().join(''));
};

// ---------- materials: a block is 8 pixels ----------
const wrap = (v, n) => ((v % n) + n) % n;
export const tex = {
  dirt:
    (a = '#6e4636', b = '#4b2d29') =>
    (x, y) => {
      const n = hash(x >> 1, y, 1);
      return n > 0.84 ? rgb(b) : n < 0.07 ? mix(a, '#ffffff', 0.14) : rgb(a);
    },
  stone:
    (a = '#6c6a7c', b = '#403f52') =>
    (x, y) => {
      const r = Math.floor(y / 4);
      const sx = x + (r % 2 ? 4 : 0);
      if (wrap(y, 4) === 3 || wrap(sx, 8) === 7) return rgb(b);
      return wrap(y, 4) === 0 ? mix(a, '#ffffff', 0.12) : hash(sx >> 3, r, 4) > 0.72 ? mix(a, b, 0.35) : rgb(a);
    },
  rock:
    (a = '#5a5468', b = '#3a3548') =>
    (x, y) => {
      const [i, j] = [x & 7, y & 7];
      const n = hash(x >> 3, y >> 3, 81);
      if (i === 7 || j === 7) return mix(a, b, 0.75);
      const base = n > 0.6 ? mix(a, b, 0.35) : rgb(a);
      return n > 0.4 && ((j === 2 && i > 1 && i < 4) || (j === 5 && i > 3 && i < 6)) ? mix(a, b, 0.75) : base;
    },
  plank:
    (a = '#a8703f', b = '#6d4229') =>
    (x, y) => {
      const r = Math.floor(y / 4);
      const off = x + r * 11 + 200;
      if (wrap(y, 4) === 3 || off % 24 === 0) return rgb(b);
      return hash(Math.floor(off / 24), r, 6) > 0.66 ? mix(a, b, 0.28) : rgb(a);
    },
  log:
    (a = '#6d432c', b = '#40251f') =>
    (x, y, i) =>
      i % 4 === 3 ? rgb(b) : i === 0 ? mix(a, '#ffffff', 0.14) : rgb(a),
  brick:
    (a = '#9c4a3b', b = '#5b2a2b') =>
    (x, y) => {
      const r = Math.floor(y / 3);
      const sx = x + (r % 2 ? 3 : 0);
      return wrap(y, 3) === 2 || wrap(sx, 6) === 5 ? rgb(b) : hash(Math.floor(sx / 6), r, 3) > 0.7 ? mix(a, b, 0.35) : rgb(a);
    },
};

const EDGE = [0, 1, 1, 0, 1, 0, 0, 1];
export function snowTop(L, x, w, y, depth = 2, c = CREAM, shade = '#a9bfe8') {
  for (let i = 0; i < w; i++) {
    const h = depth + EDGE[((x + i) >> 1) & 7];
    for (let j = 0; j < h; j++) L.set(x + i, y + j, h > 1 && j === h - 1 ? shade : c);
  }
}
export function ground(L, x, w, y, fill = tex.dirt(), deep = '#1d1420') {
  L.rect(x, y, w, H - y, (px, py) => (py - y > 5 ? mix(fill(px, py), deep, 0.55) : fill(px, py)));
  snowTop(L, x, w, y);
}
// Each tier is a flat slab with a lit rim and a toothed hem.
export function spruce(L, cx, base, tiers, a = '#1f4a45', e = '#3f8064', snow = CREAM) {
  L.rect(cx - 1, base - 3, 2, 3, '#5a3a28');
  let y = base - 2;
  for (const [w, h] of tiers) {
    y -= h;
    const x = cx - (w >> 1);
    L.rect(x, y, w, h, (px, py, i, j) => (i === 0 || i === w - 1 || j === 0 || (j === h - 1 && i & 1) ? e : a));
    if (snow) L.rect(x, y, w, 1, (px, py, i) => ((i >> 1) % 3 === 2 && w > 5 ? '#a9bfe8' : snow));
  }
}
export function ridge(L, base, height, seed, c) {
  for (let x = 0; x < W; x += 4) {
    const n = Math.sin(x / 23 + seed) + Math.sin(x / 9 + seed * 2) * 0.6 + hash(x >> 2, seed) * 0.8;
    const y = base - Math.round((n * height) / 2) * 2;
    L.rect(x, y, 4, H - y, c);
  }
}
const TREES = [
  [1, 3, 5, 3, 5, 7, 5, 7, 9, 1],
  [1, 3, 5, 3, 5, 7, 1],
];
export function forest(L, base, seed, c, edge, n = 13, gap = [0, 0]) {
  for (let k = 0; k < n; k++) {
    const x = Math.round(((k + hash(k, seed) * 0.7) * W) / n);
    if (x > gap[0] && x < gap[1]) continue;
    const rows = TREES[hash(k, seed, 2) > 0.45 ? 0 : 1];
    rows.forEach((w, j) => {
      const y = base - rows.length + j;
      L.rect(x - (w >> 1), y, w, 1, c);
      if (edge && w > 1 && (rows[j + 1] ?? 0) < w) L.rect(x - (w >> 1), y, w >> 1, 1, edge);
    });
  }
}
// A stepped peak, `rows` steps of 2 pixels, lit from the left and capped with snow.
export function peak(L, cx, base, rows, slope, c, dark, cap) {
  for (let r = 0; r < rows; r++) {
    const half = Math.round(((r + 1) * slope) / 2) * 2;
    L.rect(cx - half, base - (rows - r) * 2, half * 2, 2, (x) => {
      const snow = r < cap || (r === cap && (x >> 1) & 1);
      return snow ? (x < cx ? CREAM : '#a9bfe8') : x < cx ? c : dark;
    });
  }
}
export function sky(L, stops, bottom = H, bands = 6) {
  L.rect(0, 0, W, H, (x, y) => {
    const t = Math.min(0.9999, step((y / bottom) * bands, x, y) / bands) * (stops.length - 1);
    return mix(stops[Math.floor(t)], stops[Math.min(stops.length - 1, Math.floor(t) + 1)], t % 1);
  });
}
export function stars(L, n, bottom, seed = 1) {
  for (let i = 0; i < n; i++)
    L.set(Math.floor(hash(i, seed) * W), Math.floor(hash(i, seed + 1) * bottom), hash(i, seed + 2) > 0.5 ? '#a9bfe8' : CREAM);
}
export function orb(L, x, y, r, c, halo) {
  const reach = r + 5;
  for (let j = -reach; j < reach; j++) {
    for (let i = -reach; i < reach; i++) {
      const d = Math.max(Math.abs(i + 0.5), Math.abs(j + 0.5)) - r;
      const corner = Math.min(Math.abs(i + 0.5), Math.abs(j + 0.5)) - r;
      if (d + Math.max(0, corner) > 5) continue;
      if (d < 2 || (x + i + y + j) & 1) L.set(x + i, y + j, halo, d < 2 ? 0.55 : 0.4);
    }
  }
  L.rect(x - r, y - r, 2 * r, 2 * r, c);
}
export function cloud(L, x, y, w, c, shade) {
  L.rect(x + 4, y - 2, Math.round(w * 0.5), 2, c).rect(x, y, w, 2, c);
  if (shade) L.rect(x + 2, y + 2, w - 6, 1, shade);
}
export function snowfall(L, n, seed, clip = (x, y) => y < 46, slant = 0) {
  for (let k = 0; k < n; k++) {
    const x = Math.floor(hash(k, seed) * W);
    const y = Math.floor(hash(k, seed, 1) * H);
    if (!clip(x, y)) continue;
    if (slant) L.line(x, y, x - slant, y + 1, CREAM);
    else L.set(x, y, CREAM);
  }
}

// ---------- the cast: heads are the 8 x 8 faces from the game ----------
export const STEVE = {
  skin: '#b98a67',
  shade: '#94664a',
  hair: '#4a2f1f',
  hair2: '#33200f',
  top: '#2aa5a5',
  top2: '#1f7880',
  legs: '#4a48a8',
  boot: '#5f6070',
  eye: '#4a3d8f',
  mouth: '#5f3a28',
  lip: '#8f5a48',
  scarf: '#e0a030',
  scarf2: '#a86a24',
};
export const ALEX = {
  skin: '#f3d3b0',
  shade: '#dba987',
  hair: '#e58a3c',
  hair2: '#b8602a',
  top: '#86b46c',
  top2: '#5d8a50',
  legs: '#7a5236',
  boot: '#5f6070',
  eye: '#3f7a45',
  mouth: '#c9685a',
  lip: '#c9685a',
  scarf: '#c93a35',
  scarf2: '#8f2430',
};
const PINS = [
  STEVE.skin,
  STEVE.shade,
  STEVE.hair,
  STEVE.top,
  STEVE.top2,
  STEVE.legs,
  STEVE.scarf,
  ALEX.skin,
  ALEX.hair,
  ALEX.hair2,
  ALEX.top,
  ALEX.scarf,
  ALEX.scarf2,
  ALEX.mouth,
  '#fbe0a8',
  '#f0b45c',
  INK,
  CREAM,
];

const EYES = {
  open: ['........', '.We..We.'],
  closed: ['........', '.EE..EE.'],
  happy: ['........', '.EE..EE.', '.c....c.'],
  wide: ['.WW..WW.', '.WE..WE.'],
  back: ['........', '.eW..eW.'],
  up: ['.We..We.', '........'],
};
const MOUTHS = {
  steve: { smile: ['..mllm..', '..mmmm..'], flat: ['..m..m..', '..mmmm..'], o: ['..mOOm..', '..mOOm..'], grit: ['..WWWW..', '..mmmm..'] },
  alex: { smile: ['..mmmm..', '........'], flat: ['...mm...', '........'], o: ['...OO...', '...OO...'], grit: ['..WWWW..', '........'] },
};
// x is the middle, feet stand on y, hands are offsets from the shoulders.
export function person(L, p, x, y, o = {}) {
  const box = (T, i, j, w, h, c) => T.rect(o.flip ? x - i - w : x + i, y + j, w, h, c);
  const by = o.sit ? -5 : -6;
  const top = by - 8 + (o.duck ?? 0);
  const lean = o.lean ?? 0;
  const alex = p.hair === ALEX.hair;
  const arms = o.hands ?? [
    [-5, 1],
    [3, 1],
  ];
  const arm = ([hx, hy]) =>
    outlined(L, (T) => {
      const sx = hx > 0 ? 2 : -4;
      const n = Math.max(Math.abs(hx - sx), Math.abs(hy), 1);
      for (let k = 0; k <= n; k++)
        box(T, Math.round(sx + ((hx - sx) * k) / n), by + Math.round((hy * k) / n), 2, 2, k < n * 0.6 ? p.top : p.skin);
      box(T, hx, by + hy, 2, 2, p.skin);
    });
  if (o.back) arms.forEach(arm);
  outlined(L, (T) => {
    if (o.sit) {
      box(T, -2, -2, 6, 2, p.legs);
      box(T, 4, -2, 2, 3, p.boot);
    } else {
      const s = o.walk ? 1 : 0;
      box(T, -3 - s, -2, 2, 1, p.legs);
      box(T, 1 + s, -2, 2, 1, p.legs);
      box(T, -3 - s, -1, 2, 1, p.boot);
      box(T, 1 + s, -1, 2, 1, p.boot);
    }
    box(T, -3, by, 6, 4, p.top);
    box(T, -3, by, 1, 4, p.top2);
    if (o.back) {
      box(T, -5 + lean, top, 10, 8, p.hair);
      box(T, -5 + lean, top, 1, 8, p.hair2);
      if (alex) box(T, -2 + lean, top + 8, 4, 3, p.hair2);
      else box(T, -4 + lean, top + 6, 8, 2, p.shade);
      for (const [i, j] of [
        [-2, 2],
        [1, 3],
      ])
        box(T, i + lean, top + j, 1, 3, p.hair2);
    } else {
      const face = alex
        ? ['hhhhhhhh', 'hhhhhhhh', 'hhhhhssh', 'hhssssss', 'hsssssss', 'hsssssss', 'ssssssss', 'ssssssss']
        : ['hhhhhhhh', 'hhhhhhhh', 'hssssssh', 'ssssssss', 'ssssssss', 'sssnnsss', 'ssssssss', 'ssssssss'];
      const side = alex ? ['Hh', 'Hh', 'Hh', 'Hh', 'Hh', 'Hh', 'Hh', 'Hh'] : ['Hh', 'Hh', 'Hh', 'HS', 'SS', 'SS', 'SS', 'SS'];
      const tint = {
        h: p.hair,
        H: p.hair2,
        s: p.skin,
        S: p.shade,
        n: p.shade,
        W: CREAM,
        E: INK,
        e: p.eye,
        m: p.mouth,
        l: p.lip,
        O: '#5a2028',
        c: alex ? '#f0a088' : p.lip,
      };
      const draw = (rows, i, j) =>
        rows.forEach((row, r) => [...row].forEach((ch, k) => tint[ch] && box(T, i + k + lean, top + j + r, 1, 1, tint[ch])));
      draw(side, -5, 0);
      draw(face, -3, 0);
      draw(EYES[o.eyes ?? 'open'], -3, 3);
      draw(MOUTHS[alex ? 'alex' : 'steve'][o.mouth ?? 'smile'], -3, 6);
      if (alex) {
        box(T, -6 + lean, top + 4, 1, 6, p.hair2);
        box(T, -5 + lean, top + 8, 1, 2, p.hair);
      }
      if (o.snowy) {
        box(T, -5 + lean, top - 1, 10, 1, CREAM);
        box(T, -5 + lean, top, 7, 1, CREAM);
        box(T, -5 + lean, top + 1, 2, 1, '#a9bfe8');
        box(T, 1 + lean, top, 3, 1, '#a9bfe8');
      }
    }
    if (o.scarf) {
      box(T, -4, by, 8, 1, p.scarf);
      box(T, -2, by, 1, 1, p.scarf2);
      box(T, 1, by, 1, 1, p.scarf2);
      box(T, -6, by, 2, 2, p.scarf2);
    }
  });
  if (!o.back) arms.forEach(arm);
}

const DOG = { g: '#5b6478', G: '#3d4356', w: CREAM, a: '#7fd4f0', n: INK, r: '#c93a35' };
const POSES = {
  sit: ['.g..g...', '.gggg...', '.gagag..', '.gwwwwn.', '..www...', '..rrr...', 'g.gwwg..', 'wggwwg..', '.ggwwg..', '.wwwww..'],
  sleep: ['........g.g.', '..ggggg.ggg.', '.ggggggrwnwn', 'wwgGgggrwwwn', '.wwwwwwrwww.'],
  stand: ['.......g.g..', 'w......ggg..', 'gg.....gaga.', '.ggggggwwwwn', '.gggggrwww..', '.wwwwwrww...', '..ww..ww....', '..ww..ww....'],
  run: ['.......g.g..', '.w.....ggg..', '.gg....gaga.', '..gggggwwwwn', '..ggggrwww..', '..wwwwrww...', '.ww....www..', 'w........w..'],
};
// The drawn poses face right, so `left` mirrors them.
export const husky = (L, x, y, pose = 'sit', left) => stamp(L, POSES[pose], x, y, DOG, left);

// ---------- props ----------
const BIG = {
  A: '.#####. ####### ##...## ##...## ####### ####### ##...## ##...## ##...## ##...##',
  B: '######. ####### ##...## ##...## ######. ####### ##...## ##...## ####### ######.',
  C: '.#####. ####### ##...## ##..... ##..... ##..... ##..... ##...## ####### .#####.',
  D: '#####.. ######. ##..### ##...## ##...## ##...## ##...## ##..### ######. #####..',
  E: '####### ####### ##..... ##..... #####.. #####.. ##..... ##..... ####### #######',
  F: '####### ####### ##..... ##..... #####.. #####.. ##..... ##..... ##..... ##.....',
  G: '.#####. ####### ##..... ##..... ##.#### ##.#### ##...## ##...## ####### .#####.',
  H: '##...## ##...## ##...## ##...## ####### ####### ##...## ##...## ##...## ##...##',
  I: '## ## ## ## ## ## ## ## ## ##',
  K: '##...## ##..### ##.###. #####.. ####... ####... #####.. ##.###. ##..### ##...##',
  L: '##..... ##..... ##..... ##..... ##..... ##..... ##..... ##..... ####### #######',
  N: '##...## ###..## ####.## ####### ##.#### ##..### ##...## ##...## ##...## ##...##',
  O: '.#####. ####### ##...## ##...## ##...## ##...## ##...## ##...## ####### .#####.',
  P: '######. ####### ##...## ##...## ####### ######. ##..... ##..... ##..... ##.....',
  R: '######. ####### ##...## ##...## ####### ######. ##.##.. ##.###. ##..### ##...##',
  S: '.###### ####### ##..... ##..... ######. .###### .....## .....## ####### ######.',
  T: '######## ######## ...##... ...##... ...##... ...##... ...##... ...##... ...##... ...##...',
  U: '##...## ##...## ##...## ##...## ##...## ##...## ##...## ##...## ####### .#####.',
  V: '##...## ##...## ##...## ##...## ##...## ##...## ###.### .#####. ..###.. ...#...',
  W: '##..##..## ##..##..## ##..##..## ##..##..## ##..##..## ##..##..## ##..##..## ########## .########. ..##..##..',
  X: '##...## ##...## ###.### .#####. ..###.. ..###.. .#####. ###.### ##...## ##...##',
  Y: '##....## ##....## ###..### .######. ..####.. ...##... ...##... ...##... ...##... ...##...',
  '&': '..####... .######.. .##..##.. .##..##.. ..####... .#####.## ##..##### ##...###. ######### .#####.##',
};
export function title(L, str, x = 6, y = 5) {
  const T = new Layer();
  str.split('\n').forEach((line, n) => {
    let at = x;
    for (const ch of line) {
      const rows = BIG[ch]?.split(' ');
      rows?.forEach((row, j) =>
        [...row].forEach((bit, i) => bit === '#' && T.set(at + i, y + n * 13 + j, j < 3 ? CREAM : j < 7 ? '#fbe0a8' : '#f0b45c')),
      );
      at += rows ? rows[0].length + 1 : 5;
    }
  });
  const edge = new Layer();
  T.onto(edge);
  edge.outline();
  edge.each((px, py) => edge.has(px, py) && L.set(px, py + 1, INK));
  edge.onto(L);
  T.onto(L);
}
export function bubble(L, str, x, y, tail = 4) {
  const w = textWidth(str) + 4;
  outlined(L, (T) =>
    T.rect(x, y, w, 9, CREAM)
      .rect(x + tail, y + 9, 2, 1, CREAM)
      .rect(x + tail, y + 10, 1, 1, CREAM),
  );
  L.text(str, x + 2, y + 2, INK);
}
export const fire = (L, x, y) =>
  L.art(['...o....', '..oo..o.', '.ooyo.o.', '.oyyooo.', '.oywyyo.', '..ywwy..'], x, y - 5, { o: '#f0602c', y: '#ffb53d', w: '#fff0a8' });
// Teeth in multiples of four keep the wheel symmetrical.
export function gear(L, cx, cy, r, teeth, a, b) {
  outlined(L, (T) => {
    for (let y = -r - 2; y <= r + 2; y++) {
      for (let x = -r - 2; x <= r + 2; x++) {
        const d = Math.hypot(x, y);
        const angle = Math.atan2(Math.abs(y), Math.abs(x));
        if (d > r + 0.3 && !(Math.cos(angle * teeth) > 0.2 && d < r + 2.2)) continue;
        if (r > 5 && d > r * 0.42 && d < r * 0.74 && Math.cos(angle * 4) < 0.3) continue;
        T.set(cx + x, cy + y, d > r - 1.2 ? a : d < r * 0.3 ? '#6d4229' : x + y < 0 ? mix(a, b, 0.4) : b);
      }
    }
    T.set(cx, cy, INK);
  });
}
export const sleepy = (L, x, y, n = 2) => {
  for (let i = 0; i < n; i++) L.text('Z', x - i * 6, y - i * 6, i ? '#d6bfa4' : CREAM);
};
export function mug(L, x, y, c = '#c93a35') {
  stamp(L, ['ccc.', 'cccc', 'ccc.'], x, y, { c });
  L.set(x + 1, y - 5, CREAM).set(x + 2, y - 6, CREAM);
}
export const pierogi = (L, x, y) => stamp(L, ['.pp.pp.', 'pPppPpp', 'ccccccc'], x, y, { p: '#f7e2b0', P: '#d0a860', c: '#a9bfe8' });
export const bowl = (L, x, y) => stamp(L, ['rwwrr', 'bbbbb', '.bbb.'], x, y, { r: '#c93a5a', w: CREAM, b: '#a8703f' });
export const cookie = (L, x, y) => stamp(L, ['.ggg.', '.ggg.', 'gwrwg', '.ggg.', '.g.g.'], x, y, { g: '#f0b45c', w: CREAM, r: '#c93a35' });
export const bottle = (L, x, y, c) =>
  outlined(L, (T) =>
    T.rect(x + 1, y - 7, 1, 1, '#a8703f')
      .rect(x + 1, y - 6, 1, 1, c)
      .rect(x, y - 5, 3, 5, c)
      .rect(x, y - 4, 1, 3, CREAM),
  );
