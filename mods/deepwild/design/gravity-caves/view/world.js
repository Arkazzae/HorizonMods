// The worlds of the preview, in blocks: the hall above the bedrock with everything that belongs to it, and small stages. A
// mock-up for looking at the idea, not the generator.
const NAMES = [...Object.keys(DATA.tiles), ...Object.keys(DATA.blends), 'blank', 'puff', 'beam'];
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, i]));
const SHEET = [32, Math.ceil(NAMES.length / 32)];
// top, side, bottom. A name with * has one picture for each way things fall.
const LOOKS = {
  AIR: null,
  BEDROCK: ['bedrock'],
  SLATE: ['deepslate_top', 'deepslate'],
  ROCK: ['noctite'],
  FOLDS: ['noctite_folds'],
  DUST: ['noctite_dust'],
  EDGE: ['noctite_edge'],
  ORE: ['loftite_ore'],
  SLATE_ORE: ['deepslate_loftite'],
  LOFT: ['loftite_block'],
  UMBRITE: ['umbrite'],
  OTHER: ['umbrite_other'],
  HOLLOW: ['umbrite', 'umbrite_hollow_*'],
  RIFT: ['umbrite', 'umbrite_rift_*'],
  FRESH: ['umbrite_fresh'],
  LIFT: ['lift_top_*', 'lift_side_*', 'umbrite'],
  PLANKS: ['oak_planks'],
  LOG: ['oak_log_top', 'oak_log'],
  FADING: ['fading_planks'],
  TURNING: ['turning_planks'],
  TURNED: ['turned_planks'],
  FADING_LOG: ['fading_log_top', 'fading_log'],
  TURNING_LOG: ['turning_log_top', 'turning_log'],
  TURNED_LOG: ['turned_log_top', 'turned_log'],
  BRICKS: ['deepslate_bricks'],
  TILES: ['deepslate_tiles'],
  POLISHED: ['polished_deepslate'],
  COBBLE: ['cobbled_deepslate'],
};
const KIND = Object.fromEntries(Object.keys(LOOKS).map((name, i) => [name, i]));
const FACES_OF = Object.values(LOOKS);
const { AIR } = KIND;
const WAYS = ['down', 'still', 'up'];
const NATURAL = new Set([KIND.DUST, KIND.BEDROCK, KIND.SLATE]);

const rnd = (x, y = 0, z = 0) => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const noise = (x, y, z, s = 0) => {
  const [i, j, k] = [x, y, z].map(Math.floor);
  const [a, b, c] = [x - i, y - j, z - k].map((f) => f * f * (3 - 2 * f));
  const row = (v, w) => rnd(i + s * 57, v, w) * (1 - a) + rnd(i + 1 + s * 57, v, w) * a;
  const side = (w) => row(j, w) * (1 - b) + row(j + 1, w) * b;
  return side(k) * (1 - c) + side(k + 1) * c;
};
const ease = (t) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
const mix = (a, b, f) => a.map((v, i) => v + (b[i] - v) * f);
const add = (a, b, f = 1) => a.map((v, i) => v + b[i] * f);
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => { const l = Math.hypot(...a) || 1; return a.map((v) => v / l); };
const SIX = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
const SHADES = [1, 0.62, 0.76, 0.76, 0.88, 0.88];

/** Blocks with three kinds of light: `lamp` from loftite, `core` from the machine, and `warm` from torches. */
class World {
  constructor(W, H, L) {
    const field = () => new Uint8Array(W * H * L);
    Object.assign(this, { W, H, L, cells: field(), lamp: field(), core: field(), warm: field(), things: [], tufts: [], seeds: { lamp: [], core: [], warm: [] }, outside: KIND.SLATE });
  }
  id(x, y, z) { return (y * this.L + z) * this.W + x; }
  inside(x, y, z) { return x >= 0 && y >= 0 && z >= 0 && x < this.W && y < this.H && z < this.L; }
  get(x, y, z) { return this.inside(x, y, z) ? this.cells[this.id(x, y, z)] : this.outside; }
  set(x, y, z, v) { if (this.inside(x, y, z)) this.cells[this.id(x, y, z)] = v; }
  open(x, y, z) { return this.get(x, y, z) === AIR; }
  fill([a, b, c], [d, e, f], v) { for (let x = a; x <= d; x++) for (let y = b; y <= e; y++) for (let z = c; z <= f; z++) this.set(x, y, z, v); }
  flood(field, seeds, fade = 1) {
    const queue = [];
    const seed = (x, y, z, v) => { if (v > 0 && this.inside(x, y, z) && this.open(x, y, z) && field[this.id(x, y, z)] < v) { field[this.id(x, y, z)] = v; queue.push(x, y, z); } };
    for (const s of seeds) seed(...s);
    for (let i = 0; i < queue.length; i += 3) {
      const v = field[this.id(queue[i], queue[i + 1], queue[i + 2])] - fade;
      for (const [a, b, c] of SIX) seed(queue[i] + a, queue[i + 1] + b, queue[i + 2] + c, v);
    }
  }
  light() {
    const { seeds } = this;
    for (let y = 0; y < this.H; y++) for (let z = 0; z < this.L; z++) for (let x = 0; x < this.W; x++) {
      const what = this.cells[this.id(x, y, z)];
      const [to, level] = what === KIND.ORE || what === KIND.SLATE_ORE ? [seeds.lamp, 8] : what === KIND.LOFT ? [seeds.lamp, 11] : what === KIND.LIFT ? [seeds.core, 8] : [];
      if (to) for (const [a, b, c] of SIX) to.push([x + a, y + b, z + c, level]);
    }
    for (const k of ['lamp', 'core', 'warm']) this.flood(this[k], seeds[k]);
  }
  /** A spike of foreign rock in clean steps, `thick` blocks across at its foot and one at its tip. */
  spike([x, y, z], way, long, thick) {
    for (let i = 0; i < long; i++) {
      const wide = Math.max(1, Math.ceil(thick * (1 - i / long)));
      const c = [x, y, z].map((v, k) => Math.round(v + way[k] * i));
      const from = -Math.floor((wide - 1) / 2);
      for (let a = 0; a < wide; a++) for (let b = 0; b < wide; b++) {
        // The corners of a thick part stay free, which makes it round enough.
        if (wide > 2 && (a === 0 || a === wide - 1) && (b === 0 || b === wide - 1)) continue;
        const [u, v] = [from + a, from + b];
        const p = way[1] ? [c[0] + u, c[1], c[2] + v] : way[0] ? [c[0], c[1] + u, c[2] + v] : [c[0] + u, c[1] + v, c[2]];
        if (this.open(...p)) this.set(...p, KIND.UMBRITE);
      }
    }
  }
  /** The first free block above the floor under a point, and the last one below the roof above it. */
  floor(x, y, z) { let [i, j, k] = [x, y, z].map(Math.floor); while (j > 0 && this.open(i, j - 1, k)) j--; return j; }
  roof(x, y, z) { let [i, j, k] = [x, y, z].map(Math.floor); while (j < this.H - 1 && this.open(i, j + 1, k)) j++; return j + 1; }
  /** How much of each light is around a point, from the open blocks that touch it. */
  shine(blocks) {
    const sum = [0, 0, 0];
    let n = 0;
    for (const [x, y, z] of blocks) if (this.inside(x, y, z) && this.open(x, y, z)) {
      const i = this.id(x, y, z);
      sum[0] += this.lamp[i]; sum[1] += this.core[i]; sum[2] += this.warm[i];
      n++;
    }
    return n ? sum.map((v) => (v / n / 15) ** 1.35) : sum;
  }
  /** Where a ray hits a block: the point, the side it hits and how far away. Lengths are blocks. */
  ray(from, way, far) {
    const cell = from.map(Math.floor);
    const step = way.map(Math.sign);
    const each = way.map((v) => (v ? Math.abs(1 / v) : Infinity));
    const next = from.map((v, i) => (way[i] > 0 ? cell[i] + 1 - v : v - cell[i]) * each[i] || (way[i] ? 0 : Infinity));
    for (let n = 0; n < 200; n++) {
      const i = next[0] < next[1] ? (next[0] < next[2] ? 0 : 2) : next[1] < next[2] ? 1 : 2;
      const t = next[i];
      if (t > far) return null;
      cell[i] += step[i];
      next[i] += each[i];
      if (this.inside(...cell) && !this.open(...cell)) return { at: add(from, way, t), normal: [0, 1, 2].map((k) => (k === i ? -step[i] : 0)), cell: [...cell], far: t };
    }
    return null;
  }
}
const line = (...points) => points.slice(1).reduce((all, to) => { const at = [...all.at(-1)]; while (at.some((v, i) => v !== to[i])) { const i = at.findIndex((v, k) => v !== to[k]); at[i] += Math.sign(to[i] - at[i]); all.push([...at]); } return all; }, [points[0]]);

/* ------------------------------------------------------------ the hall */

const RING = [58, 25, 28];
const HALL = [58, 24, 28, 34, 18, 25];
const UPPER = [19, 55, 26, 15, 6, 11];
const MINE = [94, 25, 28, 10, 8, 10];
const CUT = 30;
// x, y, z and how far each way. They are as rough below as above, because down isn't always down.
const ISLANDS = [[37, 20, 23, 6, 2.6, 5], [44, 33, 34, 5, 2.2, 4], [75, 33, 24, 6.5, 2.8, 5], [79, 17, 33, 5, 2.3, 5], [50, 14, 41, 5.5, 2.2, 4], [66, 11, 17, 5, 2, 4], [47, 37, 16, 4, 1.8, 4], [67, 38, 38, 4, 1.8, 4], [33, 29, 36, 3.4, 1.8, 3.4], [84, 26, 20, 3, 1.6, 3]];

class Caves extends World {
  constructor() {
    super(112, 68, 58);
    const { W, H, L } = this;
    const near = new Float32Array(W * H * L).fill(9);
    for (let y = 0; y < H; y++) for (let z = 0; z < L; z++) for (let x = 0; x < W; x++) this.set(x, y, z, y === 0 || (y < 5 && rnd(x, y, z + 300) > y / 5) ? KIND.BEDROCK : KIND.SLATE);
    const hollow = ([cx, cy, cz, rx, ry, rz], rough = 0.5, rock = true) => {
      for (let x = Math.max(1, Math.floor(cx - rx * 1.7)); x <= Math.min(W - 2, cx + rx * 1.7); x++) for (let y = Math.max(1, Math.floor(cy - ry * 1.7)); y <= Math.min(H - 2, cy + ry * 1.7); y++) for (let z = Math.max(1, Math.floor(cz - rz * 1.7)); z <= Math.min(L - 2, cz + rz * 1.7); z++) {
        const d = Math.hypot((x - cx) / rx, (y - cy) / ry, (z - cz) / rz) + (noise(x / 7, y / 5, z / 7, 1) - 0.5) * rough + (noise(x / 2.6, y / 2.2, z / 2.6, 2) - 0.5) * rough * 0.35;
        const i = this.id(x, y, z);
        if (rock) near[i] = Math.min(near[i], d);
        if (d < 1 && this.cells[i] !== KIND.BEDROCK) this.cells[i] = AIR;
      }
    };
    hollow(HALL, 0.42);
    hollow(MINE, 0.5);
    hollow(UPPER, 0.6, false);
    // The crack between an ordinary cave and the hall.
    const way = [[25, 50, 27], [30, 46, 28], [34, 41, 27], [39, 36, 28]];
    for (let i = 1; i < way.length; i++) for (let k = 0; k <= 12; k++) { const p = mix(way[i - 1], way[i], k / 12); hollow([...p, 1.9 + k % 3 * 0.2, 2.4, 2.6], 0.5, i > 1); }
    // The rock around the hall turns to noctite.
    for (let y = 0; y < H; y++) for (let z = 0; z < L; z++) for (let x = 0; x < W; x++) {
      const i = this.id(x, y, z);
      if (this.cells[i] !== KIND.SLATE) continue;
      const d = near[i] + (noise(x / 4, y / 4, z / 4, 7) - 0.5) * 0.3;
      if (d < 1.3) this.cells[i] = this.stuff(x, y, z);
      else if (d < 1.4) this.cells[i] = KIND.EDGE;
    }
    for (const [k, [cx, cy, cz, rx, ry, rz]] of ISLANDS.entries()) for (let x = Math.floor(cx - rx - 1); x <= cx + rx + 1; x++) for (let y = Math.floor(cy - ry * 2 - 1); y <= cy + ry * 2 + 1; y++) for (let z = Math.floor(cz - rz - 1); z <= cz + rz + 1; z++) {
      const flat = Math.hypot((x - cx) / rx, (z - cz) / rz);
      const peak = noise(x / 1.9, k, z / 1.9, y > cy ? 11 : 12);
      if (flat + Math.abs(y - cy) / (ry * (0.55 + peak * 1.25)) + (noise(x / 3, y / 2, z / 3, 13) - 0.5) * 0.4 < 1) this.set(x, y, z, this.stuff(x, y, z));
    }
    // Dust lies on top of the islands.
    for (const [cx, cy, cz, rx, ry, rz] of ISLANDS) for (let x = Math.floor(cx - rx - 1); x <= cx + rx + 1; x++) for (let z = Math.floor(cz - rz - 1); z <= cz + rz + 1; z++) {
      let y = Math.ceil(cy + ry * 2);
      while (y > cy - 2 && this.open(x, y, z)) y--;
      if (y > cy - 2 && y < cy + ry * 2 && noise(x / 2, 2, z / 2, 15) > 0.26) this.set(x, y, z, KIND.DUST);
    }
    this.ring();
    this.lumps();
    this.mine();
    this.light();
    this.grow();
  }
  stuff(x, y, z) { const n = noise(x / 3, y / 2.4, z / 3, 5); return n > 0.74 ? KIND.DUST : n > 0.46 ? KIND.FOLDS : KIND.ROCK; }
  /** The Ring: a plain circle of foreign rock, two blocks deep, torn in three places. The torn pieces hang close by. */
  ring() {
    const [cx, cy, cz] = RING;
    const torn = [[14, 46, [5, 3, 1]], [146, 170, [-4, 3, -2]], [262, 296, [3, -4, 2]]];
    const away = (a, b) => Math.abs(((a - b + 540) % 360) - 180);
    for (let x = -16; x <= 16; x++) for (let y = -16; y <= 16; y++) {
      const r = Math.hypot(x, y);
      const a = ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360;
      const gap = torn.find(([from, to]) => a > from && a < to);
      const end = Math.min(...torn.flatMap(([from, to]) => [away(a, from), away(a, to)]));
      // Close to a tear the outer row ends first, as steps do.
      const [low, top] = end < 5 ? [12.5, 13.5] : end < 10 ? [11.5, 13.5] : [11.5, 14.5];
      if (r < low || r >= top || (gap && end < 4)) continue;
      const [ox, oy, oz] = gap ? gap[2] : [0, 0, 0];
      const hole = !gap && r >= 12.5 && r < 13.5 && [0, 60, 90, 120, 180, 225, 315].some((h) => away(a, h) < 2.3);
      for (let z = 0; z < 2; z++) this.set(cx + x + ox, cy + y + oy, cz - z + oz, end < (gap ? 7 : 4) ? KIND.FRESH : hole ? KIND.HOLLOW : Math.abs(y) > 11.5 && r < 12.5 ? KIND.RIFT : KIND.UMBRITE);
    }
    // Short horns where the circle is whole.
    for (const [x, y, way] of [[-15, 0, [-1, 0, 0]], [15, 0, [1, 0, 0]], [0, 15, [0, 1, 0]]]) for (const z of [cz - 1, cz]) { for (let i = -1; i <= 1; i++) this.set(cx + x + (way[1] ? i : 0), cy + y + (way[0] ? i : 0), z, KIND.UMBRITE); for (let i = 1; i < 3; i++) this.set(cx + x + way[0] * i, cy + y + way[1] * i, z, KIND.UMBRITE); }
    // Crumbs of it in the tears.
    for (const [x, y, z] of [[13, 5, 0], [10, 7, -2], [12, 9, 1], [-11, 8, 1], [-13, 4, -2], [1, -12, 1], [-1, -14, -1], [4, -11, -2]]) this.set(cx + x, cy + y, cz + z, KIND.FRESH);
    // A second, thin circle lies flat around the Heart. One half of it has slipped a block lower.
    for (let x = -9; x <= 9; x++) for (let z = -9; z <= 9; z++) {
      const r = Math.hypot(x, z);
      const a = ((Math.atan2(z, x) * 180) / Math.PI + 360) % 360;
      if (r < 6.5 || r >= 8.2 || (a > 62 && a < 92) || (a > 212 && a < 236)) continue;
      const rim = [62, 92, 212, 236].some((v) => away(a, v) < 8);
      this.set(cx + x, cy + (a >= 92 && a <= 212 ? -1 : 0), cz + z, rim ? KIND.FRESH : [20, 135, 180, 270, 320].some((h) => away(a, h) < 4) && r > 7.2 ? KIND.HOLLOW : KIND.UMBRITE);
    }
    for (const [x, y, z] of [[5, 0, 7], [3, 1, 7], [-5, -1, -5], [-4, 1, -7]]) this.set(cx + x, cy + y, cz + z, KIND.FRESH);
    this.seeds.core.push([...RING, 15]);
    // Spikes grow from floor, roof and walls, and every one of them points to the Heart.
    for (let i = 0, n = 0; i < 400 && n < 12; i++) {
      const way = SIX[[1, 0, 1, 0, 3, 2, 5][i % 7]];
      const axis = way.findIndex(Boolean);
      const p = [cx, cy, cz].map((v, k) => (k === axis ? v : v + Math.round((rnd(i, k, 23) - 0.5) * 40)));
      const side = Math.hypot(...p.map((v, k) => v - [cx, cy, cz][k]));
      if (side < 4 || (Math.abs(p[2] - cz) < 7 && Math.abs(p[0] - cx) < 19) || p[0] > MINE[0] - 8 || !this.inside(...p) || !this.open(...p)) continue;
      let d = 0;
      while (d < 50 && this.open(...add(p, way, d)) && this.inside(...add(p, way, d))) d++;
      const foot = add(p, way, d);
      // None of them stands between the viewer and the Ring.
      if (d < 14 || !this.inside(...foot) || foot[2] > 35 || this.spikes?.some((q) => Math.hypot(...add(q, foot, -1)) < 9)) continue;
      (this.spikes ??= []).push(foot);
      this.spike(foot, way.map((v) => 0 - v), 7 + Math.floor(rnd(i, 7, 23) * 5), rnd(i, 8, 23) > 0.5 ? 4 : 3);
      n++;
    }
  }
  lumps() {
    for (let i = 0, n = 0; n < 26 && i < 4000; i++) {
      const p = [24 + rnd(i, 1, 9) * 76, 5 + rnd(i, 2, 9) * 38, 4 + rnd(i, 3, 9) * 48].map(Math.floor);
      const rock = (q) => { const v = this.get(...q); return v === KIND.ROCK || v === KIND.FOLDS || v === KIND.DUST; };
      if (!rock(p) || !SIX.some((s) => this.open(...add(p, s)))) continue;
      n++;
      for (let k = 0; k < 7; k++) { const q = p.map((v, j) => v + Math.round((rnd(i, k, 20 + j) - 0.5) * 2.4)); if (rock(q)) this.set(...q, KIND.ORE); }
    }
  }
  /** A mine that reached the hall. What was its end hangs in the air now. */
  mine() {
    const [mx, my, mz] = [MINE[0], 23, 28];
    for (let x = mx + 5; x < this.W; x++) { this.fill([x, my, mz - 1], [x, my + 2, mz + 1], AIR); this.fill([x, my - 1, mz - 1], [x, my - 1, mz + 1], x < mx + 9 ? KIND.PLANKS : KIND.SLATE); this.things.push(['rail', x, my, mz, 90]); }
    for (const x of [mx + 7, mx + 12, mx + 16]) { for (const z of [mz - 1, mz + 1]) for (let y = 0; y < 2; y++) this.things.push(['post', x, my + y, z, 0]); this.fill([x, my + 2, mz - 1], [x, my + 2, mz + 1], KIND.PLANKS); }
    const plank = (...cells) => cells.forEach((p) => this.set(...p, KIND.PLANKS));
    // Pieces of the floor with their rails, each a little further out of place.
    plank([97, 22, 27], [97, 22, 28], [97, 22, 29], [96, 22, 28], [96, 22, 27]);
    this.things.push(['rail', 97, 23, 28, 90], ['rail', 96, 23, 28, 90]);
    plank([92, 24, 28], [93, 24, 28], [93, 24, 29], [92, 24, 27]);
    this.things.push(['rail', 93, 25, 28, 90], ['rail', 92, 25, 28, 90]);
    plank([88, 21, 30], [88, 21, 31], [89, 21, 31]);
    plank([95, 29, 31], [96, 29, 31], [97, 29, 31]);
    this.set(90, 28, 25, KIND.LOG); this.set(90, 29, 25, KIND.LOG); this.set(90, 30, 25, KIND.LOG);
    plank([91, 30, 25], [92, 30, 25]);
    this.things.push(['lantern_hanging', 92, 29, 25, 0], ['torch', 97, 23, 29, 0], ['cobweb', 98, 25, 27, 45], ['post', 88, 22, 31, 0], ['post', 95, 30, 31, 0], ['lantern_hanging', 106, 25, 28, 0]);
    // The further from the shaft, the longer the wood has been in the air of the cave.
    const stage = (x, y, z) => { const d = x + (noise(x / 1.5, y / 1.5, z / 1.5, 14) - 0.5) * 3.4; return d > 103.4 ? '' : d > 99.6 ? 'FADING' : d > 94.6 ? 'TURNING' : 'TURNED'; };
    for (let x = 84; x < this.W; x++) for (let y = my - 4; y < my + 10; y++) for (let z = mz - 5; z < mz + 5; z++) {
      const k = this.get(x, y, z);
      const old = stage(x, y, z);
      if (old && k === KIND.PLANKS) this.set(x, y, z, KIND[old]);
      if (old && k === KIND.LOG) this.set(x, y, z, KIND[old + '_LOG']);
    }
    for (const q of this.things) if (q[0] === 'post') { const old = stage(...q.slice(1, 4)); if (old) q[0] = 'post_' + old.toLowerCase(); }
    this.seeds.warm.push([92, 29, 25, 14], [97, 23, 29, 13], [106, 24, 28, 14]);
    this.chest = [88.5, 22, 30.5];
    this.cart = [85.4, 25.4, 29.2];
  }
  grow() {
    for (let i = 0; i < 26000 && this.tufts.length < 420; i++) {
      const p = [22 + rnd(i, 4, 31) * 80, 3 + rnd(i, 5, 31) * 42, 3 + rnd(i, 6, 31) * 50].map(Math.floor);
      if (!this.open(...p)) continue;
      const n = [0, 1].find((s) => { const k = this.get(...add(p, SIX[s ^ 1])); return k === KIND.ROCK || k === KIND.FOLDS || k === KIND.DUST; });
      if (n !== undefined && noise(p[0] / 5, p[1] / 5, p[2] / 5, 33) > 0.52) this.tufts.push([...p, n]);
    }
  }
}

/* ---------------------------------------------------------- the stages */

/** A corner of the caves, open to the viewer. `roof` is how high it is closed, `left` whether it has a wall there. */
class Stand extends World {
  constructor({ W = 15, H = 12, L = 9, roof = 0, left = false, wall = 1, rough = true, set = () => {} } = {}) {
    super(W, H, L);
    const stuff = (x, y, z) => { const n = noise(x / 3, y / 2.4, z / 3, 5); return n > 0.76 ? KIND.DUST : n > 0.46 ? KIND.FOLDS : KIND.ROCK; };
    for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) for (let y = 0; y < H; y++) {
      const bump = rough ? noise(x / 2.5, y / 2.5, 3, 41) : 0;
      const shut = y < 2 || (wall && z < wall + (bump > 0.62 ? 1 : 0)) || (left && x < 1 + (rough && noise(z / 2.5, y / 2.5, 9, 42) > 0.62 ? 1 : 0)) || (roof && y >= roof - (rough && noise(x / 2.5, z / 2.5, 6, 43) > 0.66 ? 1 : 0));
      if (shut) this.set(x, y, z, stuff(x, y, z));
    }
    this.stuff = stuff;
    set(this);
    this.light();
  }
  rock(...cells) { for (const p of cells) this.set(...p, this.stuff(...p)); }
}
/** What the spider climbs on: a floor, two walls, a roof, a pillar and a rock in the air. */
const arena = () => new Stand({ W: 24, H: 17, L: 15, left: true, wall: 1, set: (w) => {
  w.rock(...[[0, 1, 2, 3, 4, 5, 6, 7, 8]].flatMap((xs) => xs.flatMap((x) => Array.from({ length: 11 }, (_, z) => [[x, 15, z], [x, 14, z]]).flat())));
  for (let y = 2; y < 9; y++) for (const [x, z] of [[14, 4], [15, 4], [14, 5], [15, 5]]) w.set(x, y, z, y === 5 && x === 14 ? KIND.HOLLOW : KIND.UMBRITE);
  w.spike([1, 9, 7], [1, 0, 0], 7, 3);
  w.spike([21, 2, 4], [0, 1, 0], 7, 3);
  for (let x = 12; x < 19; x++) for (let z = 2; z < 8; z++) if (noise(x / 2, 1, z / 2, 44) > 0.28) w.rock([x, 9, z], [x, 10, z]);
  for (const p of [[19, 2, 8], [20, 2, 8], [20, 2, 9], [19, 3, 8], [5, 2, 9], [6, 2, 9], [5, 2, 10]]) w.rock(p);
  for (const p of [[13, 10, 6], [17, 9, 7], [0, 6, 7], [0, 7, 7], [3, 14, 4], [4, 14, 4], [9, 4, 0]]) w.set(...p, KIND.ORE);
} });

/* ------------------------------------------------------ into triangles */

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
const cubeOf = (x, y, z, side) => sideOf([x * 16, y * 16, z * 16], [x * 16 + 16, y * 16 + 16, z * 16 + 16], side);
const FIRE = [1.15, 0.8, 0.46];
/** The colour of a corner from torches, and how much of the changing lights it takes. */
const lightOf = ([lamp, core, warm], k, open = 1) => [[...FIRE.map((v) => v * warm * k), 1], [k * open, lamp * k, core * k]];

/** Blocks and things as triangles: `solid`, and three sets of what changes with the way things fall. */
function build(world, { cut = Infinity } = {}) {
  const out = { solid: [], down: [], still: [], up: [] };
  const { W, H, L } = world;
  const last = Math.min(L, cut);
  const face = (name, ...rest) => { if (name.endsWith('*')) for (const way of WAYS) push(out[way], rest[0], rest[1], uvOf(name.slice(0, -1) + way), ...rest.slice(2)); else push(out.solid, rest[0], rest[1], uvOf(name), ...rest.slice(2)); };
  for (let y = 0; y < H; y++) for (let z = 0; z < last; z++) for (let x = 0; x < W; x++) {
    const what = world.get(x, y, z);
    if (what === AIR) continue;
    const look = FACES_OF[what === KIND.UMBRITE && rnd(x, y * 3, z * 7) > 0.5 ? KIND.OTHER : what];
    const p = [x, y, z];
    SIX.forEach((n, side) => {
      const name = look[side === 0 ? 0 : side === 1 ? 2 : 1] ?? look[0];
      // The cut itself: plain and dim, so that the caves stand out.
      if (side === 4 && z === last - 1 && cut < L) { face(name, cubeOf(x, y, z, side), n, [0.3, 0.3, 0.32, 1], [0.34, 0, 0]); return; }
      const q = add(p, n);
      if (!world.inside(...q) || !world.open(...q)) return;
      const axes = [0, 1, 2].filter((i) => !n[i]);
      const corners = cubeOf(x, y, z, side);
      const [tints, lights] = [[], []];
      for (const c of corners) {
        const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (c[i] > p[i] * 16 ? 1 : -1) : v)));
        const d = q.map((v, j) => a[j] + b[j] - v);
        const shut = [a, b, d].filter((o) => world.inside(...o) && !world.open(...o)).length;
        const [tint, light] = lightOf(world.shine([q, a, b, d]), SHADES[side] * (1 - shut * 0.2));
        // What has lights in it is brighter than what is around it.
        if (name.includes('*')) light[2] += 0.1;
        if (what === KIND.ORE || what === KIND.SLATE_ORE || what === KIND.LOFT) light[1] += what === KIND.LOFT ? 0 : 0.08;
        tints.push(tint);
        lights.push(light);
      }
      if (NATURAL.has(what) && rnd(x * 3 + side, y, z * 5) > 0.5) push(out.solid, corners, n, (([a, b, c, d]) => [b, a, d, c])(uvOf(name)), tints, lights);
      else face(name, corners, n, tints, lights);
    });
  }
  for (const [name, x, y, z, yaw] of world.things) if (z < last) thing(out.solid, name, [x * 16, y * 16, z * 16], world.shine([[x, y, z].map(Math.floor)]), yaw);
  return out;
}
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
/** Pictures that shine by themselves. */
const SHINE = { torch: [1.25, 1.1, 0.85], lantern: [1.1, 1, 0.85] };
/** Puts a block model down, turned around the middle of its block. */
function thing(out, name, at, light, yaw = 0) {
  const spin = M.bone([at[0] + 8, at[1], at[2] + 8], [0, yaw, 0], [1, 1, 1]);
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
      const bright = SHINE[f.tile] ?? dust;
      if (bright) { push(out, corners, SIX[side], uv, [...bright, 1]); return; }
      push(out, corners, SIX[side], uv, ...lightOf(light, [1.05, 0.72, 0.9, 0.9, 1, 1][side]));
    });
  }
}
