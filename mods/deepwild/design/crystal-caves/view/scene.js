// The cave of the preview, built in blocks: a lake in one great hall and trees that hang from its roof. It is a mock-up
// for looking at the biome, not its generator.
const NAMES = [...Object.keys(DATA.tiles), 'blank', 'puff', 'ring', 'shard', 'beam'];
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, i]));
const LOOKS = [
  null,
  ['deepslate'], ['cobbled_deepslate'], ['tuff'], ['smooth_basalt'], ['calcite'], ['gravel'],
  ['violet_log'], ['rose_log'], ['honey_log'],
  ['violet_crystal'], ['rose_crystal'], ['honey_crystal'],
  ['diamond_ore'], ['bone_block_top', 'bone_block_side', 'bone_block_top'], ['barrel_top', 'barrel_side', 'barrel_bottom'], ['raw_gold_block'],
  ['deepslate_diamond_ore'], ['deepslate_emerald_ore'], ['deepslate_gold_ore'], ['deepslate_redstone_ore'],
];
const [AIR, SLATE, COBBLE, TUFF, BASALT, CALCITE, GRAVEL, BARK, , , CRYSTAL, , , DIAMOND, BONE, BARREL, GOLD, ORE] = LOOKS.keys();
const HUES = ['violet', 'rose', 'honey'];
const LIGHT = [[0.64, 0.47, 1.02], [1.04, 0.55, 0.61], [1.06, 0.75, 0.38]];
// A crystal keeps the colours of its picture and only takes a breath of its light.
const OWN = [[1, 0.93, 1.06], [1.04, 0.97, 0.96], [1.05, 0.98, 0.9]];
const CLUSTER = HUES.map((h) => h + '_cluster');
const BUD = HUES.map((h) => h + '_bud');
const FULL = 30;
const crystal = (v) => v >= CRYSTAL && v < CRYSTAL + 3;
const rock = (v) => v > AIR && v < BARK;

const rnd = (x, y = 0, z = 0) => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const noise = (x, y, z, s = 0) => {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  let [a, b, c] = [x - i, y - j, z - k];
  a *= a * (3 - 2 * a);
  b *= b * (3 - 2 * b);
  c *= c * (3 - 2 * c);
  let sum = 0;
  for (let n = 0; n < 8; n++) sum += rnd(i + (n & 1) + s * 57, j + ((n >> 1) & 1), k + (n >> 2)) * (n & 1 ? a : 1 - a) * (n & 2 ? b : 1 - b) * (n & 4 ? c : 1 - c);
  return sum;
};
const ease = (t) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
const mix = (a, b, t) => a + (b - a) * t;
const SIX = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

/** A box of blocks with light in three colours, and the trees that can hang in it. */
class Room {
  things = [];
  crowns = [];
  gems = [];
  /** Which way the grain of a log runs: 1 for x, 2 for z. Upright ones are not listed, and `cut` ones show their rings. */
  grain = new Map();
  cut = new Set();
  constructor(w, h, l) {
    Object.assign(this, { w, h, l, cells: new Uint8Array(w * h * l), glow: HUES.map(() => new Uint8Array(w * h * l)) });
  }
  id = (x, y, z) => (y * this.l + z) * this.w + x;
  inside = (x, y, z) => x >= 0 && y >= 0 && z >= 0 && x < this.w && y < this.h && z < this.l;
  get(x, y, z) {
    return this.inside(x, y, z) ? this.cells[this.id(x, y, z)] : SLATE;
  }
  set(x, y, z, v) {
    if (this.inside(x, y, z)) this.cells[this.id(x, y, z)] = v;
  }
  open = (x, y, z) => this.get(x, y, z) === AIR;
  /** Light and looks go through air and crystal. */
  clear = (x, y, z) => { const v = this.get(x, y, z); return v === AIR || crystal(v); };
  put(x, y, z, v) {
    [x, y, z] = [x, y, z].map(Math.round);
    if (this.open(x, y, z)) this.set(x, y, z, v);
  }
  /** The lowest rock over a point. */
  roof(x, z, from) {
    let y = from;
    while (y < this.h && !rock(this.get(Math.round(x), y, Math.round(z)))) y++;
    return y;
  }
  /** Roots run along the roof and dive into it here and there. */
  roots(x, z, hue, reach, from, wide) {
    const n = 5 + Math.floor(rnd(x, 5, z) * 3);
    for (let i = 0; i < n; i++) {
      let a = ((i + rnd(x, i, z) * 0.6) / n) * Math.PI * 2;
      let [p, q] = [x, z];
      const long = reach * (0.7 + rnd(x, i, z + 9) * 0.6);
      for (let s = 0; s < long; s += 0.7) {
        a += (noise(s / 3, i, x) - 0.5) * 0.5;
        p += Math.cos(a) * 0.7;
        q += Math.sin(a) * 0.7;
        const y = this.roof(p, q, from);
        const thick = s < long * 0.35 ? 1 + (wide > 0.9 ? 1 : 0) : 0;
        for (let d = 1; d <= 1 + thick; d++) this.lay(p, y - d, q, hue, Math.abs(Math.cos(a)) > 0.7 ? 1 : 2);
      }
    }
  }
  lay(x, y, z, hue, grain) {
    [x, y, z] = [x, y, z].map(Math.round);
    const was = this.get(x, y, z);
    if (was !== AIR && !crystal(was)) return;
    this.set(x, y, z, BARK + hue);
    if (grain && this.inside(x, y, z)) this.grain.set(this.id(x, y, z), grain);
  }
  /** A trunk that has come down, with its rings at both ends. */
  fallen(hue, x, y, z, grain, long, wide) {
    for (let i = 0; i < long; i++) for (let a = 0; a < wide; a++) for (let b = 0; b < wide; b++) {
      const p = grain === 1 ? [x + i, y + b, z + a] : [x + a, y + b, z + i];
      this.lay(...p, hue, grain);
      this.cut.add(this.id(...p));
    }
  }
  /** Bark between two points, thinner at the end. */
  limb(a, b, r0, r1, hue) {
    const n = Math.ceil(Math.hypot(...a.map((v, i) => b[i] - v)) * 2);
    const far = a.map((v, i) => Math.abs(b[i] - v));
    const grain = far[1] >= Math.max(far[0], far[2]) * 0.8 ? 0 : far[0] > far[2] ? 1 : 2;
    for (let i = 0; i <= n; i++) {
      const c = a.map((v, k) => mix(v, b[k], i / n));
      const r = mix(r0, r1, i / n);
      const e = Math.ceil(r);
      for (let x = -e; x <= e; x++) for (let y = -e; y <= e; y++) for (let z = -e; z <= e; z++) if (Math.hypot(x, y, z) <= r + 0.15) this.lay(c[0] + x, c[1] + y, c[2] + z, hue, grain);
    }
  }
  /** `kind` is a hue. `long` is how far the tree hangs and `size` the radius of its crown. */
  tree(kind, x, z, long, size, from = 20) {
    const top = this.roof(x, z, from);
    const wide = size > 11 ? 1.6 : size > 6.5 ? 1 : 0.4;
    [this.spruce, this.cherry, this.acacia][kind].call(this, x, top, z, long, size, wide);
    this.roots(x, z, kind, 3 + size * 0.75, from, wide);
    this.crowns.push({ hue: kind, x: x + 0.5, y: top - long * 0.72, z: z + 0.5, r: size, top });
  }
  /** Violet: a spruce upside down. Its shelves get smaller towards the point at the bottom. */
  spruce(x, top, z, long, size, wide) {
    this.limb([x, top, z], [x, top - long + 3, z], wide, 0.4, 0);
    const start = Math.round(long * 0.24);
    for (let i = start; i <= long; i++) {
      const f = (i - start) / (long - start);
      const step = (i - start) % 4;
      const r = (size * (1 - f) ** 0.85 + 0.5) * [1, 0.78, 0.55, 0.34][step];
      for (let a = -Math.ceil(r); a <= r; a++)
        for (let b = -Math.ceil(r); b <= r; b++) {
          const far = Math.hypot(a, b);
          if (far <= r + (rnd(x + a, i, z + b) - 0.5) * 0.9) this.put(x + a, top - i, z + b, CRYSTAL);
        }
    }
    this.put(x, top - long - 1, z, CRYSTAL);
  }
  /** Rose: a cherry upside down. The limbs part and swing out, and each carries a cloud that is round below. */
  cherry(x, top, z, long, size, wide) {
    const fork = top - long * 0.38;
    this.limb([x, top + 1, z], [x, fork, z], wide * 1.25, wide, 1);
    const cloud = (cx, cy, cz, r, deep) => {
      for (let a = -Math.ceil(r); a <= r; a++)
        for (let b = -Math.ceil(r); b <= r; b++)
          for (let c = -Math.ceil(deep) - 1; c <= 2; c++) {
            const h = c > 0 ? c / 1.7 : c / deep;
            const n = (noise((cx + a) / 2.6, (cy + c) / 2.6, (cz + b) / 2.6, 4) - 0.5) * 0.55 + (rnd(cx + a, cy + c, cz + b) - 0.5) * 0.18;
            if ((Math.hypot(a, b) / r) ** 2 + h * h + n < 0.95) this.put(cx + a, cy + c, cz + b, CRYSTAL + 1);
          }
    };
    const n = size > 11 ? 8 : size > 6 ? 5 : 3;
    for (let i = 0; i < n; i++) {
      const a = ((i + rnd(x, i, z) * 0.3) / n) * Math.PI * 2;
      // Every other limb stays short and reaches lower, so the clouds hang in two storeys with gaps between them.
      const near = i % 2;
      const out = size * (near ? 0.42 : 0.76);
      const down = long * ((near ? 0.76 : 0.55) + rnd(x, i, z + 5) * 0.1);
      const at = (f, y) => [x + Math.cos(a) * out * f, y, z + Math.sin(a) * out * f];
      const bend = at(0.62, fork + (near ? -3 : 0.5));
      const end = at(1, top - down);
      this.limb([x, fork + (near ? 0 : 3), z], bend, wide * 0.8, wide * 0.6, 1);
      this.limb(bend, end, wide * 0.6, 0.4, 1);
      cloud(Math.round(end[0]), Math.round(end[1]), Math.round(end[2]), size * (0.3 + rnd(x, i, z + 7) * 0.07) + 0.6, size * 0.2 + 0.8);
    }
    this.limb([x, fork, z], [x, top - long * 0.88, z], wide * 0.8, 0.4, 1);
    cloud(x, Math.round(top - long * 0.92), z, size * 0.36 + 0.6, size * 0.24 + 0.8);
  }
  /** Honey: an acacia upside down. Its crowns are flat on top, so they make shelves to walk on. */
  acacia(x, top, z, long, size, wide) {
    const n = size > 7 ? 3 : 2;
    const turn = rnd(x, 1, z) * 6.28;
    const knee = [x + Math.cos(turn) * long * 0.12, top - long * 0.4, z + Math.sin(turn) * long * 0.12];
    this.limb([x, top + 1, z], knee, wide, wide * 0.8, 2);
    for (let i = 0; i < n; i++) {
      const a = turn + 0.6 + (i / n) * 6.28;
      const y = Math.round(top - long * (1 - i * 0.17));
      const end = [Math.round(knee[0] + Math.cos(a) * size * 0.85), y, Math.round(knee[2] + Math.sin(a) * size * 0.85)];
      this.limb(knee, [mix(knee[0], end[0], 0.75), mix(knee[1], y, 0.45), mix(knee[2], end[2], 0.75)], wide * 0.7, 0.5, 2);
      this.limb([mix(knee[0], end[0], 0.75), mix(knee[1], y, 0.45), mix(knee[2], end[2], 0.75)], end, 0.5, 0.4, 2);
      const r = size * (0.78 - i * 0.1);
      for (let p = -Math.ceil(r); p <= r; p++)
        for (let q = -Math.ceil(r); q <= r; q++) {
          const far = Math.hypot(p, q) + (rnd(end[0] + p, y, end[2] + q) - 0.5) * 0.8;
          if (far <= r) this.put(end[0] + p, y, end[2] + q, CRYSTAL + 2);
          if (far <= r - 2.2) this.put(end[0] + p, y - 1, end[2] + q, CRYSTAL + 2);
        }
      (this.shelves ??= []).push([end[0], y, end[2], r]);
    }
  }
  /** What hangs under the crowns and sticks out of their sides. */
  fringe(more = 1) {
    this.drip = HUES.map(() => []);
    for (let y = 2; y < this.h - 1; y++)
      for (let z = 1; z < this.l - 1; z++)
        for (let x = 1; x < this.w - 1; x++) {
          const v = this.get(x, y, z);
          if (!crystal(v)) continue;
          const hue = v - CRYSTAL;
          const rim = [2, 3, 4, 5].some((k) => this.open(x + SIX[k][0], y, z + SIX[k][2]));
          if (this.open(x, y - 1, z)) {
            // Drops gather along the rim, and the planes under the crown stay free.
            const n = rnd(x, y, z);
            const free = this.open(x, y - 2, z) && this.open(x, y - 3, z);
            if (free && n < (rim ? 0.1 : 0.03) * more) this.things.push([HUES[hue] + '_spear', x, y - 1, z, 1, hue]);
            else if (n < (rim ? 0.42 : 0.08) * more) this.things.push([HUES[hue] + '_drops', x, y - 1, z, 1, hue]);
            else if (n < (rim ? 0.5 : 0.1) * more) this.things.push([CLUSTER[hue], x, y - 1, z, 1, hue]);
            this.drip[hue].push([x, y - 1, z]);
          }
          for (let k = 2; k < 6; k++) {
            const p = [x + SIX[k][0], y, z + SIX[k][2]];
            if (this.open(...p) && rnd(x * 7 + k, y, z) < 0.035 * more) this.things.push([CLUSTER[hue], ...p, k, hue]);
          }
        }
  }
  /** Light goes out from every crystal and loses a level with each block. */
  shineOut() {
    HUES.forEach((_, hue) => {
      const field = this.glow[hue];
      const queue = [];
      const seed = (x, y, z, v) => {
        if (v < 1 || !this.clear(x, y, z) || !this.inside(x, y, z)) return;
        const i = this.id(x, y, z);
        if (field[i] >= v) return;
        field[i] = v;
        queue.push(x, y, z);
      };
      for (let y = 0; y < this.h; y++) for (let z = 0; z < this.l; z++) for (let x = 0; x < this.w; x++) if (this.get(x, y, z) === CRYSTAL + hue) seed(x, y, z, FULL);
      for (const [name, x, y, z, , h] of this.things) if (h === hue && !name.endsWith('drops')) seed(x, y, z, 12);
      for (let i = 0; i < queue.length; i += 3) for (const n of SIX) seed(queue[i] + n[0], queue[i + 1] + n[1], queue[i + 2] + n[2], field[this.id(queue[i], queue[i + 1], queue[i + 2])] - 1);
    });
  }
  /** The colour of the light around a point, from the open blocks that touch it. */
  shine(blocks) {
    const sum = [0, 0, 0];
    let n = 0;
    for (const b of blocks)
      if (this.inside(...b) && this.clear(...b)) {
        const i = this.id(...b);
        for (let h = 0; h < 3; h++) sum[h] += this.glow[h][i];
        n++;
      }
    const c = [0.17, 0.16, 0.24];
    if (n) for (let h = 0; h < 3; h++) { const v = (sum[h] / n / FULL) ** 1.5; for (let k = 0; k < 3; k++) c[k] += LIGHT[h][k] * v * 0.82; }
    return c.map((v) => Math.min(1.3, v));
  }
}

const LAKE = 8;
const WATER = LAKE + 0.875;
const MIDDLE = [70, 66];
class Hall extends Room {
  constructor() {
    super(140, 62, 160);
    this.cells.fill(SLATE);
    const [cx, cz] = MIDDLE;
    for (let x = 1; x < this.w - 1; x++)
      for (let z = 1; z < this.l - 1; z++) {
        const floor = this.floor(x, z);
        const flat = ((x - cx) / 65) ** 2 + ((z - cz) / 62) ** 2;
        const way = Math.hypot(x - this.way(z), 0);
        for (let y = 2; y < this.h - 2; y++) {
          const n = noise(x / 11, y / 9, z / 11) - 0.5 + 0.4 * (noise(x / 4, y / 4, z / 4, 1) - 0.5);
          const hall = flat + (Math.max(0, y - 8) / 46) ** 2.7 + n * 0.36 < 1;
          const tunnel = z > 108 && z < 158 && (way / 6.5) ** 2 + ((y - 13) / 6.5) ** 2 + n * 0.8 < 1;
          // A quiet bay on the shore for the crystals with something inside.
          const bay = ((x - 40) / 17) ** 2 + ((z - 105) / 10) ** 2 + (Math.max(0, y - 9) / 12) ** 2 + n * 0.25 < 1;
          if ((hall || tunnel || bay) && y > floor + 0.5) this.set(x, y, z, AIR);
        }
      }
    this.rock();
    this.forest();
    this.shaft();
    this.tombs();
    this.fallen(1, 82, LAKE, 90, 2, 10, 2);
    this.fallen(2, 90, LAKE + 1, 99, 1, 7, 1);
    this.fallen(0, 49, LAKE + 1, 101, 1, 6, 1);
    this.ground();
    this.fringe();
    this.homes();
    this.shineOut();
  }
  way = (z) => 58 + Math.sin((z - 108) * 0.09) * 5;
  /** How far a point is from the middle of the lake, 1 at the shore. */
  shore(x, z) {
    return Math.hypot((x - MIDDLE[0]) / 45, (z - MIDDLE[1]) / 42) + (noise(x / 9, 0, z / 9, 2) - 0.5) * 0.34;
  }
  floor(x, z) {
    const d = this.shore(x, z);
    let y = d < 1 ? mix(LAKE - 4, LAKE - 0.4, ease((d - 0.6) / 0.4)) : LAKE + 0.3 + ease((d - 1) / 0.5) * 6 + (noise(x / 5, 0, z / 5, 3) - 0.4) * 2.4 * ease((d - 1) * 4);
    // A tongue of rock to stand on, and the way in.
    const spit = Math.abs(x - 57 - (z - 90) * 0.12) + Math.max(0, 86 - z) * 2 + (noise(x / 2, 0, z / 2, 4) - 0.5) * 1.6;
    if (z < 116 && spit < 2.6) y = Math.max(y, LAKE + 0.1);
    const bay = Math.hypot((x - 40) / 17, (z - 106) / 10);
    if (z > 97 && bay < 1.1) y = mix(LAKE + 0.1, y, ease((bay - 0.8) / 0.3));
    const way = Math.abs(x - this.way(z));
    if (z > 106 && way < 7) y = mix(LAKE + 0.4, y, ease((way - 3) / 4));
    return y;
  }
  /** Flat places under the crowns where a sloth can hang, with no drops in its way. */
  homes() {
    const under = (x, y, z) => crystal(this.get(x, y, z)) && this.open(x, y - 1, z) && this.open(x, y - 2, z) && this.open(x, y - 3, z);
    this.sloths = [];
    for (const [i, c] of this.crowns.entries()) {
      const spots = this.drip[c.hue].filter(([x, y, z]) => Math.hypot(x + 0.5 - c.x, z + 0.5 - c.z) < c.r + 2 && [-1, 0, 1].every((a) => [-1, 0, 1].every((b) => under(x + a, y + 1, z + b))));
      if (!spots.length || i > 11) continue;
      const [x, y, z] = spots[Math.floor(rnd(i, 91) * spots.length)];
      this.sloths.push({ hue: c.hue, at: [x + 0.5, y + 1, z + 0.5], yaw: rnd(i, 92) * 360, baby: i === 0 || i === 8 });
    }
    // One of them goes round and round under a honey shelf.
    const [x, y, z] = this.shelves[0];
    this.loop = { x: x + 0.5, y: y - 1, z: z + 0.5, r: 3.1 };
    const far = ([, a, b, c]) => [...this.sloths.map((s) => [...s.at, 1.9]), [this.loop.x, this.loop.y, this.loop.z, 5]].every(([p, q, o, r]) => b >= q || b < q - 4 || Math.hypot(a + 0.5 - p, c + 0.5 - o) > r);
    this.things = this.things.filter(far);
    this.sloths = this.sloths.filter(({ at }) => Math.hypot(at[0] - this.loop.x, at[2] - this.loop.z) > 7);
  }
  /** Which colour the cave has here: violet on the left, honey on the right. */
  hue(x, z) {
    const v = x + (noise(x / 8, 1, z / 8, 5) - 0.5) * 16;
    return z > 122 || v < 48 ? 0 : v > 92 ? 2 : 1;
  }
  rock() {
    for (let x = 0; x < this.w; x++)
      for (let z = 0; z < this.l; z++)
        for (let y = 0; y < this.h; y++) {
          if (this.open(x, y, z)) continue;
          const n = noise(x / 7, y / 4, z / 7, 3);
          const band = noise(x / 16, y / 5, z / 16, 6);
          this.set(x, y, z, band > 0.7 ? CALCITE : band > 0.62 ? BASALT : n > 0.68 ? TUFF : n < 0.27 ? COBBLE : SLATE);
          if (!this.open(x, y + 1, z) || y > 22) continue;
          const d = this.shore(x, z);
          this.set(x, y, z, y <= LAKE && d < 1.12 ? (n > 0.5 ? GRAVEL : BASALT) : noise(x / 5, 3, z / 5, 9) > 0.6 ? CALCITE : noise(x / 4, 5, z / 4, 9) > 0.62 ? TUFF : BASALT);
        }
    // Crystal comes through the walls in patches.
    for (let x = 1; x < this.w - 1; x++)
      for (let z = 1; z < this.l - 1; z++)
        for (let y = LAKE + 1; y < this.h - 1; y++) {
          if (this.open(x, y, z) || !SIX.some((n) => this.open(x + n[0], y + n[1], z + n[2]))) continue;
          const vein = noise(x / 5, y / 6, z / 5, 11);
          if (vein > (z > 112 ? 0.76 : 0.83)) this.set(x, y, z, CRYSTAL + this.hue(x, z));
        }
  }
  forest() {
    const t = (...a) => this.tree(...a);
    // The mother tree hangs over the middle of the lake.
    t(1, 70, 60, 33, 17);
    t(0, 36, 50, 33, 9.5); t(0, 27, 72, 25, 7); t(0, 44, 26, 29, 8); t(0, 41, 88, 21, 6); t(0, 20, 54, 17, 5); t(0, 53, 40, 19, 5);
    t(2, 105, 54, 31, 9); t(2, 112, 78, 28, 8); t(2, 93, 30, 25, 7.5); t(2, 96, 94, 23, 7);
    t(1, 71, 22, 22, 8); t(1, 90, 72, 15, 5); t(1, 52, 66, 13, 4.5);
    t(0, 64, 100, 11, 3.5); t(2, 80, 104, 12, 4);
  }
  /** A chimney in the roof. At noon the sun looks straight down it at the great tree. */
  shaft() {
    for (let x = 50; x < 62; x++) for (let z = 53; z < 65; z++) for (let y = SHAFT.low - 4.5; y < this.h; y++) if (Math.hypot(x + 0.5 - SHAFT.x, z + 0.5 - SHAFT.z) < SHAFT.r + 0.2) this.set(x, y, z, AIR);
  }
  /** Three clear crystals on the shore that grew around something. */
  tombs() {
    const make = (hue, x, z, [w, h, l], inner) => {
      const y = LAKE + 1;
      const cells = new Set();
      for (let a = -2; a < w + 2; a++) for (let b = -2; b < l + 2; b++) { for (let c = 0; c < h + 4; c++) if (!crystal(this.get(x + a, y + c, z + b))) this.set(x + a, y + c, z + b, AIR); this.set(x + a, y - 1, z + b, CALCITE); }
      // The end is cut at a slant.
      for (let a = 0; a < w; a++) for (let b = 0; b < l; b++) for (let c = 0; c < h - (hue === 1 ? b >> 1 : a); c++) cells.add([x + a, y + c, z + b].join());
      for (const [v, a, c, b] of inner) this.set(x + a, y + c, z + b, v);
      this.gems.push({ hue, cells, at: [x + w / 2, y + h * 0.45, z + l / 2] });
      for (const [a, b] of [[-1, 0], [w, l - 1], [w, 0], [-1, l - 1], [1, l]]) if (rnd(x + a, 3, z + b) > 0.3) this.things.push([rnd(x + a, 4, z + b) > 0.5 ? CLUSTER[hue] : BUD[hue], x + a, y, z + b, 0, hue]);
    };
    make(0, 31, 106, [4, 7, 4], [[DIAMOND, 1, 2, 1], [DIAMOND, 2, 2, 2], [DIAMOND, 1, 1, 2], [DIAMOND, 2, 3, 2], [DIAMOND, 2, 1, 1]]);
    // A spine with two pairs of ribs.
    const ribs = [2, 4].flatMap((x) => [[BONE, x, 5, 2], [BONE, x, 5, 4], ...[1, 5].flatMap((z) => [[BONE, x, 4, z], [BONE, x, 3, z], [BONE, x, 2, z]])]);
    make(1, 36, 106, [7, 8, 7], [...[1, 2, 3, 4, 5].map((x) => [BONE, x, 5, 3]), ...ribs]);
    make(2, 46, 106, [4, 6, 4], [[BARREL, 1, 0, 1], [BARREL, 2, 0, 1], [BARREL, 1, 1, 1], [GOLD, 2, 0, 2]]);
  }
  /** What drips from a tree grows on the floor below it. */
  ground() {
    const under = (x, z) => this.crowns.find((c) => Math.hypot(x - c.x, z - c.z) < c.r + 1.5);
    const kept = new Set(this.gems.flatMap((g) => [...g.cells]).map((c) => { const [x, , z] = c.split(','); return x + ',' + z; }));
    const clear = (x, z) => (Math.abs(x - this.way(z)) < 3 && z > 104) || kept.has(x + ',' + z) || (z > 104 && z < 122 && x > 26 && x < 54);
    for (let x = 2; x < this.w - 2; x++)
      for (let z = 2; z < this.l - 2; z++) {
        let y = 24;
        while (y > 2 && !rock(this.get(x, y, z))) y--;
        if (y < LAKE || !this.open(x, y + 1, z) || clear(x, z)) continue;
        const c = under(x, z);
        const hue = c?.hue ?? this.hue(x, z);
        const n = rnd(x, 21, z);
        const patch = noise(x / 5, 2, z / 5, 22);
        // Nothing tall stands between the camera and the lake.
        const sight = x > 56 && x < 92 && z > 92 && z < 116;
        if (y > LAKE && patch > 0.66 && n > 0.93 && !sight) {
          // An upright crystal, two to six blocks tall.
          const tall = 2 + Math.floor(rnd(x, 22, z) * (c ? 5 : 3));
          for (let i = 1; i <= tall; i++) this.put(x, y + i, z, CRYSTAL + hue);
          for (const [a, b] of [[1, 0], [0, 1], [-1, 0]]) for (let i = 0; i <= tall * rnd(x + a, 23, z + b) * 0.8; i++) this.put(x + a, y + i, z + b, CRYSTAL + hue);
          this.things.push([CLUSTER[hue], x, y + tall + 1, z, 0, hue]);
        } else if ((patch > 0.56 && n > 0.72) || n > 0.97) this.things.push([rnd(x, 24, z) > 0.6 ? CLUSTER[hue] : BUD[hue], x, y + 1, z, 0, hue]);
      }
    this.things = this.things.filter(([, x, y, z]) => this.open(x, y, z));
  }
}

/** Trees that are still small, on a slab of roof, to see how one grows. */
class Nursery extends Room {
  constructor() {
    super(46, 25, 17);
    for (let x = 0; x < 46; x++) for (let z = 0; z < 17; z++) for (let y = 22; y < 25; y++) this.set(x, y, z, y === 22 && noise(x / 3, 1, z / 3, 40) > 0.45 ? CALCITE : SLATE);
    this.spots = [[8, 8], [23, 8], [38, 8]];
    this.tree(0, 8, 8, 17, 5.6, 10);
    this.tree(1, 23, 8, 15, 7, 10);
    this.tree(2, 38, 8, 15, 5.6, 10);
    this.fringe();
  }
}

/** Three trunks with a thin branch each, to look at the sloths from near. */
class Perch extends Room {
  constructor() {
    super(15, 8, 5);
    this.spots = [3, 7, 11];
    for (let x = 0; x < 15; x++) for (let z = 0; z < 5; z++) for (let y = 6; y < 8; y++) this.set(x, y, z, y === 6 && noise(x / 3, 1, z / 3, 40) > 0.5 ? CALCITE : SLATE);
    this.spots.forEach((x, hue) => {
      for (let y = 1; y < 6; y++) this.lay(x, y, 0, hue);
      for (const [a, b] of [[-1, 0], [1, 0], [0, 1]]) this.lay(x + a, 5, b, hue, a ? 1 : 2);
      this.things.push([CLUSTER[hue], x + 1, 4, 0, 1, hue]);
    });
  }
  /** The branches are four pixels thick. */
  rods(light) {
    const bag = new Bag();
    this.spots.forEach((x, hue) => rod(bag, hue, [x * 16 + 6, 38, 16], light));
    return bag.full;
  }
}
/** A branch four pixels thick and three blocks long that points to the front. */
function rod(bag, hue, lo, light) {
  for (let side = 0; side < 5; side++)
    for (let k = 0; k < (side === 4 ? 1 : 3); k++) {
      const [a, b] = [[lo[0], lo[1], lo[2] + k * 16], [lo[0] + 4, lo[1] + 4, lo[2] + 16 + k * 16]];
      if (side === 4) b[2] = lo[2] + 48;
      const uv = side === 4 ? uvOf(HUES[hue] + '_log_top', 6, 6, 4, 4) : uvOf(HUES[hue] + '_log', 5, 0, 4, 16);
      bag.quad(sideOf(a, b, side), SIX[side], side === 2 || side === 3 ? uv.map((_, i) => uv[(i + 1) % 4]) : uv, [...light.map((v) => v * SHADES[side] * 1.3), 1]);
    }
}
/** A clearing to try the clothes on, next to a branch with a sloth. */
class Grove extends Room {
  constructor() {
    super(13, 9, 9);
    for (let x = 0; x < 13; x++) for (let z = 0; z < 9; z++) {
      if (Math.hypot((x - 6) / 6.6, (z - 4) / 4.6) < 1) this.set(x, 0, z, noise(x / 3, 0, z / 3, 41) > 0.5 ? CALCITE : BASALT);
      if (z < 5) this.set(x, 8, z, noise(x / 3, 1, z / 3, 40) > 0.5 ? CALCITE : SLATE);
    }
    for (let y = 3; y < 8; y++) this.lay(2, y, 1, 0);
    for (const [a, b] of [[-1, 0], [1, 0], [0, 1], [2, 0]]) this.lay(2 + a, 7, 1 + b, 0, a ? 1 : 2);
    for (const [x, y] of [[10, 1], [11, 1], [10, 2], [11, 2], [10, 3], [12, 1]]) this.set(x, y, 1, CRYSTAL + 1);
    this.things.push(['violet_drops', 2, 2, 1, 1, 0], ['violet_cluster', 3, 6, 1, 1, 0], ['violet_drops', 4, 6, 1, 1, 0], ['rose_cluster', 10, 4, 1, 0, 1], ['rose_bud', 11, 3, 1, 0, 1], ['rose_bud', 9, 1, 2, 0, 1], ['honey_bud', 3, 1, 6, 0, 2], ['honey_cluster', 2, 1, 5, 0, 2], ['violet_bud', 10, 1, 6, 0, 0], ['violet_cluster', 8, 1, 2, 0, 0]);
  }
}
/** A corner of a tunnel with a barrel for a table. Ores hide one block deep in its wall. */
class Pantry extends Room {
  constructor() {
    super(17, 9, 11);
    for (let x = 0; x < 17; x++) for (let y = 0; y < 9; y++) for (let z = 0; z < 11; z++) {
      const n = noise(x / 5, y / 4, z / 5, 3);
      if (y === 0 || z < 3 || (z === 3 && noise(x / 3, y / 3, 1, 43) > 0.62 && (x < 5 || x > 12))) this.set(x, y, z, y === 0 && z > 2 ? (n > 0.6 ? TUFF : SLATE) : n > 0.66 ? TUFF : n < 0.3 ? COBBLE : SLATE);
    }
    this.veins = [[ORE, [[8, 4], [9, 4], [8, 5], [9, 5], [10, 4]]], [ORE + 1, [[13, 6], [13, 5]]], [ORE + 2, [[3, 6], [4, 6], [4, 7], [5, 6], [3, 5]]], [ORE + 3, [[12, 2], [13, 2], [14, 2], [13, 1], [12, 3]]], [ORE, [[1, 2], [2, 2], [2, 3]]], [ORE + 2, [[6, 1], [6, 2], [7, 1]]]].map(([what, cells]) => ({ what, cells: cells.map(([x, y]) => [x, y, 1]) }));
    for (const { what, cells } of this.veins) for (const c of cells) this.set(...c, what);
    this.set(8, 1, 7, BARREL);
    this.things.push(['violet_cluster', 1, 1, 5, 0, 0], ['violet_bud', 2, 1, 4, 0, 0], ['rose_cluster', 14, 1, 4, 0, 1], ['honey_bud', 15, 1, 5, 0, 2], ['honey_cluster', 15, 6, 3, 4, 2]);
  }
}
const hex = (c) => [0, 2, 4].map((k) => parseInt(c.slice(k, k + 2), 16) / 255);
/** Half of the cookie, in pixels around the middle of the ball. */
function halfCookie(side) {
  const bag = new Bag();
  const cells = new Set(DATA.cookie.shell.filter((c) => c[4] === side).map(([x, y, z]) => [x, y, z].join()));
  const blank = uvOf('blank');
  for (const [x, y, z, colour, s] of DATA.cookie.shell) {
    if (s !== side) continue;
    SIX.forEach((n, k) => { if (!cells.has([x + n[0], y + n[1], z + n[2]].join())) bag.quad(sideOf([x, y, z], [x + 1, y + 1, z + 1], k), n, blank, [...hex(colour).map((v) => v * (0.35 + SHADES[k] * 0.55)), 1]); });
  }
  for (const { at, way, long, wide, side: s, colours } of DATA.cookie.crystals) {
    if (s !== side) continue;
    const b = Math.abs(way[1]) > 0.8 ? [1, 0, 0] : [0, 1, 0];
    const cross = (p, q) => [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    const u = cross(way, b).map((v, _, a) => v / Math.hypot(...a));
    const v = cross(way, u);
    // The foot, the body and a thinner tip.
    [[0, 0.45, 1], [0.45, 0.85, 1], [0.85, 1.12, 0.6]].forEach(([from, to, thin], i) => {
      const [tint, r] = [hex(colours[i]), (wide * thin) / 2];
      const p = (a, c, f) => at.map((q, k) => q + way[k] * long * f + u[k] * a * r + v[k] * c * r);
      const ring = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
      ring.forEach(([a, c], k) => { const [d, e] = ring[(k + 1) % 4]; bag.quad([p(a, c, from), p(d, e, from), p(d, e, to), p(a, c, to)], SIX[0], blank, [...tint.map((q) => q * [0.86, 1, 1.12, 0.94][k]), 1]); });
      bag.quad(ring.map(([a, c]) => p(a, c, to)), SIX[0], blank, [...tint.map((q) => Math.min(1.2, q * 1.15)), 1]);
    });
  }
  return bag.full;
}
/** Boxes of a dish, each with the name of its material. */
function dish(boxes) {
  const bag = new Bag();
  for (const [x, y, z, X, Y, Z, m] of boxes) for (let k = 0; k < 6; k++) {
    const [w, h] = [k < 2 || k > 3 ? X - x : Z - z, k < 2 ? Z - z : Y - y];
    const u = k < 2 || k > 3 ? x : z;
    bag.quad(sideOf([x - 8, y, z - 8], [X - 8, Y, Z - 8], k), SIX[k], uvOf('gear_' + m, Math.min(16 - w, u), Math.min(16 - h, k < 2 ? z : 1), w, h), [SHADES[k], SHADES[k], SHADES[k], 1]);
  }
  return bag.full;
}
/** The body of a player for a model with the bones of one. The front looks along +z. */
function bodyOf(model) {
  const verts = [];
  for (const [name, from, [w, h, d], [u, v]] of [['head', [-4, 24, -4], [8, 8, 8], [0, 0]], ['body', [-4, 12, -2], [8, 12, 4], [16, 16]], ['arm_r', [-8, 12, -2], [4, 12, 4], [40, 16]], ['arm_l', [4, 12, -2], [4, 12, 4], [32, 48]], ['leg_r', [-4, 0, -2], [4, 12, 4], [0, 16]], ['leg_l', [0, 0, -2], [4, 12, 4], [16, 48]]]) {
    const bone = model.bones.findIndex((b) => b.name === name);
    const { pivot } = model.bones[bone];
    const to = from.map((q, i) => q + [w, h, d][i]);
    // The left side and the back run the other way round in a skin.
    [[u + d, v, w, d], [u + d + w, v, w, d], [u + d + w + d, v + d, -d, h], [u, v + d, d, h], [u + d, v + d, w, h], [u + d + w + d + w, v + d, -w, h]].forEach(([a, b, c, e], side) => {
      const uv = [[a, b], [a + c, b], [a + c, b + e], [a, b + e]];
      sideOf(from, to, side).forEach((p, k) => verts.push(...p.map((q, i) => q - pivot[i]), ...SIX[side], uv[k][0] / 64, uv[k][1] / 64, 1, 1, 1, 1, bone, 0, 0, 0));
    });
  }
  return verts;
}

/* ---------------------------------------------------------- meshes */

/** Corners for a mesh, in an array that grows. */
class Bag {
  data = new Float32Array(1 << 20);
  n = 0;
  quad(corners, normal, uv, tints) {
    if (this.n + 4 * STRIDE > this.data.length) { const more = new Float32Array(this.data.length * 2); more.set(this.data); this.data = more; }
    const d = this.data;
    for (let k = 0; k < 4; k++) {
      const i = this.n;
      const t = tints[k].length ? tints[k] : tints;
      d[i] = corners[k][0]; d[i + 1] = corners[k][1]; d[i + 2] = corners[k][2];
      d[i + 3] = normal[0]; d[i + 4] = normal[1]; d[i + 5] = normal[2];
      d[i + 6] = uv[k][0]; d[i + 7] = uv[k][1];
      d[i + 8] = t[0]; d[i + 9] = t[1]; d[i + 10] = t[2]; d[i + 11] = t[3] ?? 1;
      this.n += STRIDE;
    }
    if (this.last) this.last.at(-1)[1] = this.n;
  }
  get full() { return this.data.subarray(0, this.n); }
  /** Says which part of the room the next faces belong to. */
  at(p) {
    const key = p.map((v) => v >> 4).join();
    this.parts ??= new Map();
    if (!this.parts.has(key)) this.parts.set(key, { middle: p.map((v) => ((v >> 4) * 16 + 8) * 16), runs: [] });
    const { runs } = this.parts.get(key);
    if (this.last !== runs) runs.push([this.n, this.n]);
    this.last = runs;
  }
  /** The faces part by part. Clear things have to be drawn from the far ones to the near ones. */
  sorted() {
    const data = new Float32Array(this.n);
    const parts = [];
    let n = 0;
    for (const { middle, runs } of this.parts?.values() ?? []) {
      const start = n;
      for (const [a, b] of runs) { data.set(this.data.subarray(a, b), n); n += b - a; }
      parts.push({ middle, start: start / STRIDE / 4, count: (n - start) / STRIDE / 4 });
    }
    return { data, parts };
  }
}
const SHADES = [1, 0.58, 0.72, 0.72, 0.88, 0.88];
// Crystal is lit from inside, so its lower sides stay bright.
const GLASS = [1.16, 0.84, 0.92, 0.92, 1.06, 1.06];
const uvOf = (name, x = 0, y = 0, w = 16, h = 16) => {
  const e = 0.03;
  const n = NAMES.length;
  const at = (u, v) => [(TILE[name] + u / 16) / n, v / 16];
  return [at(x + e, y + e), at(x + w - e, y + e), at(x + w - e, y + h - e), at(x + e, y + h - e)];
};
/** Corners of one side of a box, the top left of its picture first. */
const sideOf = (from, to, side) => {
  const [normal, out, across, down] = SIDES[side];
  const [d0, d1] = down === 1 ? [to[1], from[1]] : [from[2], to[2]];
  return [[from[across], d0], [to[across], d0], [to[across], d1], [from[across], d1]].map(([a, d]) => {
    const p = [0, 0, 0];
    [p[normal], p[across], p[down]] = [(out ? to : from)[normal], a, d];
    return p;
  });
};
/** A crossed picture that grows away from a side of a block. */
function sprout(bag, name, [x, y, z], side, light) {
  const up = SIX[side];
  const [a, b] = side < 2 ? [[1, 0, 0], [0, 0, 1]] : side < 4 ? [[0, 1, 0], [0, 0, 1]] : [[1, 0, 0], [0, 1, 0]];
  const foot = [x, y, z].map((v, i) => v * 16 + 8 - up[i] * 8);
  const uv = uvOf(name);
  for (const s of [1, -1]) {
    const d = [0, 1, 2].map((i) => (a[i] + b[i] * s) * 7.2);
    const at = (k, h) => foot.map((v, i) => v + d[i] * k + up[i] * h * 16);
    bag.quad([at(-1, 1), at(1, 1), at(1, 0), at(-1, 0)], up, uv, light);
  }
}
/** Crystals shine by themselves, in full at their edges and a little less in the corners. */
const own = (lit, hue, shade) => OWN[hue].map((v, i) => Math.min(1.25, (v * 0.86 + lit[i] * 0.16) * shade));

const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
const TURNS = [[0, 0, 0], [180, 0, 0], [0, 0, -90], [0, 0, 90], [90, 0, 0], [-90, 0, 0]];
const FACETS = {};
/** The faces of a model, ready to be put down: corners around the middle of the block, normals and pictures. */
function facets(name, side, turn) {
  return (FACETS[[name, side, turn]] ??= (() => {
    const spin = M.mul(M.bone([0, 0, 0], TURNS[side], [1, 1, 1]), M.bone([0, 0, 0], [0, turn * 90, 0], [1, 1, 1]));
    return DATA.models[name].flatMap(({ from, to, rotation: r, faces }) => {
      const own = M.bone(r.origin.map((v) => v - 8), [r.x, r.y, r.z], [1, 1, 1]);
      return MC.flatMap((key, k) => {
        const f = faces[key];
        if (!f) return [];
        const move = (p) => go(spin, go(own, p.map((v, i) => v - r.origin[i])));
        const c = sideOf(from, to, k).map(move);
        const [o, tip] = [move(r.origin), move(r.origin.map((v, i) => v + SIX[k][i]))];
        const n = tip.map((v, i) => v - o[i]);
        const uv = uvOf(DATA.pictures[name], f.uv[0], f.uv[1], f.uv[2] - f.uv[0], f.uv[3] - f.uv[1]);
        const order = front(c, n) ? [0, 1, 2, 3] : [3, 2, 1, 0];
        return [{ c: order.map((i) => c[i]), uv: order.map((i) => uv[i]), n }];
      });
    });
  })());
}
/** Puts a crystal on the side of a block. */
function stand(bag, name, [x, y, z], side, light) {
  for (const { c, uv, n } of facets(name, side, Math.floor(rnd(x, y, z + 5) * 4))) bag.quad(c.map((p) => [p[0] + x * 16 + 8, p[1] + y * 16 + 8, p[2] + z * 16 + 8]), n, uv, [...light, 1]);
}
/** Turns a face so that its front looks along the normal, for meshes that hide their backs. */
const front = (c, n) => {
  const [u, v] = [1, 2].map((k) => c[k].map((q, i) => q - c[0][i]));
  return (u[1] * v[2] - u[2] * v[1]) * n[0] + (u[2] * v[0] - u[0] * v[2]) * n[1] + (u[0] * v[1] - u[1] * v[0]) * n[2] > 0;
};
/**
 * `glass` makes the mesh of the crystals and leaves out the rest. `keep` picks blocks by their height, and `soft` is even
 * light for a table.
 */
function build(room, { glass = false, keep = () => true, only = () => true, soft, wet = false } = {}) {
  const bag = new Bag();
  const { w, h, l } = room;
  const seen = (what, x, y, z) => { const v = room.get(x, y, z); return v === AIR || (crystal(v) && v !== what); };
  for (let y = 0; y < h; y++) {
    if (!keep(y)) continue;
    for (let z = 0; z < l; z++)
      for (let x = 0; x < w; x++) {
        const what = room.cells[room.id(x, y, z)];
        if (what === AIR || crystal(what) !== glass || !only(what)) continue;
        // The bed of the lake lies under the mirror, where nobody sees it.
        if (wet && y < LAKE) continue;
        const look = LOOKS[what];
        const hue = glass ? what - CRYSTAL : -1;
        const p = [x, y, z];
        for (let side = 0; side < 6; side++) {
          const n = SIX[side];
          const q = [x + n[0], y + n[1], z + n[2]];
          if (!room.inside(...q) ? !soft : !(glass ? room.open(...q) : seen(what, ...q))) continue;
          const axes = [0, 1, 2].filter((i) => !n[i]);
          let corners = sideOf(p.map((v) => v * 16), p.map((v) => v * 16 + 16), side);
          let tints = corners.map((c) => {
            const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (c[i] > p[i] * 16 ? 1 : -1) : v)));
            const d = q.map((v, j) => a[j] + b[j] - v);
            let lit = soft ?? room.shine([q, a, b, d]);
            // The crystal around a buried thing lights it from all sides.
            if (what >= DIAMOND) lit = lit.map((v) => 0.62 + v * 0.45);
            if (glass) return [...own(lit, hue, GLASS[side]), 1];
            const shut = [a, b, d].filter((o) => room.inside(...o) && !room.clear(...o)).length;
            // Wood stands close to the light, and rock doesn't.
            const wood = what >= BARK && what < CRYSTAL;
            const shade = SHADES[side] * (1 - shut * 0.15) * (wood ? 1.4 : 1);
            const even = (lit[0] + lit[1] + lit[2]) / 3;
            return [...lit.map((v) => Math.min(1.2, (wood ? mix(v, even, 0.45) : v) * shade)), 1];
          });
          let uv = uvOf(look[side === 0 ? 0 : side === 1 ? 2 : 1] ?? look[0]);
          if (glass) {
            // The game may pick one of several pictures for a block.
            if (rnd(x, y * 3 + side, z) < 0.08) uv = uvOf(look[0] + '_flash');
          } else if (what >= BARK && what < CRYSTAL) {
            const id = room.id(x, y, z);
            const grain = room.grain.get(id) ?? 0;
            if (rnd(x, y, z + 77) < 0.13) uv = uvOf(look[0] + '_split');
            if (room.cut.has(id) && side >> 1 === grain) uv = uvOf(look[0] + '_top');
            else if ((grain === 1 && side >> 1 !== 1) || (grain === 2 && side >> 1 === 1) || (grain === 0 && side < 2)) uv = uv.map((_, i) => uv[(i + 1) % 4]);
          }
          if (what === BASALT || what === CALCITE) { const turn = Math.floor(rnd(x, y, z) * 4); uv = uv.map((_, i) => uv[(i + turn) % 4]); }
          if (glass) bag.at(p);
          if (glass && !front(corners, n)) [corners, uv, tints] = [corners, uv, tints].map((list) => [...list].reverse());
          bag.quad(corners, n, uv, tints);
        }
      }
  }
  if (glass) for (const [name, x, y, z, side, hue] of room.things) if (keep(y)) { bag.at([x, y, z]); stand(bag, name, [x, y, z], side, own(soft ?? room.shine([[x, y, z]]), hue, 1)); }
  return glass ? bag.sorted() : bag.full;
}
/** The crystal around something buried. It is a mesh of its own, so that it can break. */
function shell(gem) {
  const bag = new Bag();
  for (const cell of gem.cells) {
    const p = cell.split(',').map(Number);
    SIX.forEach((n, side) => {
      if (gem.cells.has(p.map((v, i) => v + n[i]).join()) || side === 1) return;
      const lo = p.map((v) => v * 16);
      let corners = sideOf(lo, lo.map((v) => v + 16), side);
      let uv = uvOf(HUES[gem.hue] + (rnd(p[0], p[1] * 3 + side, p[2]) < 0.08 ? '_crystal_flash' : '_crystal'));
      if (!front(corners, n)) [corners, uv] = [corners, uv].map((list) => [...list].reverse());
      bag.quad(corners, n, uv, [...OWN[gem.hue].map((v) => v * GLASS[side]), 0.85]);
    });
  }
  return bag.full;
}
/** Someone to measure the cave by, two blocks tall. They look away from the camera. */
function person([x, y, z], light) {
  const bag = new Bag();
  const k = 0.9375;
  for (const [from, to, [u, v], [w, h, d]] of [
    [[-4, 24, -4], [4, 32, 4], [0, 0], [8, 8, 8]], [[-4, 12, -2], [4, 24, 2], [16, 16], [8, 12, 4]],
    [[4, 12, -2], [8, 24, 2], [40, 16], [4, 12, 4]], [[-8, 12, -2], [-4, 24, 2], [32, 48], [4, 12, 4]],
    [[0, 0, -2], [4, 12, 2], [0, 16], [4, 12, 4]], [[-4, 0, -2], [0, 12, 2], [16, 48], [4, 12, 4]],
  ]) {
    const windows = [[u + d, v, w, d], [u + d + w, v, w, d], [u, v + d, d, h], [u + d + w, v + d, d, h], [u + 2 * d + w, v + d, w, h], [u + d, v + d, w, h]];
    windows.forEach(([a, b, c, e], side) => {
      const at = (p) => p.map((q, i) => [x, y, z][i] * 16 + q * k);
      const uv = [[a, b], [a + c, b], [a + c, b + e], [a, b + e]].map(([p, q]) => [p / 64, q / 64]);
      bag.quad(sideOf(at(from), at(to), side), SIX[side], uv, [...light.map((q) => q * SHADES[side]), 1]);
    });
  }
  return bag.full;
}
