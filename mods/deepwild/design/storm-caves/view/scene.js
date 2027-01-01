// The worlds of the preview, in blocks: a cut through the desert with its caves, and small stages for the mobs, the plants
// and the lights. A mock-up for looking at the idea, not the generator.
const NAMES = [...Object.keys(DATA.tiles), 'blank', 'puff', 'beam'];
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, i]));
/** The sheet of all pictures: how many beside and below each other. */
const SHEET = [48, Math.ceil(NAMES.length / 48)];
const FULL = 20;
// top, side, bottom
const LOOKS = {
  AIR: null,
  WATER: ['water_still'],
  SAND: ['sand'],
  SMOOTH: ['sandstone_top'],
  STONE_SAND: ['sandstone_top', 'sandstone', 'sandstone_bottom'],
  RED: ['red_sandstone_top'],
  CLAY: ['terracotta'],
  ORANGE: ['orange_terracotta'],
  WHITE: ['white_terracotta'],
  YELLOW: ['yellow_terracotta'],
  ROCK: ['stone'],
  GRANITE: ['granite'],
  TUFF: ['tuff'],
  SLATE: ['deepslate_top', 'deepslate'],
  PLANKS: ['oak_planks'],
  SUSPECT: ['suspicious_sand_0'],
};
const KIND = Object.fromEntries(Object.keys(LOOKS).map((name, i) => [name, i]));
const FACES_OF = Object.values(LOOKS);
const TINTED = {};
const { AIR, WATER } = KIND;
const RIM = Object.fromEntries(Object.entries({ sand: 'SAND SMOOTH STONE_SAND SUSPECT', white: 'WHITE', clay: 'RED CLAY ORANGE YELLOW', stone: 'ROCK', granite: 'GRANITE', tuff: 'TUFF', slate: 'SLATE' }).flatMap(([rock, names]) => names.split(' ').map((n) => [KIND[n], rock])));
/** After so many blocks the next beat follows. */
const BEAT = 22;

const rnd = (x, y = 0, z = 0) => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const noise = (x, y, z, s = 0) => {
  const i = Math.floor(x), j = Math.floor(y), k = Math.floor(z);
  let a = x - i, b = y - j, c = z - k;
  a *= a * (3 - 2 * a);
  b *= b * (3 - 2 * b);
  c *= c * (3 - 2 * c);
  const row = (v, w) => rnd(i + s * 57, v, w) * (1 - a) + rnd(i + 1 + s * 57, v, w) * a;
  const side = (w) => row(j, w) * (1 - b) + row(j + 1, w) * b;
  return side(k) * (1 - c) + side(k + 1) * c;
};
const ease = (t) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
const mix = (a, b, f) => a.map((v, i) => v + (b[i] - v) * f);
const SIX = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const SHADES = [1, 0.58, 0.72, 0.72, 0.88, 0.88];
const BASE = [0.21, 0.19, 0.2];

/** Blocks with two kinds of light: `sky` comes from the desert, `lamp` from flowers that open at night. */
class World {
  constructor(W, H, L) {
    Object.assign(this, { W, H, L, cells: new Uint8Array(W * H * L), sky: new Uint8Array(W * H * L), lamp: new Uint8Array(W * H * L), near: new Uint8Array(W * H * L), things: [], pipes: new Map() });
  }
  id(x, y, z) { return (y * this.L + z) * this.W + x; }
  inside(x, y, z) { return x >= 0 && y >= 0 && z >= 0 && x < this.W && y < this.H && z < this.L; }
  get(x, y, z) { return this.inside(x, y, z) ? this.cells[this.id(x, y, z)] : KIND.SLATE; }
  set(x, y, z, v) { if (this.inside(x, y, z)) this.cells[this.id(x, y, z)] = v; }
  open(x, y, z) { return this.get(x, y, z) <= WATER; }
  /** `fade` is how much light every block takes away. */
  flood(field, seeds, fade = this.fade ?? 1) {
    const queue = [];
    const seed = (x, y, z, v) => { if (v > 0 && this.inside(x, y, z) && this.open(x, y, z) && field[this.id(x, y, z)] < v) { field[this.id(x, y, z)] = v; queue.push(x, y, z); } };
    for (const s of seeds) seed(...s);
    for (let i = 0; i < queue.length; i += 3) {
      const v = field[this.id(queue[i], queue[i + 1], queue[i + 2])] - fade;
      for (const [a, b, c] of SIX) seed(queue[i] + a, queue[i + 1] + b, queue[i + 2] + c, v);
    }
  }
  /** Daylight from above, and out of every open end of a fulgurite. */
  daylight() {
    const seeds = [];
    for (let x = 0; x < this.W; x++) for (let z = 0; z < this.L; z++) for (let y = this.H - 1; y >= 0 && this.open(x, y, z); y--) seeds.push([x, y, z, FULL]);
    for (const [id, { ends, dark }] of this.pipes) {
      if (dark) continue;
      const [x, y, z] = this.where(id);
      seeds.push([x, y, z, 15]);
      if (ends) for (let i = 0; this.open(x, y - i, z) && this.inside(x, y - i, z); i++) seeds.push([x, y - i, z, Math.max(13, 20 - Math.floor(i / 6))]);
    }
    this.flood(this.sky, seeds);
    // A vein in the rock gives a little light of its own.
    const veins = [...this.pipes].filter(([, p]) => p.host && !p.dark && p.beat !== undefined).map(([id]) => this.where(id));
    this.flood(this.near, veins.flatMap(([x, y, z]) => SIX.map(([a, b, c]) => [x + a, y + b, z + c, 7])), 1);
  }
  /** The first free block above the floor under a point. */
  ground(x, y, z) {
    let [i, j, k] = [x, y, z].map(Math.floor);
    while (j > 1 && this.open(i, j - 1, k)) j--;
    return j;
  }
  where(id) { return [id % this.W, Math.floor(id / this.W / this.L), Math.floor(id / this.W) % this.L]; }
  /** Fulgurite through these cells, one after the other. In rock and sand it lies inside the block: `host`. */
  pipe(cells, ends = false) {
    cells.forEach(([x, y, z], i) => {
      if (!this.inside(x, y, z)) return;
      const id = this.id(x, y, z);
      const p = this.pipes.get(id) ?? { to: new Set(), host: !this.open(x, y, z) };
      for (const q of [cells[i - 1], cells[i + 1]]) {
        const side = q ? SIX.findIndex((n) => n.every((v, k) => v === q[k] - [x, y, z][k])) : -1;
        if (side >= 0) p.to.add(MC[side]);
      }
      if (ends && i === cells.length - 1) p.ends = true;
      this.pipes.set(id, p);
    });
  }
  /**
   * A vein that shows on walls and roofs: from place to place on the way that has the most rock with an open side. The beat
   * runs along it, away from the first place. `from` is how far the beat has come there.
   */
  vein(places, { from = 0, seed = 1, twigs = true } = {}) {
    const cells = [];
    for (let i = 1; i < places.length; i++) {
      const way = this.creep(cells.at(-1) ?? this.rockAt(places[i - 1]), this.rockAt(places[i]), seed);
      cells.push(...(cells.length ? way.slice(1) : way));
    }
    this.pipe(cells);
    cells.forEach((p, i) => this.mark(p, from + i, seed));
    if (!twigs) return cells;
    for (let i = 5; i < cells.length - 3; i += 5 + Math.floor(rnd(i, seed, 5) * 6)) {
      const [x, y, z] = cells[i];
      const to = [x + Math.round((rnd(i, seed, 6) - 0.5) * 7), y + Math.round((rnd(i, seed, 7) - 0.4) * 7), z + Math.round((rnd(i, seed, 8) - 0.5) * 7)];
      const twig = this.creep(cells[i], this.rockAt(to), seed + i).slice(0, 6);
      if (twig.length < 3 || twig.slice(1).some((p) => this.pipes.has(this.id(...p)))) continue;
      this.pipe(twig);
      twig.forEach((p, k) => k && this.mark(p, from + i + k, seed, 'thin'));
      this.pipes.get(this.id(...twig.at(-1))).bud = true;
    }
    return cells;
  }
  mark(p, beat, seed, form) {
    const q = this.pipes.get(this.id(...p));
    q.beat ??= beat;
    q.form ??= form ?? ['thin', 'mid', 'mid', 'wide', 'mid', 'wide'][Math.floor(rnd(Math.floor(beat / 5), seed, 9) * 6)];
  }
  bare([x, y, z]) { return SIX.some(([a, b, c]) => this.inside(x + a, y + b, z + c) && this.get(x + a, y + b, z + c) === AIR); }
  /** The rock with an open side that is closest to a place. */
  rockAt([x, y, z]) {
    let [best, far] = [[x, y, z], 1e9];
    for (let a = -6; a <= 6; a++) for (let b = -6; b <= 6; b++) for (let c = -6; c <= 6; c++) {
      const p = [x + a, y + b, z + c];
      const d = a * a + b * b + c * c;
      if (d < far && this.inside(...p) && !this.open(...p) && this.bare(p) && this.get(x + a, y + b + 1, z + c) !== AIR) (best = p), (far = d);
    }
    return best;
  }
  creep(from, to, seed) {
    const cost = new Map([[this.id(...from), 0]]);
    const back = new Map();
    const rows = [[from]];
    const goal = this.id(...to);
    for (let d = 0; d < rows.length && d < 600; d++) for (const p of rows[d] ?? []) {
      const id = this.id(...p);
      if (id === goal) d = 1e9;
      if (cost.get(id) < d) continue;
      for (const n of SIX) {
        const q = p.map((v, i) => v + n[i]);
        if (!this.inside(...q) || this.open(...q)) continue;
        const floor = this.get(q[0], q[1] + 1, q[2]) === AIR;
        const c = d + (this.bare(q) ? (floor ? 7 : 2) : 6) + Math.floor(rnd(q[0] + seed * 31, q[1], q[2]) * 4);
        const k = this.id(...q);
        if (c >= (cost.get(k) ?? 1e9)) continue;
        cost.set(k, c);
        back.set(k, id);
        (rows[c] ??= []).push(q);
      }
    }
    const out = [];
    for (let id = goal; id !== undefined; id = back.get(id)) out.unshift(this.where(id));
    return out;
  }
  /** How much of both lights is around a point, from the open blocks that touch it. */
  shine(blocks) {
    let [s, l, g, n] = [0, 0, 0, 0];
    for (const [x, y, z] of blocks)
      if (this.inside(x, y, z) && this.open(x, y, z)) {
        const i = this.id(x, y, z);
        s += this.sky[i];
        l += this.lamp[i];
        g += this.near[i];
        n++;
      }
    return n ? [Math.min(0.8, (s / n / FULL) ** 1.35), (l / n / FULL) ** 1.2, 0.2 * (g / n / 7) ** 1.4] : [0, 0, 0];
  }
}

/* ------------------------------------------------------------ the caves */

/** The light in a vein swells quickly where the beat comes by, and dies away slowly. It never goes out. */
const BEATS = FRAG.replace('G.z*core;', 'G.z*core*beat(C.a);').replace('void main(){', 'float beat(float a){ if(a>.99) return 1.; float k=fract(time*.24-a/.98); return .24+.76*smoothstep(0.,.12,k)*(1.-smoothstep(.12,.62,k)); }\nvoid main(){');

const CUT = 23;
const HOLLOW = { x: 41, y: 31, z: 22 };
const DUNE = (x, z) => 57 + Math.round(noise(x / 14, 0, z / 14, 40) * 5 + noise(x / 5, 0, z / 5, 41));
const ROOMS = [[HOLLOW.x, HOLLOW.y, HOLLOW.z, 10.5, 6, 9], [67, 20, 21, 7, 4.6, 6]];
const TUNNELS = [
  [2.7, [7, 60, 22], [13, 52, 22], [20, 45, 21], [27, 38, 22], [34, 32, 22]],
  [2.5, [48, 32, 21], [55, 36, 21], [62, 40, 22], [72, 41, 21], [82, 46, 22], [96, 44, 21]],
  [2.6, [46, 28, 22], [53, 23, 21], [60, 20, 22], [67, 20, 21]],
  [2.4, [73, 20, 22], [84, 25, 21], [97, 23, 22]],
  [2.4, [64, 16, 21], [54, 10, 22], [42, 9, 21], [30, 12, 22], [18, 9, 21], [3, 11, 22]],
  [2.9, [41, 30, 15], [43, 29, 9], [39, 28, 2]],
  [2.3, [33, 28, 21], [24, 24, 21], [14, 23, 22], [2, 20, 21]],
  [2.1, [62, 40, 22], [68, 34, 21], [77, 33, 22], [88, 35, 21]],
];
// From where in the desert a bolt goes to which place, how far it hangs there, and whether it has gone dark.
const BOLTS = [
  [[47, 25], [42, 31, 24], 3], [[29, 20], [35, 31, 23], 2], [[58, 23], [62, 40, 22], 1], [[87, 21], [83, 46, 22], 1], [[74, 24], [67, 20, 21], 2],
  [[92, 23], [85, 25, 21], 1], [[16, 21], [23, 24, 21], 1], [[52, 21], [49, 10, 22], 1], [[37, 12], [41, 31, 16], 2, true],
];
const PALE = 'SMOOTH STONE_SAND SMOOTH SMOOTH STONE_SAND ORANGE SMOOTH STONE_SAND SMOOTH WHITE SMOOTH STONE_SAND SMOOTH YELLOW SMOOTH STONE_SAND CLAY SMOOTH'.split(' ').map((n) => KIND[n]);

class Caves extends World {
  constructor() {
    super(100, 68, 44);
    this.surface = 56;
    this.cells.fill(KIND.SLATE);
    this.carve();
    BOLTS.forEach((b, i) => this.bolt(i + 3, ...b));
    this.rock();
    this.vein([[31, 34, 17], [36, 36, 15], [47, 36, 15], [51, 31, 19]], { seed: 3 });
    this.vein([[31, 33, 28], [30, 36, 23], [37, 37, 27], [46, 37, 29], [52, 33, 26]], { from: 9, seed: 8 });
    this.vein([[56, 37, 19], [64, 41, 19], [74, 42, 18]], { from: 20, seed: 5 });
    this.vein([[70, 22, 17], [80, 24, 18], [90, 25, 18]], { from: 14, seed: 6 });
    this.vein([[60, 14, 18], [48, 11, 18], [34, 13, 18], [20, 11, 18]], { from: 3, seed: 7 });
    this.daylight();
    this.plant();
  }
  carve() {
    const { W, H, L } = this;
    for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) for (let y = DUNE(x, z) + 1; y < H; y++) this.set(x, y, z, AIR);
    // The floor of a passage is flat, so its lower part stays.
    const ball = (cx, cy, cz, rx, ry, rz) => {
      for (let x = Math.floor(cx - rx - 1); x <= cx + rx + 1; x++) for (let y = Math.floor(cy - ry - 1); y <= cy + ry + 1; y++) for (let z = Math.floor(cz - rz - 1); z <= cz + rz + 1; z++) {
        if (x < 1 || z < 1 || x > W - 2 || z > L - 2 || y < 2) continue;
        const d = Math.hypot((x - cx) / rx, (y - cy) / ry, (z - cz) / rz) + (noise(x / 4, y / 3, z / 4) - 0.5) * 0.55;
        if (d < 1 && y - cy > -0.62 * ry + (noise(x / 5, 2, z / 5, 9) - 0.5) * 1.6) this.set(x, y, z, AIR);
      }
    };
    for (const r of ROOMS) ball(...r);
    // Room for the viewer.
    ball(HOLLOW.x + 0.5, HOLLOW.y + 0.6, 32, 12.5, 7, 10);
    for (const [r, ...way] of TUNNELS) for (let i = 1; i < way.length; i++) {
      const [a, b] = [way[i - 1], way[i]];
      const n = Math.ceil(Math.hypot(...a.map((v, k) => v - b[k])) * 1.5);
      for (let k = 0; k <= n; k++) { const p = mix(a, b, k / n); const wide = r * (0.86 + noise(p[0] / 4, p[1] / 4, i, 12) * 0.34); ball(p[0], p[1], p[2], wide, wide * 1.12, wide); }
    }
  }
  /** A bolt goes down in runs and steps aside until it is above its place. Then it breaks through the roof. */
  bolt(seed, [x, z], [tx, ty, tz], hang, dark) {
    let y = DUNE(x, z) + 2;
    let roof = ty;
    while (this.open(tx, roof + 1, tz)) roof++;
    const cells = [[x, y, z]];
    const step = (a, b, c) => cells.push([(x += a), (y += b), (z += c)]);
    step(0, -1, 0);
    for (let i = 0; y > roof + 3; i++) {
      for (let k = 0, n = 1 + Math.floor(rnd(seed, i, 2) * 3); k < n && y > roof + 2; k++) step(0, -1, 0);
      const need = [tx - x, tz - z];
      const along = Math.abs(need[0]) >= Math.abs(need[1]) ? 0 : 1;
      const pull = Math.sign(need[along]) || (rnd(seed, i, 3) > 0.5 ? 1 : -1);
      const way = rnd(seed, i, 4) > 0.24 ? pull : -pull;
      const from = [x, y, z];
      for (let k = 0; k < (rnd(seed, i, 5) > 0.6 ? 2 : 1); k++) step(along ? 0 : way, 0, along ? way : 0);
      if (rnd(seed, i, 6) > 0.62) {
        const [a, b] = along ? [0, -way] : [-way, 0];
        const fork = [from, [from[0] + a, from[1], from[2] + b], [from[0] + a * 2, from[1], from[2] + b * 2], [from[0] + a * 2, from[1] - 1, from[2] + b * 2], [from[0] + a * 2, from[1] - 2, from[2] + b * 2]];
        if (fork.slice(1).every((p) => !this.open(...p) && !this.pipes.has(this.id(...p)))) this.pipe(fork);
      }
    }
    while (x !== tx) step(Math.sign(tx - x), 0, 0);
    while (z !== tz) step(0, 0, Math.sign(tz - z));
    for (let air = 0; air < hang + 1 && y > 3; ) { step(0, -1, 0); if (this.open(x, y, z)) air++; }
    this.pipe(cells, true);
    cells.forEach((p, i) => this.pipes.has(this.id(...p)) && !this.open(...p) && this.mark(p, i, seed));
    if (dark) for (const p of cells) { const q = this.pipes.get(this.id(...p)); if (q) q.dark = true; }
    else this.ends = [...(this.ends ?? []), [x + 0.5, y, z + 0.5, this.ground(x, y, z)]];
  }
  rock() {
    const { W, H, L } = this;
    const far = new Uint8Array(W * H * L).fill(9);
    let edge = [];
    for (let i = 0; i < far.length; i++) if (this.cells[i] === AIR && this.where(i)[1] < 60) (far[i] = 0), edge.push(i);
    for (let d = 1; d < 6; d++) {
      const next = [];
      for (const i of edge) { const [x, y, z] = this.where(i); for (const [a, b, c] of SIX) if (this.inside(x + a, y + b, z + c)) { const j = this.id(x + a, y + b, z + c); if (far[j] === 9) (far[j] = d), next.push(j); } }
      edge = next;
    }
    for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) {
      const dune = DUNE(x, z);
      const wave = noise(x / 15, 0, z / 15, 60) * 6 + noise(x / 5, 0, z / 5, 61) * 1.4;
      for (let y = 0; y < H; y++) {
        const id = this.id(x, y, z);
        if (this.cells[id] === AIR) continue;
        if (y > dune - 4) this.cells[id] = KIND.SAND;
        else if (far[id] < 3 + noise(x / 4, y / 4, z / 4, 63) * 2.4) this.cells[id] = PALE[(Math.floor(y * 0.78 + wave) + 36) % PALE.length];
        else this.cells[id] = y > dune - 13 + noise(x / 6, 0, z / 6, 64) * 5 ? KIND.STONE_SAND : noise(x / 7, y / 5, z / 7, 65) > 0.72 ? KIND.GRANITE : y > 20 + (noise(x / 4, 0, z / 4, 66) - 0.5) * 8 ? KIND.ROCK : KIND.SLATE;
      }
    }
    this.floors = [];
    for (let x = 1; x < W - 1; x++) for (let z = 1; z < L - 1; z++) for (let y = 2; y < DUNE(x, z) - 3; y++) {
      if (this.open(x, y, z) || this.get(x, y + 1, z) !== AIR || !this.open(x, y + 2, z)) continue;
      const bare = noise(x / 3, y / 3, z / 3, 67) > 0.7;
      if (!bare) for (let i = 0; i < 2; i++) if (!this.open(x, y - i, z)) this.set(x, y - i, z, KIND.SAND);
      if (!bare) this.floors.push([x, y + 1, z]);
    }
  }
  plant() {
    this.flowers = [];
    for (const [x, y, z] of this.floors) {
      const [n, m] = [rnd(x, y * 7 + 31, z), noise(x / 3, y, z / 3, 80)];
      const [sky] = this.shine([[x, y, z]]);
      if (HOLLOW.keep?.some(([a, b, r]) => Math.hypot(x + 0.5 - a, z + 0.5 - b) < r)) continue;
      if (z > 30 && Math.abs(x - 41) < 8) { if (n > 0.9 && z < 34) this.things.push(['short_dry_grass', x, y, z]); continue; }
      if (sky > 0.3 && m > 0.52 && n > 0.86) this.flowers.push(['storm_flower', x, y, z]);
      else if (sky > 0.14 && n > 0.92) this.flowers.push(['living_stones', x, y, z]);
      else if (n > 0.86 && m < 0.5) this.things.push([n > 0.93 ? 'short_dry_grass' : 'tall_dry_grass', x, y, z]);
      else if (n < 0.02) this.things.push(['dead_bush', x, y, z]);
    }
    for (let x = 1; x < this.W - 1; x++) for (let z = 1; z < this.L - 1; z++) {
      const [y, n] = [DUNE(x, z) + 1, rnd(x, 33, z)];
      if (this.get(x, y - 1, z) !== KIND.SAND || this.pipes.has(this.id(x, y, z))) continue;
      if (n > 0.985) this.things.push(['dead_bush', x, y, z]);
      else if (n > 0.965) this.things.push(['short_dry_grass', x, y, z]);
      else if (n < 0.006) for (let i = 0; i < 2; i++) this.things.push(['cactus', x, y + i, z]);
    }
  }
}
// What stands in the hollow keeps its place free of plants.
HOLLOW.keep = [[36.5, 26.5, 1.6], [46.5, 25.5, 1.8], [42, 27, 2], [41.5, 13.5, 2.5]];

/* ------------------------------------------------------- small stages */

/** A corner of a cave, open to the viewer. `roof` is from which column on it has a roof. */
class Stand extends World {
  constructor({ W = 17, L = 9, H = 10, roof = 99, glass = [], dark = false, wall = true, set = () => {} } = {}) {
    super(W, H + 2, L);
    this.fade = 2.4;
    this.surface = H;
    for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) {
      this.set(x, 0, z, KIND.STONE_SAND);
      this.set(x, 1, z, KIND.SAND);
      if (!wall) continue;
      const band = (y) => PALE[(y + 4 + Math.round(noise(x / 6, 0, z / 6, 21) * 1.6)) % PALE.length];
      const thick = 1 + (noise(x / 3, 0, 5, 22) > 0.55 ? 1 : 0);
      const high = x >= roof ? H - 1 : 4 + Math.round(noise(x / 3.5, 1, 5, 23) * 4);
      if (z < thick) for (let y = 2; y < high; y++) this.set(x, y, z, band(y));
      if (x === 0 && roof === 0) for (let y = 2; y < H; y++) this.set(x, y, z, band(y));
      if (x >= roof) {
        const low = 7 - (noise(x / 3, 4, z / 3, 24) > 0.62 ? 1 : 0);
        if (z < L - 2) for (let y = low; y < H; y++) this.set(x, y, z, y > H - 2 ? KIND.SAND : band(y));
        if (x > W - 2 && z < L - 2) for (let y = 2; y < H; y++) this.set(x, y, z, band(y));
      }
    }
    set(this);
    if (glass.length) {
      this.pipe(glass, true);
      if (dark) for (const p of glass) this.pipes.get(this.id(...p)).dark = true;
      else { const [x, y, z] = glass.at(-1); this.ends = [[x + 0.5, y, z + 0.5, this.ground(x, y, z)]]; }
    }
    this.daylight();
    this.flood(this.lamp, this.things.filter(([name]) => LAMPS[name]).map(([name, x, y, z]) => [Math.floor(x), Math.floor(y), Math.floor(z), LAMPS[name]]), 1.5);
  }
}
/* ------------------------------------------------------ the corridor */

const LANE = { W: 84, z: (x) => 8 + Math.sin(x * 0.13) * 1.7 + Math.sin(x * 0.31 + 2) * 0.6 };
/** A corridor to walk through. The rock changes on the way down, and a vein follows it over walls and roof. */
class Corridor extends World {
  constructor() {
    super(LANE.W, 13, 17);
    this.surface = 99;
    const { W, H, L } = this;
    const rocks = [KIND.SMOOTH, KIND.ROCK, KIND.GRANITE, KIND.TUFF, KIND.SLATE];
    for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) for (let y = 0; y < H; y++) {
      const at = Math.min(4, Math.max(0, Math.floor((x + (noise(x / 3, y / 3, z / 3, 70) - 0.5) * 9) / 16.5)));
      this.set(x, y, z, at ? rocks[at] : PALE[(y + 3 + Math.round(noise(x / 7, 0, z / 7, 71) * 2)) % PALE.length]);
      const side = Math.abs(z - LANE.z(x)) / (2.5 + noise(x / 4, y / 3, z > LANE.z(x) ? 1 : 5, 72) * 0.9);
      const top = 6.1 + noise(x / 5, 1, z / 3, 73) * 1.6 - side * side * 0.9;
      if (side < 1 && y > 2 + (noise(x / 5, 3, z / 4, 74) > 0.74 ? 1 : 0) && y < top && x > 0 && x < W - 1) this.set(x, y, z, AIR);
    }
    for (let x = 1; x < W - 1; x++) for (let z = 1; z < L - 1; z++) for (let y = 1; y < 5; y++) if (!this.open(x, y, z) && this.open(x, y + 1, z) && noise(x / 4, y, z / 4, 75) > 0.18 + x / W * 0.55) this.set(x, y, z, KIND.SAND);
    const Z = (x, by) => [x, 0, Math.round(LANE.z(x) + by)];
    const wall = (x, by, y) => { const [a, , c] = Z(x, by); return [a, y, c]; };
    this.vein([wall(1, -3.4, 5), wall(9, -3.4, 4), wall(15, -2.6, 6), wall(20, 0.5, 7), wall(26, 3.2, 5), wall(34, 3.4, 4), wall(40, 2.8, 6), wall(46, -0.4, 7), wall(53, -3.2, 5), wall(62, -3.4, 4), wall(68, -1, 7), wall(75, 3, 5), wall(82, 3.2, 4)], { seed: 4 });
    // Where it breaks through, a little daylight falls in.
    this.ends = [];
    for (const x of [18, 45, 69]) {
      const z = Math.round(LANE.z(x));
      let y = 3;
      while (this.open(x, y, z)) y++;
      const way = line([x, y + 3, z], [x, y - 1, z]);
      this.pipe(way, true);
      way.slice(0, 3).forEach((p, k) => this.mark(p, x + k, 2));
      this.ends.push([x + 0.5, y - 1, z + 0.5, this.ground(x, y - 1, z)]);
    }
    this.fade = 1.5;
    this.daylight();
    for (let x = 2; x < W - 2; x++) for (const by of [-2, -1, 1, 2]) {
      const z = Math.round(LANE.z(x) + by);
      const y = this.ground(x, 4, z);
      if (!this.open(x, y, z) || this.get(x, y - 1, z) !== KIND.SAND) continue;
      const n = rnd(x, z, 77);
      if (n > 0.86) this.things.push([n > 0.955 ? 'living_stones_shut' : 'short_dry_grass', x, y, z]);
    }
  }
}
/** Every rock with every kind of vein. */
const SAMPLES = { rocks: ['SMOOTH', 'CLAY', 'ROCK', 'GRANITE', 'TUFF', 'SLATE'], forms: ['wide', 'mid', 'thin'] };
class Samples extends World {
  constructor() {
    super(25, 14, 4);
    this.surface = 99;
    SAMPLES.rocks.forEach((rock, i) => {
      const x = 1 + i * 4;
      SAMPLES.forms.forEach((form, j) => {
        for (let k = 0; k < 3; k++) for (let b = 0; b < 3; b++) this.set(x + k, 1 + j * 4 + b, 1, KIND[rock]);
        const y = 1 + j * 4;
        const beat = i * 3 + j * 6;
        const main = [[x, y, 1], [x, y + 1, 1], [x + 1, y + 1, 1], [x + 1, y + 2, 1], [x + 2, y + 2, 1]];
        const twig = [[x + 1, y + 1, 1], [x + 1, y, 1], [x + 2, y, 1]];
        for (const list of [main, twig]) { this.pipe(list); list.forEach((p, k) => this.mark(p, beat + k + (list === twig ? 2 : 0), 1, form)); }
        this.pipes.get(this.id(x, y, 1)).to.add('down');
        this.pipes.get(this.id(x + 2, y + 2, 1)).to.add('up');
        if (form !== 'thin') this.pipes.get(this.id(x + 2, y, 1)).bud = 'south';
      });
    });
    this.daylight();
  }
}

const LAMPS = { redstone_lamp_on: 16, light_catcher_on: 7, light_sender_on: 7, day_lamp_full: 20, shard_sconce: 11 };
const line = (...points) => points.slice(1).reduce((all, to) => { const at = [...all.at(-1)]; while (at.some((v, i) => v !== to[i])) { const i = at.findIndex((v, k) => v !== to[k]); at[i] += Math.sign(to[i] - at[i]); all.push([...at]); } return all; }, [points[0]]);
/** Mirrors that lead the light under a fulgurite to a light catcher. `signal` is how much redstone comes out of it. */
const MIRRORS = { fall: [4, 6, 6], first: [4, 2, 6], second: [10, 2, 6], catcher: [10, 2, 2], door: [11, 2, 2] };
const mirrors = (signal) => new Stand({ W: 15, L: 9, roof: 0, glass: line([5, 11, 6], [5, 9, 6], [4, 9, 6], MIRRORS.fall), set: (w) => {
  w.fade = 1.35;
  for (let x = 1; x < 14; x++) for (let y = 2; y < 7; y++) for (let z = 0; z < 3; z++) w.set(x, y, z, z < (x < 10 ? 2 : 3) ? PALE[(y + 4 + Math.round(noise(x / 6, 0, z / 6, 21) * 1.6)) % PALE.length] : AIR);
  const [[cx, cy, cz], [dx, dy, dz]] = [MIRRORS.catcher, MIRRORS.door];
  for (const p of [[cx, cy, cz], [dx, dy, dz], [dx, dy + 1, dz], [dx, dy, dz - 1], [dx, dy + 1, dz - 1]]) w.set(...p, AIR);
  const on = signal ? '_on' : '';
  w.things.push(['mirror_up', ...MIRRORS.first, signal ? 0 : 180], ['mirror_side', ...MIRRORS.second, 45], ['light_catcher' + on, cx, cy, cz, 0]);
  for (let i = 1; i < 4; i++) w.things.push(['dust_' + Math.max(0, signal - i + 1), cx - i, 2, cz, 90]);
  w.things.push(['redstone_lamp' + on, cx - 4, 2, cz, 0], ['iron_door_bottom_left', dx, dy, dz, signal ? 180 : 90], ['iron_door_top_left', dx, dy + 1, dz, signal ? 180 : 90]);
  w.things.push(['short_dry_grass', 1, 2, 3, 45], ['living_stones_shut', 13, 2, 5, 0]);
} });
/** Two towers in the desert, a hundred blocks apart: the ground once, and the towers by themselves since they change. */
const SENDER = { x: 46, y: 13, z: 66, far: 146 };
class Desert extends World {
  constructor() {
    super(210, 14, 110);
    this.surface = 0;
    for (let x = 0; x < this.W; x++) for (let z = 0; z < this.L; z++) {
      const h = 3 + Math.round(noise(x / 19, 0, z / 12, 81) * 6 + noise(x / 6, 1, z / 6, 82) * 1.3);
      for (let y = 0; y <= h; y++) this.set(x, y, z, KIND.SAND);
      const n = rnd(x, z, 83);
      if (n > 0.985 && Math.abs(z - SENDER.z) > 3) this.things.push([n > 0.996 ? 'cactus' : n > 0.991 ? 'dead_bush' : 'short_dry_grass', x, h + 1, z, 45]);
    }
    this.daylight();
  }
}
/** One tower. The sender has `long` blocks of glass on it. The other one has the catcher and a lamp. */
const tower = ({ long = 0, lit = false }) => {
  const w = new World(5, 34, 5);
  w.surface = 0;
  const { y: Y } = SENDER;
  for (let y = 2; y < Y; y++) for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) if (!(y < Y - 1 && y > Y - 4 && a && b)) w.set(2 + a, y, 2 + b, y === Y - 1 ? KIND.SMOOTH : KIND.STONE_SAND);
  if (long) {
    const mast = line([2, Y + long, 2], [2, Y + 1, 2]);
    w.pipe(mast);
    w.pipes.get(w.id(2, Y + 1, 2)).to.add('down');
    mast.forEach((p, i) => (w.pipes.get(w.id(...p)).beat = i * 1.6));
    w.things.push(['light_sender_on', 2, Y, 2, 90], ['lever_on', 1, Y, 2, 0]);
  } else {
    const on = lit ? '_on' : '';
    w.things.push(['light_catcher' + on, 2, Y, 2, -90], ['redstone_lamp' + on, 2, Y + 1, 2, 0]);
  }
  w.daylight();
  w.flood(w.lamp, lit ? [[2, Y + 1, 2, 18]] : [], 1.2);
  return w;
};
/** Sand that lightning strikes, cut open. */
const bed = (struck) => {
  const w = new World(15, 16, 6);
  w.surface = 9;
  for (let x = 0; x < 15; x++) for (let z = 0; z < 6; z++) for (let y = 0; y < 9 + Math.round(noise(x / 4, 0, z / 4, 91) * 1.4); y++) w.set(x, y, z, y > 5 ? KIND.SAND : y > 3 ? KIND.STONE_SAND : KIND.SMOOTH);
  let top = 9;
  while (!w.open(7, top, 3)) top++;
  w.top = top;
  if (struck) {
    w.pipe(line([7, top, 3], [7, 8, 3], [8, 8, 3], [8, 6, 3], [6, 6, 3], [6, 4, 3], [7, 4, 3], [7, 2, 3]));
    w.pipe(line([8, 6, 3], [10, 6, 3], [10, 5, 3], [11, 5, 3], [11, 4, 3]));
    w.pipe(line([6, 6, 3], [4, 6, 3], [4, 5, 3], [3, 5, 3]));
  }
  for (const [name, x, z] of [['dead_bush', 2, 1], ['short_dry_grass', 11, 2], ['cactus', 13, 1], ['short_dry_grass', 4, 2]]) { let y = 8; while (!w.open(x, y, z)) y++; w.things.push([name, x, y, z, 45]); }
  w.daylight();
  return w;
};

/* -------------------------------------------------------- into triangles */

const uvOf = (name, x = 0, y = 0, w = 16, h = 16) => {
  const e = 0.03;
  const [col, row] = [TILE[name] % SHEET[0], Math.floor(TILE[name] / SHEET[0])];
  const at = (u, v) => [(col + u / 16) / SHEET[0], (row + v / 16) / SHEET[1]];
  return [at(x + e, y + e), at(x + w - e, y + e), at(x + w - e, y + h - e), at(x + e, y + h - e)];
};
/** `tints` and `lights` are for the whole face or for each corner. */
const push = (out, corners, normal, uv, tints, lights = [0, 0, 0]) =>
  corners.forEach((p, k) => out.push(...p, ...normal, ...uv[k], ...(Array.isArray(tints[0]) ? tints[k] : tints), 0, ...(Array.isArray(lights[0]) ? lights[k] : lights)));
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
const cubeOf = (x, y, z, side, h = 1) => sideOf([x * 16, y * 16, z * 16], [x * 16 + 16, (y + h) * 16, z * 16 + 16], side);
const HUE = [0.2, 0.86, 0.84];

/** Blocks, things and water as triangles. Everything from `cut` towards the viewer is left out. */
function build(world, { cut = Infinity, origin = [0, 0, 0] } = {}) {
  const [solid, water] = [[], []];
  const { W, H, L } = world;
  const last = Math.min(L, cut);
  for (let y = 0; y < H; y++)
    for (let z = 0; z < last; z++)
      for (let x = 0; x < W; x++) {
        const what = world.get(x, y, z);
        if (what === AIR) continue;
        if (what === WATER) {
          const [s, l] = world.shine([[x, y + 1, z], [x, y, z]]);
          const light = [s * 1.15, l, 1];
          if (world.get(x, y + 1, z) === AIR) push(water, cubeOf(x, y, z, 0, 14 / 16), SIX[0], uvOf('water_still'), [...HUE, 0.92], light);
          if (z === last - 1) push(water, cubeOf(x, y, z, 4, world.get(x, y + 1, z) === AIR ? 14 / 16 : 1), SIX[4], uvOf('water_still'), [...HUE, 0.7], light);
          continue;
        }
        const look = FACES_OF[what];
        const p = [x, y, z];
        SIX.forEach((n, side) => {
          const name = look[side === 0 ? 0 : side === 1 ? 2 : 1] ?? look[0];
          if (side === 4 && z === last - 1) {
            // The cut itself: plain and dim, so that the caves stand out.
            push(solid, cubeOf(x, y, z, side), n, uvOf(name), [0.36, 0.34, 0.36, 1], [0.3, 0, 0]);
            return;
          }
          const q = p.map((v, i) => v + n[i]);
          if (!world.inside(...q) || !world.open(...q)) return;
          const axes = [0, 1, 2].filter((i) => !n[i]);
          const corners = cubeOf(x, y, z, side);
          const [tints, lights] = [[], []];
          for (const c of corners) {
            const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (c[i] > p[i] * 16 ? 1 : -1) : v)));
            const d = q.map((v, j) => a[j] + b[j] - v);
            const shut = [a, b, d].filter((o) => world.inside(...o) && !world.open(...o)).length;
            const [s, l, g] = world.shine([q, a, b, d]);
            const k = SHADES[side] * (1 - shut * 0.14) * (world.get(...q) === WATER ? 0.8 : 1);
            const hue = (TINTED[name] ?? [1, 1, 1]).map((v) => v * k);
            tints.push([...BASE.map((v, i) => v * hue[i]), 1]);
            lights.push([s * k, l * k, g * k]);
          }
          if (TINTED[name]) tints.forEach((t, i) => { const w = TINTED[name]; for (let j = 0; j < 3; j++) t[j] += lights[i][0] * w[j] * 0.75; lights[i][0] *= 0.12; });
          push(solid, corners, n, uvOf(name), tints, lights);
        });
      }
  const PARTS = ['up', 'down', 'east', 'west', 'south', 'north'];
  for (const [id, { to, ends, host, dark, beat }] of world.pipes) {
    const [x, y, z] = world.where(id);
    if (z >= last) continue;
    const at = [x * 16, y * 16, z * 16];
    if (host) { vein(solid, world, [x, y, z], world.pipes.get(id), last); continue; }
    const lit = world.shine([[x, y, z]]);
    const top = !to.has('up') && y > world.surface;
    if (top) { thing(solid, 'fulgurite_stub', at, lit, 0, 0.55); continue; }
    if (ends) { thing(solid, 'fulgurite_tip', at, lit, 0, dark ? 0 : 0.8); continue; }
    const core = dark ? 0 : 0.55;
    const along = beat === undefined ? 1 : alongOf({ beat, dark });
    thing(solid, 'fulgurite_core', at, lit, 0, core, along);
    for (const part of PARTS) if (to.has(part)) thing(solid, 'fulgurite_' + part, at, lit, 0, core, along);
    if (rnd(x, y, z) > 0.66) thing(solid, 'fulgurite_twig', at, lit, Math.floor(rnd(x, y, z + 9) * 4) * 90, 0.45);
  }
  for (const [name, x, y, z, yaw] of world.things) {
    if (z >= last) continue;
    const lit = world.shine([[Math.floor(x + 0.5), Math.floor(y + 0.1), Math.floor(z + 0.5)]]);
    // A lamp doesn't light its own cage as much as the wall behind it.
    if (LAMPS[name]) lit[1] = Math.min(lit[1], 0.3);
    thing(solid, name, [x * 16, y * 16, z * 16], lit, yaw ?? Math.floor(rnd(x, 8, z) * 8) * 45);
  }
  const moved = (list) => {
    if (origin.some(Boolean)) for (let i = 0; i < list.length; i += STRIDE) for (let k = 0; k < 3; k++) list[i + k] += origin[k];
    return list;
  };
  return { solid: moved(solid), water: moved(water) };
}
const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
/** The drawings of a vein: how many there are of each, and the edges that each one joins (1 top, 2 right, 4 down, 8 left). */
const PIECES = { end: 1, corner: 3, straight: 5, tee: 7 };
const drawn = (form, piece) => { let n = 0; while (`glass_${form}_${piece}${n}` in TILE) n++; return n; };
/** Finds a drawing for these edges, and a way to turn and flip it. `pick` chooses where more than one fits. */
function pieceFor(form, edges, pick) {
  const bits = [1, 2, 4, 8].filter((b) => edges & b).length;
  const piece = bits === 1 ? 'end' : bits === 3 ? 'tee' : edges === 5 || edges === 10 ? 'straight' : 'corner';
  const fits = [];
  for (const flip of [0, 1]) for (let r = 0; r < 4; r++) {
    let mask = 0;
    for (let d = 0; d < 4; d++) if (PIECES[piece] & (1 << d)) mask |= 1 << (((flip ? (4 - d) % 4 : d) + r) % 4);
    if (mask === edges) fits.push([flip, r]);
  }
  const [flip, r] = fits[Math.floor(pick * 7919) % fits.length];
  return { tile: `${form}_${piece}${Math.floor(pick * drawn(form, piece))}`, turn: [0, 1, 2, 3].map((i) => (flip ? [1, 0, 3, 2] : [0, 1, 2, 3])[(i - r + 4) % 4]) };
}
/**
 * What shows of the glass on the faces of its block: a mouth where the tube comes out, and a crack where it runs behind. A
 * vein with a beat keeps in the alpha of its colour how far along it is. The shader lets the light run by that.
 */
const alongOf = ({ beat, dark }) => (beat === undefined || dark ? 1 : ((beat % BEAT) / BEAT) * 0.98);
function vein(out, world, p, pipe, last = Infinity) {
  const { to, dark, beat, bud, form = 'mid' } = pipe;
  const rim = RIM[world.get(...p)] ?? 'stone';
  const along = alongOf(pipe);
  const low = p.map((v) => v * 16);
  let grown = false;
  SIX.forEach((n, side) => {
    const q = p.map((v, i) => v + n[i]);
    const cut = side === 4 && p[2] === last - 1;
    if (!cut && (!world.inside(...q) || !world.open(...q))) return;
    const [s, l, g] = cut ? [0.3, 0, 0] : world.shine([q]);
    if (to.has(MC[side]) || (to.size === 1 && beat === undefined && to.has(MC[side ^ 1]))) {
      const strong = dark ? 0 : beat !== undefined ? 0.5 : cut ? 0.6 : 0.3;
      for (const { from, to: end, faces } of DATA.models['fulgurite_mouth_' + MC[side]]) for (const [key, f] of Object.entries(faces)) {
        const face = MC.indexOf(key);
        const [u0, v0, u1, v1] = f.uv;
        const k = SHADES[face];
        push(out, sideOf(from, end, face).map((c) => c.map((v, i) => v + low[i])), SIX[face], uvOf(f.tile === 'fulgurite_mouth' ? 'vein_mouth_' + rim : f.tile, u0, v0, u1 - u0, v1 - v0), [...BASE.map((v) => v * k), along], [s * k, l * k, strong]);
      }
      return;
    }
    const corners = sideOf(low, low.map((v) => v + 16), side);
    const [right, down] = [1, 3].map((c) => corners[c].map((v, i) => (v - corners[0][i]) / 16));
    let edges = 0;
    for (const way of to) {
      const v = SIX[MC.indexOf(way)];
      const [r, d] = [right, down].map((a) => a.reduce((sum, c, i) => sum + c * v[i], 0));
      edges |= d < 0 ? 1 : r > 0 ? 2 : d > 0 ? 4 : r < 0 ? 8 : 0;
    }
    // Where it only comes from behind, nothing shows.
    if (!edges) return;
    const pick = rnd(p[0] + side * 17, p[1], p[2] + 40);
    const k = SHADES[side];
    const strong = dark ? 0 : beat !== undefined ? 0.5 : cut ? 0.6 : 0.12;
    (edges === 15 ? [5, 10] : [edges]).forEach((mask, i) => {
      const { tile, turn } = pieceFor(form, mask, pick);
      const layer = (name, out_, tone, lights, base = BASE) => {
        const uv = uvOf(name);
        push(out, corners.map((c) => c.map((v, j) => v + n[j] * (out_ + i * 0.03))), n, turn.map((t) => uv[t]), [...base.map((v) => v * k), tone], lights);
      };
      layer(`crack_${tile}_${rim}`, 0.04, 1, [s * k, l * k, g * k]);
      layer(`glass_${tile}${rim === 'sand' || rim === 'white' ? '_pale' : ''}`, 0.055, along, [s * k, l * k, Math.max(strong, g * k)], [0.19, 0.215, 0.27]);
    });
    if (bud && !grown && !cut && side !== 1 && (bud === true || bud === MC[side])) (grown = true), thing(out, 'fulgurite_bud_' + MC[side], low, [s, l], 0, 0.36, along);
  });
}
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
/** Pictures that shine by themselves, whatever the hour. */
const SHINE = { catcher_lens: [1.05, 1.03, 0.96], redstone_lamp_on: [1.02, 0.98, 0.9], fluff_full: [1.18, 1.12, 1], fulgurite_glass: [1.02, 0.97, 0.86], storm_sparks: [1, 0.95, 0.85] };
/** Puts a block model down, turned around the middle of its block. `core` is how much it glows with what comes from above. */
function thing(out, name, at, [sky, lamp], yaw = 0, core = 0, along = 1) {
  const spin = M.bone([at[0] + 8, at[1], at[2] + 8], [0, yaw, 0], [1, 1, 1]);
  // Redstone dust has the colour of its signal, as in the game.
  const signal = name.startsWith('dust_') ? +name.slice(5) / 15 : -1;
  const dust = signal < 0 ? null : signal ? [0.4 + 0.6 * signal, Math.max(0, signal * signal * 0.7 - 0.5), 0] : [0.3, 0, 0];
  for (const { from, to, rotation: r, faces } of DATA.models[dust ? 'dust' : name]) {
    const o = r?.origin ?? [0, 0, 0];
    const angles = !r ? [0, 0, 0] : r.axis ? ['x', 'y', 'z'].map((a) => (a === r.axis ? r.angle : 0)) : [r.x ?? 0, r.y ?? 0, r.z ?? 0];
    const own = M.bone([o[0] - 8, o[1], o[2] - 8], angles, [1, 1, 1]);
    MC.forEach((key, side) => {
      const f = faces[key];
      if (!f) return;
      const corners = sideOf(from, to, side).map((p) => go(spin, go(own, p.map((v, i) => v - o[i]))));
      const [u0, v0, u1, v1] = f.uv ?? [0, 0, 16, 16];
      let uv = uvOf(f.tile, Math.min(u0, u1), Math.min(v0, v1), Math.abs(u1 - u0), Math.abs(v1 - v0));
      if (u1 < u0) uv = [uv[1], uv[0], uv[3], uv[2]];
      if (v1 < v0) uv = [uv[3], uv[2], uv[1], uv[0]];
      if (f.turn) uv = [uv[3], uv[0], uv[1], uv[2]];
      const k = [1.1, 0.72, 0.9, 0.9, 1, 1][side];
      const bright = SHINE[f.tile] && (f.tile !== 'fulgurite_glass' || name === 'shard_sconce') ? SHINE[f.tile] : dust;
      if (bright) { push(out, corners, SIX[side], uv, [...bright.map((v) => v * (0.86 + 0.14 * k)), 1], [0, 0, 0]); return; }
      const glow = f.tile === 'fulgurite_glass' ? core * 1.6 : core;
      push(out, corners, SIX[side], uv, [...BASE.map((v) => v * 1.15 * k), along], [sky * k * (core ? 0.4 : 1.05), lamp * k, glow]);
    });
  }
}
