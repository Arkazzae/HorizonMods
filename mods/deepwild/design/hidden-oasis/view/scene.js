// The world of the preview, built in blocks: a strip of desert, the canyon under it and the oasis at the bottom. Heights
// are counted from the floor of the world, `DEEP` blocks below zero. It is a mock-up for looking at the biome, not its
// generator.
const NAMES = [...Object.keys(DATA.tiles), 'blank', 'puff', 'beam'];
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, i]));
const FULL = 20;
const DEEP = 36;
// top, side, bottom
const LOOKS = {
  AIR: null,
  WATER: ['water_still'],
  SAND: ['sand'],
  WET: ['wet_sand'],
  SPROUT: ['sprouting_sand', 'wet_sand', 'wet_sand'],
  LOOSE: ['loose_sand'],
  SMOOTH: ['sandstone_top'],
  STONE_SAND: ['sandstone_top', 'sandstone', 'sandstone_bottom'],
  RED: ['red_sandstone_top'],
  RED_SIDE: ['red_sandstone_top', 'red_sandstone', 'red_sandstone_top'],
  CLAY: ['terracotta'],
  ORANGE: ['orange_terracotta'],
  WHITE: ['white_terracotta'],
  YELLOW: ['yellow_terracotta'],
  ROCK: ['stone'],
  GRANITE: ['granite'],
  SLATE: ['deepslate_top', 'deepslate'],
  DIRT: ['dirt'],
  GRASS: ['grass_block_top', 'grass_block_side', 'dirt'],
  PLANKS: ['oak_planks'],
  BRICKS: ['stone_bricks'],
  TABLE: ['crafting_table_top', 'crafting_table_front', 'oak_planks'],
  BARREL: ['barrel_top', 'barrel_side', 'barrel_bottom'],
  FIELD: ['farmland_moist', 'dirt', 'dirt'],
  LOG: ['palm_rings', 'palm_bark', 'palm_rings'],
  SUSPECT: ['suspicious_sand_0'],
};
const KIND = Object.fromEntries(Object.keys(LOOKS).map((name, i) => [name, i]));
const FACES_OF = Object.values(LOOKS);
const TINTED = { grass_block_top: [0.62, 0.78, 0.36] };
const { AIR, WATER } = KIND;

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
    Object.assign(this, { W, H, L, cells: new Uint8Array(W * H * L), sky: new Uint8Array(W * H * L), lamp: new Uint8Array(W * H * L), things: [], pipes: new Map() });
  }
  id(x, y, z) { return (y * this.L + z) * this.W + x; }
  inside(x, y, z) { return x >= 0 && y >= 0 && z >= 0 && x < this.W && y < this.H && z < this.L; }
  get(x, y, z) { return this.inside(x, y, z) ? this.cells[this.id(x, y, z)] : KIND.SLATE; }
  set(x, y, z, v) { if (this.inside(x, y, z)) this.cells[this.id(x, y, z)] = v; }
  open(x, y, z) { return this.get(x, y, z) <= WATER; }
  flood(field, seeds) {
    const queue = [];
    const seed = (x, y, z, v) => { if (v > 0 && this.inside(x, y, z) && this.open(x, y, z) && field[this.id(x, y, z)] < v) { field[this.id(x, y, z)] = v; queue.push(x, y, z); } };
    for (const s of seeds) seed(...s);
    for (let i = 0; i < queue.length; i += 3) {
      const v = field[this.id(queue[i], queue[i + 1], queue[i + 2])] - 1;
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
  /** How much of both lights is around a point, from the open blocks that touch it. */
  shine(blocks) {
    let [s, l, n] = [0, 0, 0];
    for (const [x, y, z] of blocks)
      if (this.inside(x, y, z) && this.open(x, y, z)) {
        const i = this.id(x, y, z);
        s += this.sky[i];
        l += this.lamp[i];
        n++;
      }
    return n ? [Math.min(0.8, (s / n / FULL) ** 1.35), (l / n / FULL) ** 1.2] : [0, 0];
  }
}

/* ------------------------------------------------------------ the oasis */

const POOL = { x: 40, z: 32, a: 10, b: 6.6, y: 7 };
const PIT = { x: 64.5, z: 41.5, r: 6.6, deep: 4.4, y: 12 };
const CANYON = { from: 92, bend: 78, to: 9 };
const canyonFloor = (x) => DEEP + (x > CANYON.bend ? 47 + (x - CANYON.bend) * 1.25 : 47 - (CANYON.bend - x) * 0.6);
const canyonMiddle = (x) => 33.4 + Math.sin(x * 0.17) * 2 + Math.sin(x * 0.41 + 1) * 0.8;
const FALLS = [[17, 33, DEEP + 1], [57, 27], [27, 24], [47, Math.round(canyonMiddle(47)), 0, true], [33, Math.round(canyonMiddle(33)), 0, true]];
const DUNES = (x, z) => DEEP + 63 + Math.round(noise(x / 13, 0, z / 13, 40) * 5 + noise(x / 5, 0, z / 5, 41));
// How bands of rock follow each other, from the bottom up. The canyon is redder than the hall.
const PALE = 'SMOOTH STONE_SAND SMOOTH SMOOTH RED SMOOTH STONE_SAND WHITE SMOOTH ORANGE SMOOTH STONE_SAND SMOOTH YELLOW SMOOTH SMOOTH CLAY STONE_SAND'.split(' ').map((n) => KIND[n]);
const WARM = 'RED ORANGE RED SMOOTH RED CLAY ORANGE RED WHITE CLAY RED SMOOTH ORANGE RED YELLOW RED CLAY RED_SIDE'.split(' ').map((n) => KIND[n]);

class Oasis extends World {
  constructor() {
    super(98, 112, 74);
    this.cells.fill(KIND.SLATE);
    this.floors = new Map();
    this.bed = new Map();
    this.carve();
    this.lightning();
    this.rock();
    this.pour();
    this.funnel();
    this.palms();
    this.daylight();
    this.plant();
  }
  pool(x, z) { return ((x - POOL.x) / POOL.a) ** 2 + ((z - POOL.z) / POOL.b) ** 2 + (noise(x / 4, 1, z / 4, 50) - 0.5) * 0.5; }
  floor(x, z) {
    const far = Math.hypot((x - 42) / 33, (z - 36) / 27);
    let y = 7.4 + 8 * ease((far - 0.42) / 0.6) + (noise(x / 8, 0, z / 8, 51) - 0.4) * 4.5 * ease((far - 0.3) / 0.3);
    // A heap under the hole that the canyon ends in.
    y = Math.max(y, DEEP - 17 - Math.hypot(x - 18, z - 34) * 0.8);
    const pit = Math.hypot(x + 0.5 - PIT.x, z + 0.5 - PIT.z);
    y += (PIT.y - y) * ease((14 - pit) / 5);
    const pool = this.pool(x, z);
    return pool < 1 ? (pool < 0.4 ? 4 : pool < 0.75 ? 5 : 6) : pool < 1.7 ? Math.min(y, 7.4) : y;
  }
  carve() {
    const { W, H, L } = this;
    for (let x = 0; x < W; x++)
      for (let z = 0; z < L; z++) {
        const floor = Math.round(this.floor(x, z));
        const [low, middle, dune] = [canyonFloor(x), canyonMiddle(x), DUNES(x, z)];
        for (let y = 2; y < H; y++) {
          const n = noise(x / 8, y / 6, z / 8) - 0.5 + 0.4 * (noise(x / 3, y / 2.6, z / 3, 1) - 0.5);
          const edge = x > 0 && z > 0 && x < W - 1 && z < L - 1;
          const hall = edge && y > floor && ((x - 42) / 33) ** 2 + ((y - 12) / 23) ** 2 + ((z - 36) / 27) ** 2 + n * 0.4 < 1;
          const up = y - low;
          // Water once ran here, so the walls lean over and back like waves. The mouth is wide and open to the sky.
          const mouth = ease((x - 74) / 10);
          const wide = 2.2 + 1.3 * Math.sin(up * 0.55 + x * 0.13) + noise(x / 5, y / 5, 3, 4) * 1.5 - up * 0.05 + mouth * (2.5 + up * 0.12);
          const slot = x > CANYON.to && x < CANYON.from && up > 0.5 && (up < 15 + n * 5 || (x > 76 && y < H)) && Math.abs(z - middle) < wide;
          const drop = y > 14 && y < DEEP + 12 && Math.hypot(x - (9 + (DEEP + 5 - y) * 0.42), (z - 33.5) * 1.1) < 3.8 + n * 2;
          // One long crack lets the sun straight in.
          const crack = x > 53 && x < 64 && up > 0 && z === Math.round(middle) + (rnd(x >> 1, 7) > 0.5 ? 1 : 0);
          if (y > dune || hall || slot || drop || crack) this.set(x, y, z, AIR);
        }
      }
  }
  /** Bolts of glass from the desert down to the hall. The first one crosses the canyon in the plane of the cutaway. */
  lightning() {
    const bolt = (x, z, length, seed, flat = false) => {
      const cells = [[x, DUNES(x, z) + 2, z], [x, DUNES(x, z) + 1, z]];
      const step = (a, b, c) => { const p = cells.at(-1); cells.push([p[0] + a, p[1] + b, p[2] + c]); };
      let [air, side] = [0, rnd(seed, 1) > 0.5 ? 1 : -1];
      for (let i = 0; i < 400 && air < length && cells.at(-1)[1] > 10; i++) {
        const [, y] = cells.at(-1);
        const run = 1 + Math.floor(rnd(seed, i, 2) * 3);
        for (let k = 0; k < run; k++) step(0, -1, 0);
        const p = cells.at(-1);
        if (y < DEEP + 6 && this.open(...p)) air += run;
        if (air >= length) break;
        if (rnd(seed, i, 3) > 0.35) side = -side;
        const long = 1 + (rnd(seed, i, 4) > 0.6 ? 1 : 0);
        const along = flat || rnd(seed, i, 5) > 0.5;
        for (let k = 0; k < long; k++) step(along ? side : 0, 0, along ? 0 : side);
        // Every now and then it forks.
        if (rnd(seed, i, 6) > 0.62) {
          const [a, b] = along ? [-side, 0] : [0, -side];
          const fork = [p, [p[0] + a, p[1], p[2] + b], [p[0] + a * 2, p[1], p[2] + b * 2], [p[0] + a * 2, p[1] - 1, p[2] + b * 2]];
          if (rnd(seed, i, 7) > 0.4) fork.push([p[0] + a * 2, p[1] - 2, p[2] + b * 2]);
          if (rnd(seed, i, 8) > 0.6) fork.push([p[0] + a * 3, p[1] - 2, p[2] + b * 3], [p[0] + a * 3, p[1] - 3, p[2] + b * 3]);
          this.forks.push(fork);
        }
      }
      step(0, -1, 0);
      return cells;
    };
    this.forks = [];
    this.bolts = [[46, 34, 7, 11, true], [35, 27, 6, 5], [55, 24, 5, 23], [29, 43, 4, 31], [68, 38, 5, 151], [43, 49, 4, 59], [24, 30, 3, 67]].map((b) => bolt(...b));
    for (const cells of this.bolts) this.pipe(cells, true);
    for (const fork of this.forks) if (fork.slice(1).every((p) => !this.pipes.has(this.id(...p)))) this.pipe(fork, this.open(...fork.at(-1)) && fork.at(-1)[1] < DEEP + 6);
  }
  rock() {
    const { W, H, L } = this;
    // How far every block is from air, up to six.
    const far = new Uint8Array(W * H * L).fill(9);
    let edge = [];
    for (let i = 0; i < far.length; i++) if (this.cells[i] === AIR && !this.pipes.has(i)) (far[i] = 0), edge.push(i);
    for (let d = 1; d < 7; d++) {
      const next = [];
      for (const i of edge) {
        const [x, y, z] = this.where(i);
        for (const [a, b, c] of SIX) if (this.inside(x + a, y + b, z + c)) { const j = this.id(x + a, y + b, z + c); if (far[j] === 9) (far[j] = d), next.push(j); }
      }
      edge = next;
    }
    for (let x = 0; x < W; x++)
      for (let z = 0; z < L; z++) {
        const dune = DUNES(x, z);
        const wave = noise(x / 15, 0, z / 15, 60) * 7 + noise(x / 5, 0, z / 5, 61) * 1.6;
        for (let y = 0; y < H; y++) {
          const id = this.id(x, y, z);
          if (this.cells[id] === AIR) continue;
          const redder = noise(x / 9, y / 9, z / 9, 62) * 0.5 + ease((y - DEEP + 4) / 12);
          const band = Math.floor(y * 0.72 + wave) + 40;
          if (far[id] < 5 + noise(x / 4, y / 4, z / 4, 63) * 2) this.cells[id] = (redder > 0.75 ? WARM : PALE)[band % 18];
          else this.cells[id] = y > dune - 13 + noise(x / 6, 0, z / 6, 64) * 5 ? KIND.STONE_SAND : noise(x / 7, y / 5, z / 7, 65) > 0.72 ? KIND.GRANITE : y > DEEP + (noise(x / 4, 0, z / 4, 66) - 0.5) * 8 ? KIND.ROCK : KIND.SLATE;
          if (y > dune - 4) this.cells[id] = KIND.SAND;
        }
      }
    // Sand lies on every floor.
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++)
        for (let y = 2; y < DEEP + 52; y++) {
          if (this.open(x, y, z) || this.get(x, y + 1, z) !== AIR || this.pipes.has(this.id(x, y + 1, z))) continue;
          const hall = y < 26;
          if (!hall && Math.abs(y - canyonFloor(x)) > 2.5) continue;
          if (hall && y > this.floor(x, z) + 1) continue;
          for (let i = 0; i < (hall ? 3 : 2); i++) if (!this.open(x, y - i, z)) this.set(x, y - i, z, KIND.SAND);
          if (hall) this.floors.set(z * W + x, y);
          else this.bed.set(z * W + x, y);
        }
  }
  pour() {
    const { W } = this;
    const wet = new Set();
    for (let x = 20; x < 62; x++) for (let z = 18; z < 50; z++) if (this.pool(x, z) < 1) {
      for (let y = POOL.y; y > 2 && this.get(x, y, z) === AIR; y--) this.set(x, y, z, WATER);
      wet.add(z * W + x);
    }
    this.moist = new Map();
    for (const [key, y] of this.floors) {
      const [x, z] = [key % W, Math.floor(key / W)];
      let near = 9;
      for (let a = -4; a <= 4; a++) for (let b = -4; b <= 4; b++) if (wet.has((z + b) * W + x + a)) near = Math.min(near, Math.hypot(a, b));
      const under = wet.has(key);
      if (under) this.floors.delete(key);
      const reach = near + (noise(x / 3, 0, z / 3, 70) - 0.5) * 2.4;
      if (reach > 3.6 && !under) continue;
      this.set(x, y, z, under || reach < 1.2 ? KIND.WET : noise(x / 2.5, 3, z / 2.5, 71) > 0.36 ? KIND.SPROUT : KIND.WET);
      if (!under) this.moist.set(key, near);
    }
  }
  /** The pit of the Antlion has no steps: loose sand lies in layers, like snow. */
  slope(x, z) {
    const far = Math.hypot(x + 0.5 - PIT.x, z + 0.5 - PIT.z);
    return far > PIT.r ? null : Math.round((PIT.y + 1 - PIT.deep * Math.min(1, 1.12 * (1 - far / PIT.r))) * 8) / 8;
  }
  funnel() {
    this.loose = [];
    for (let x = 50; x < 80; x++) for (let z = 28; z < 58; z++) {
      const h = this.slope(x, z);
      if (h === null) continue;
      for (let y = 4; y < PIT.y + 3; y++) this.set(x, y, z, y >= Math.floor(h) ? AIR : KIND.SAND);
      this.floors.delete(z * this.W + x);
      this.loose.push([x, z, h]);
    }
  }
  /** Where feet stand in the hall, in blocks. */
  ground(x, z) {
    const [i, k] = [Math.floor(x), Math.floor(z)];
    return this.slope(i, k) ?? (this.floors.get(k * this.W + i) ?? POOL.y - 1) + 1;
  }
  /** Date palms in whole blocks: where they stand, how tall they are, where the trunk steps aside and how they are turned. */
  palms() {
    this.trunks = [[27, 27, 6, 1, 0, 0], [31, 41, 7, -1, 0, 1], [52, 25, 7, 1, 0, 2], [52, 39, 5, 0, 1, 3], [39, 21, 8, 0, -1, 1], [21, 45, 5, 0, 1, 2]];
    for (const [x, z, tall, a, b, turn] of this.trunks) {
      const y = this.ground(x, z);
      const bend = Math.ceil(tall * 0.55);
      for (let i = 0; i < tall; i++) {
        const k = i < bend ? 0 : 1;
        this.set(x + a * k, y + i, z + b * k, KIND.LOG);
        if (i === bend) this.set(x, y + i, z, KIND.LOG);
      }
      for (const [part, dx, dy, dz] of DATA.palm) {
        if (part === 'trunk') continue;
        const [c, d] = [[dx, dz], [-dz, dx], [-dx, -dz], [dz, -dx]][turn];
        this.things.push([part === 'leaves' ? 'palm_leaves' : 'palm_cluster', x + a + c, y + tall - 6 + dy, z + b + d, 0]);
      }
    }
  }
  plant() {
    const { W } = this;
    const taken = new Set();
    const put = (name, x, z, up = 0) => this.things.push([name, x, this.ground(x, z) + up, z]);
    for (const [x, z] of this.trunks) for (let c = -1; c < 2; c++) for (let d = -1; d < 2; d++) taken.add((z + d) * W + x + c);
    // Sand falls through the roof of the hall, and from the edge of the desert into the canyon.
    this.falls = FALLS.map(([x, z, top, canyon]) => {
      const low = canyon ? this.bed.get(z * W + x) + 1 : this.ground(x, z);
      let y = Math.ceil(low) + 1;
      while (y < (top || this.H - 1) && this.open(x, y, z)) y++;
      this.things.push(['sand_heap', x, low, z, 0]);
      taken.add(z * W + x);
      return { x: x + 0.5, z: z + 0.5, low, top: y };
    });
    this.queens = [];
    for (const [key, y] of this.floors) {
      const [x, z] = [key % W, Math.floor(key / W)];
      if (taken.has(key) || !this.open(x, y + 1, z) || !this.open(x, y + 2, z)) continue;
      const [n, m, moist] = [rnd(x, 31, z), rnd(x, 32, z), this.moist.get(key)];
      const patch = noise(x / 4, 5, z / 4, 80);
      if (moist !== undefined) {
        if (moist < 1.6 && patch > 0.4 && n > 0.2) { put('papyrus_stalk', x, z); if (m > 0.4) put('papyrus_stalk', x, z, 1); put('papyrus', x, z, m > 0.4 ? 2 : 1); }
        else if (moist < 2.5 && n > 0.86) put('firefly_bush', x, z);
        else if (n > 0.95) this.queens.push([x, y + 1, z]);
        continue;
      }
      const pit = Math.hypot(x + 0.5 - PIT.x, z + 0.5 - PIT.z);
      if (pit < 8.5 || Math.hypot(x - 18, z - 34) < 7) continue;
      // Keep the view from the front clear.
      if (z > 49 && Math.abs(x - 46) < 9) { if (patch > 0.5 && n > 0.8) put('short_dry_grass', x, z); continue; }
      if (n > 0.976) this.queens.push([x, y + 1, z]);
      else if (patch > 0.55 && n > 0.72) put(m > 0.5 ? 'short_dry_grass' : 'tall_dry_grass', x, z);
      else if (patch < 0.34 && n > 0.86) put('prickly_pear', x, z);
      else if (n < 0.008 && z < 44) { const tall = 1 + Math.floor(m * 3); for (let i = 0; i < tall; i++) put('cactus', x, z, i); put('cactus_flower', x, z, tall); }
      else if (n < 0.03) put('dead_bush', x, z);
    }
    // Up in the desert.
    for (let x = 1; x < W - 1; x++) for (let z = 1; z < this.L - 1; z++) {
      const y = DUNES(x, z);
      if (this.get(x, y, z) !== KIND.SAND || this.pipes.has(this.id(x, y + 1, z))) continue;
      const n = rnd(x, 33, z);
      // Nothing hides the glass from the first look at it.
      if (Math.hypot(x - 50, z - 39) < 8) continue;
      if (n > 0.985) this.things.push(['dead_bush', x, y + 1, z]);
      else if (n > 0.965) this.things.push([n > 0.975 ? 'short_dry_grass' : 'tall_dry_grass', x, y + 1, z]);
      else if (n < 0.006 && [[1, 0], [-1, 0], [0, 1], [0, -1]].every(([a, b]) => this.open(x + a, y + 1, z + b))) for (let i = 0; i < 2 + (n > 0.003 ? 1 : 0); i++) this.things.push(['cactus', x, y + 1 + i, z]);
    }
    this.flood(this.lamp, this.queens.map(([x, y, z]) => [x, y, z, 11]));
  }
}

/* ------------------------------------------------- the light in a base */

const HEALED = 6;
/** Two rooms under a meadow. Only one of them has fulgurite in its roof. `step` is how far it has grown back, 0 is untouched. */
class Rooms extends World {
  constructor(step = 0) {
    super(27, 19, 9);
    for (let x = 0; x < 27; x++)
      for (let z = 0; z < 9; z++)
        for (let y = 0; y < 14; y++) this.set(x, y, z, y === 13 ? KIND.GRASS : y > 10 ? KIND.DIRT : noise(x / 4, y / 4, z / 4, 3) > 0.7 ? KIND.GRANITE : KIND.ROCK);
    for (const from of [2, 15])
      for (let x = from - 1; x < from + 11; x++) for (let z = 1; z < 9; z++) for (let y = 1; y < 7; y++) {
        const inner = x >= from && x < from + 10 && z > 1 && y > 1 && y < 6;
        this.set(x, y, z, inner ? AIR : y === 1 ? KIND.PLANKS : KIND.BRICKS);
      }
    for (const from of [2, 15]) {
      this.set(from + 9, 2, 2, KIND.TABLE);
      this.set(from + 8, 2, 2, KIND.BARREL);
      this.set(from + 9, 2, 3, KIND.BARREL);
      for (let x = 0; x < 5; x++) for (let z = 2; z < 6; z++) this.set(from + x, 1, z, KIND.FIELD);
      for (let x = 0; x < 5; x++) for (let z = 2; z < 6; z++) this.things.push([from > 9 ? 'wheat_stage7' : 'wheat_stage2', from + x, 2 - 1 / 16, z]);
    }
    // From step 1 on somebody has dug the glass out, and it grows back from both ends. At the last step it is whole again.
    const way = [[19, 14, 7], [19, 13, 7], [19, 12, 7], [20, 12, 7], [20, 11, 7], [20, 10, 7], [19, 10, 7], [19, 9, 7], [19, 8, 7], [19, 8, 6], [19, 7, 6], [19, 6, 6], [19, 5, 6]];
    if (step) for (const p of way.slice(4, 9)) this.set(...p, AIR);
    const [upper, lower] = step === 0 || step > HEALED - 1 ? [way.length, way.length] : [4 + Math.floor(step / 2), 9 - Math.floor((step - 1) / 2)];
    this.pipe(way.slice(0, upper), upper === way.length);
    if (lower < way.length) {
      this.pipe(way.slice(lower), true);
      for (const p of way.slice(lower)) this.pipes.get(this.id(...p)).dark = true;
    }
    this.daylight();
  }
}

/* -------------------------------------------------------- into triangles */

const uvOf = (name, x = 0, y = 0, w = 16, h = 16) => {
  const e = 0.03;
  const n = NAMES.length;
  const at = (u, v) => [(TILE[name] + u / 16) / n, v / 16];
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
            const [s, l] = world.shine([q, a, b, d]);
            const k = SHADES[side] * (1 - shut * 0.14) * (world.get(...q) === WATER ? 0.8 : 1);
            const hue = (TINTED[name] ?? [1, 1, 1]).map((v) => v * k);
            tints.push([...BASE.map((v, i) => v * hue[i]), 1]);
            lights.push([s * k, l * k, 0]);
          }
          if (TINTED[name]) tints.forEach((t, i) => { const w = TINTED[name]; for (let j = 0; j < 3; j++) t[j] += lights[i][0] * w[j] * 0.75; lights[i][0] *= 0.12; });
          push(solid, corners, n, uvOf(name), tints, lights);
        });
      }
  for (const [x, z, h] of world.loose ?? []) {
    if (z >= last) continue;
    const y = Math.floor(h);
    const [s, l] = world.shine([[x, y + 1, z]]);
    const lie = (k) => [[...BASE.map((v) => v * k), 1], [s * k, l * k, 0]];
    const box = [[x * 16, 0, z * 16], [x * 16 + 16, h * 16, z * 16 + 16]];
    push(solid, sideOf(...box, 0), SIX[0], uvOf('loose_sand'), ...lie(1 - (PIT.y + 1 - h) * 0.05));
    SIX.forEach((n, side) => {
      if (side < 2) return;
      const next = world.slope(x + n[0], z + n[2]) ?? PIT.y + 1;
      if (next >= h) return;
      const drop = Math.min(16, (h - next) * 16);
      push(solid, sideOf([x * 16, h * 16 - drop, z * 16], box[1], side), n, uvOf('loose_sand', 0, 0, 16, drop), ...lie(SHADES[side] * 0.98));
    });
  }
  const PARTS = ['up', 'down', 'east', 'west', 'south', 'north'];
  for (const [id, { to, ends, host, dark }] of world.pipes) {
    const [x, y, z] = world.where(id);
    if (z >= last) continue;
    const at = [x * 16, y * 16, z * 16];
    if (host) { vein(solid, world, [x, y, z], to, last, dark); continue; }
    const lit = world.shine([[x, y, z]]);
    const top = !to.has('up') && y > DEEP + 60;
    if (top) { thing(solid, 'fulgurite_stub', at, lit, 0, 0.55); continue; }
    if (ends) { thing(solid, 'fulgurite_tip', at, lit, 0, dark ? 0 : 0.8); continue; }
    const core = dark ? 0 : 0.55;
    thing(solid, 'fulgurite_core', at, lit, 0, core);
    for (const part of PARTS) if (to.has(part)) thing(solid, 'fulgurite_' + part, at, lit, 0, core);
    if (rnd(x, y, z) > 0.66) thing(solid, 'fulgurite_twig', at, lit, Math.floor(rnd(x, y, z + 9) * 4) * 90, 0.45);
  }
  for (const [name, x, y, z, yaw] of world.things) {
    if (z >= last) continue;
    thing(solid, name, [x * 16, y * 16, z * 16], world.shine([[Math.floor(x + 0.5), Math.floor(y + 0.1), Math.floor(z + 0.5)]]), yaw ?? Math.floor(rnd(x, 8, z) * 8) * 45);
  }
  const moved = (list) => {
    if (origin.some(Boolean)) for (let i = 0; i < list.length; i += STRIDE) for (let k = 0; k < 3; k++) list[i + k] += origin[k];
    return list;
  };
  return { solid: moved(solid), water: moved(water) };
}
const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
/** What shows of the glass on the faces of its block: a mouth where the tube comes out, and cracks where it runs behind. */
function vein(out, world, p, to, last = Infinity, dark = false) {
  SIX.forEach((n, side) => {
    const q = p.map((v, i) => v + n[i]);
    const cut = side === 4 && p[2] === last - 1;
    if (!cut && (!world.inside(...q) || !world.open(...q))) return;
    const [s, l] = cut ? [0.3, 0] : world.shine([q]);
    const mouth = to.has(MC[side]) || (to.size === 1 && to.has(MC[side ^ 1]));
    for (const way of mouth ? [MC[side]] : to) for (const { from, to: end, faces } of DATA.models[`fulgurite_${mouth ? 'mouth' : 'seam'}_${way}`]) for (const [key, f] of Object.entries(faces)) {
      const face = MC.indexOf(key);
      if (!mouth && face !== side) continue;
      const [u0, v0, u1, v1] = f.uv;
      const k = SHADES[face];
      push(out, sideOf(from, end, face).map((c) => c.map((v, i) => v + p[i] * 16)), SIX[face], uvOf(f.tile, u0, v0, u1 - u0, v1 - v0), [...BASE.map((v) => v * k), 1], [s * k, l * k, dark ? 0 : cut ? 0.6 : mouth ? 0.3 : 0.12]);
    }
  });
}
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
/** Puts a block model down, turned around the middle of its block. `core` is how much it glows with what comes from above. */
function thing(out, name, at, [sky, lamp], yaw = 0, core = 0) {
  const spin = M.bone([at[0] + 8, at[1], at[2] + 8], [0, yaw, 0], [1, 1, 1]);
  const open = name === 'night_queen_open';
  for (const { from, to, rotation: r, faces } of DATA.models[name]) {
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
      const glow = f.tile === 'fulgurite_glass' ? core * 1.6 : core;
      const petal = open && f.tile === 'night_queen' && u0 < 5 ? 1.2 : 0;
      push(out, corners, SIX[side], uv, [...BASE.map((v) => v * 1.15 * k), 1], [sky * k * (core ? 0.4 : 1.05), Math.max(lamp * k, petal), glow]);
    });
  }
}
