// The nest of the preview: chambers on a string, from a crack in the stone down to the hall of the mother. It is built in
// blocks with the block light of the game. It is a sketch for the generator, not the generator.
const { names: NAMES } = DATA.tiles;
const [W, H, L] = [104, 44, 100];
const AIR = 0, ROCK = 1, FLESH = 2, VEIN = 3, CHITIN = 4, SLIME = 5, ACID = 6, FALL = 7, RIB = 8, BUMP = 9, STONES = 10;
const LOOKS = { [ROCK]: 'rock', [FLESH]: 'brood_flesh', [VEIN]: 'brood_flesh_vein', [BUMP]: 'brood_bumps', [STONES]: 'gizzard_stone', [CHITIN]: 'chitin', [SLIME]: 'slime', [RIB]: 'chitin_rib' };
const rnd = (x, y = 0, z = 0) => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const noise = (x, y, z, s = 0) => {
  const [i, j, k] = [x, y, z].map(Math.floor);
  const [a, b, c] = [x - i, y - j, z - k].map((t) => t * t * (3 - 2 * t));
  let sum = 0;
  for (let n = 0; n < 8; n++) sum += rnd(i + (n & 1) + s * 57, j + ((n >> 1) & 1), k + (n >> 2)) * (n & 1 ? a : 1 - a) * (n & 2 ? b : 1 - b) * (n & 4 ? c : 1 - c);
  return sum;
};

/** Chambers: the middle of the floor, and how far they reach to the sides and up. `ripe` is how much of it is flesh. */
const ROOMS = {
  crack: { at: [12, 27, 84], size: [6, 6, 6], ripe: 0.12 },
  first: { at: [30, 22, 80], size: [10, 7, 9], ripe: 0.45 },
  eggs: { at: [57, 18, 80], size: [14, 9, 11], ripe: 0.8 },
  lake: { at: [86, 12, 64], size: [13, 13, 16], ripe: 0.8 },
  larder: { at: [87, 13, 31], size: [9, 8, 9], ripe: 0.9 },
  hall: { at: [44, 8, 36], size: [27, 19, 21], ripe: 0.8 },
};
/** Where the mother lies. */
const BED = DATA.cast[0].at.filter((_, i) => i !== 1);
/** Tunnels between them, through the points on the way. `wide` is the radius. */
const WAYS = [
  { from: 'crack', to: 'first', by: [[20, 25, 88]], wide: 2.6 },
  { from: 'first', to: 'eggs', by: [[43, 20, 74]], wide: 3 },
  { from: 'eggs', to: 'lake', by: [[72, 16, 84]], wide: 2.8 },
  { from: 'lake', to: 'larder', by: [[95, 13, 46]], wide: 2.8 },
  { from: 'larder', to: 'hall', by: [[76, 11, 22]], wide: 3.2 },
  { from: 'eggs', to: 'hall', by: [[53, 14, 66]], wide: 2.2, door: true },
];

class Nest {
  cells = new Uint8Array(W * H * L).fill(ROCK);
  light = new Uint8Array(W * H * L);
  ripe = new Float32Array(W * H * L);
  things = [];
  veils = [];
  id = (x, y, z) => (y * L + z) * W + x;
  get(x, y, z) {
    return x < 0 || z < 0 || y < 0 || x >= W || z >= L || y >= H ? ROCK : this.cells[this.id(x, y, z)];
  }
  set(x, y, z, v) {
    if (x > 0 && y > 0 && z > 0 && x < W - 1 && y < H - 1 && z < L - 1) this.cells[this.id(x, y, z)] = v;
  }
  open = (x, y, z) => [AIR, ACID, FALL].includes(this.get(x, y, z));
  floor(x, z, from) {
    let y = from;
    while (y > 1 && this.get(x, y - 1, z) === AIR) y--;
    return y;
  }
  roof(x, z, from) {
    let y = from;
    while (y < H && this.get(x, y + 1, z) === AIR) y++;
    return y;
  }
  each(pad, go) {
    for (let y = pad; y < H - pad; y++) for (let z = pad; z < L - pad; z++) for (let x = pad; x < W - pad; x++) go(x, y, z);
  }

  constructor() {
    for (const room of Object.values(ROOMS)) this.room(room);
    this.ribs = [];
    for (const way of WAYS) this.way(way);
    this.grow();
    this.acid();
    this.mounds();
    this.door();
    this.furnish();
    this.shine();
  }
  mark(x, y, z, ripe) {
    const i = this.id(x, y, z);
    this.ripe[i] = Math.max(this.ripe[i], ripe);
  }
  room({ at: [cx, cy, cz], size: [rx, ry, rz], ripe }) {
    this.each(1, (x, y, z) => {
      const n = (noise(x / 5, y / 5, z / 5) - 0.5) * 0.55 + (noise(x / 2.2, y / 2.2, z / 2.2, 1) - 0.5) * 0.18;
      // A flat floor under a dome.
      const up = y < cy ? (cy - y) / 2.2 : (y - cy) / ry;
      const far = Math.hypot((x - cx) / rx, up, (z - cz) / rz) + n;
      if (far < 1) this.set(x, y, z, AIR);
      if (far < 1.6) this.mark(x, y, z, ripe);
    });
  }
  way({ from, to, by, wide, door }) {
    const spots = [ROOMS[from].at, ...by, ROOMS[to].at].map(([x, y, z]) => [x, y + wide * 0.8, z]);
    const steps = 90;
    const path = Array.from({ length: steps + 1 }, (_, i) => {
      // A curve through three points.
      const t = i / steps;
      const [a, b, c] = [2 * (t - 0.5) * (t - 1), 4 * t * (1 - t), 2 * t * (t - 0.5)];
      return spots[0].map((_, k) => spots[0][k] * a + spots[1][k] * b + spots[2][k] * c);
    });
    let [last, walked] = [path[0], 0];
    path.forEach((p, i) => {
      const t = i / steps;
      const ripe = ROOMS[from].ripe * (1 - t) + ROOMS[to].ripe * t;
      const r = wide * (door && t > 0.42 && t < 0.6 ? 0.62 : 1);
      for (let x = Math.floor(p[0] - 6); x <= p[0] + 6; x++)
        for (let y = Math.floor(p[1] - 6); y <= p[1] + 6; y++)
          for (let z = Math.floor(p[2] - 6); z <= p[2] + 6; z++) {
            const far = Math.hypot(x - p[0], y - p[1], z - p[2]) - (noise(x / 3, y / 3, z / 3, 2) - 0.5) * (door ? 0.6 : 1.6);
            if (far < r) this.set(x, y, z, AIR);
            if (far < r + 3 && x > 0 && y > 0 && z > 0 && x < W && y < H && z < L) this.mark(x, y, z, ripe);
          }
      walked += Math.hypot(...p.map((v, k) => v - last[k]));
      // Only where the tunnel has left the chambers.
      const free = Object.values(ROOMS).every(({ at, size }) => Math.hypot((p[0] - at[0]) / size[0], (p[2] - at[2]) / size[2]) > 1.12);
      if (walked > 4.2 && ripe > 0.3 && free && !(door && t > 0.38 && t < 0.66)) {
        this.ribs.push({ at: p, along: p.map((v, k) => v - last[k]), r });
        walked = 0;
      }
      last = p;
    });
    if (door) this.gate = path[Math.round(steps * 0.51)];
  }
  /** Stone turns into flesh the closer it is to the mother. Ribs of shell hold the tunnels open. */
  grow() {
    const near = (x, y, z) => [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].some(([a, b, c]) => this.get(x + a, y + b, z + c) === AIR);
    const skin = [];
    this.each(1, (x, y, z) => this.get(x, y, z) === ROCK && near(x, y, z) && skin.push([x, y, z]));
    for (const [x, y, z] of skin) {
      const ripe = this.ripe[this.id(x, y, z)];
      // Around the mother there is no bare stone.
      const bed = Math.hypot(x - BED[0], z - BED[1]) < 12 && y < 12 ? 0.3 : 0;
      const n = noise(x / 4.5, y / 4.5, z / 4.5, 3) * 0.9 + rnd(x, y, z) * 0.1 - bed;
      if (n > 0.14 + ripe * 0.56) continue;
      const floor = this.get(x, y + 1, z) === AIR;
      const vein = rnd(x, y + 40, z) > 0.5 && noise(x / 3, y / 3, z / 3, 4) > 0.68 - ripe * 0.03;
      const bump = noise(x / 4.5, y / 4.5, z / 4.5, 9) > 0.6;
      const stones = !floor && rnd(x + 9, y, z) > 0.55 && noise(x / 3.2, y / 3.2, z / 3.2, 11) > 0.73;
      this.set(x, y, z, stones ? STONES : vein ? VEIN : floor && noise(x / 3.4, 1, z / 3.4, 5) > 0.66 ? SLIME : bump ? BUMP : FLESH);
    }
    for (const { at, along, r } of this.ribs) {
      const len = Math.hypot(...along) || 1;
      for (let a = -20; a <= 200; a += 3) {
        // An arch that stands on the floor across the tunnel.
        const [c, s] = [Math.cos(a * RAD), Math.sin(a * RAD)];
        const [dx, dz] = [-along[2] / len, along[0] / len];
        const reach = r - 0.35;
        const [x, y, z] = [at[0] + dx * c * reach, at[1] + s * reach, at[2] + dz * c * reach].map(Math.round);
        this.set(x, y, z, RIB);
      }
    }
    // The hall has ribs too: from the floor up along the walls towards the middle of the roof.
    const { at: [cx, cy, cz], size: [rx, ry, rz] } = ROOMS.hall;
    for (let i = 0; i < 14; i++) {
      const a = (i / 14) * 360 * RAD;
      let last = null;
      for (let k = 0; k < 74; k += 1.5) {
        const [out, up] = [Math.cos(k * RAD), Math.sin(k * RAD)];
        // Follow the wall: go outwards until it is hit.
        for (let f = 0.6; f < 1.5; f += 0.03) {
          const p = [cx + Math.cos(a) * out * rx * f, cy + up * ry * f, cz + Math.sin(a) * out * rz * f].map(Math.round);
          if (this.get(...p) !== AIR) {
            if (k < 60 || i % 2) this.line(last ?? p, p, RIB);
            last = p;
            break;
          }
        }
      }
    }
  }
  /** A row of blocks that touch each other, from one to another. */
  line(from, to, what) {
    const p = [...from];
    this.set(...p, what);
    while (p.some((v, i) => v !== to[i])) {
      const gaps = p.map((v, i) => Math.abs(to[i] - v));
      const i = gaps.indexOf(Math.max(...gaps));
      p[i] += Math.sign(to[i] - p[i]);
      this.set(...p, what);
    }
  }
  /** Pools fill what lies below a level, and streams run over an edge into them. */
  acid() {
    const pool = (cx, cz, rx, rz, level, deep) => {
      for (let x = Math.floor(cx - rx - 2); x <= cx + rx + 2; x++)
        for (let z = Math.floor(cz - rz - 2); z <= cz + rz + 2; z++) {
          const far = Math.hypot((x - cx) / rx, (z - cz) / rz) + (noise(x / 3, 2, z / 3, 6) - 0.5) * 0.5;
          if (far > 1.25) continue;
          for (let y = level + 1; y < level + 4; y++) if (far < 1.1 && this.get(x, y, z) !== RIB) this.set(x, y, z, AIR);
          if (far > 1) {
            if (this.get(x, level, z) === AIR) this.set(x, level, z, FLESH);
            continue;
          }
          const bottom = level - Math.round(deep * (1 - far));
          for (let y = level; y > bottom - 1; y--) this.set(x, y, z, ACID);
          this.set(x, bottom - 1, z, noise(x / 2.6, 3, z / 2.6, 12) > 0.56 ? ROCK : rnd(x, 3, z) > 0.7 ? CHITIN : BUMP);
        }
    };
    pool(ROOMS.first.at[0] + 3, ROOMS.first.at[2] + 3, 3.4, 2.6, 19, 1);
    pool(ROOMS.lake.at[0], ROOMS.lake.at[2] + 1, 9.5, 11, 10, 3);
    pool(ROOMS.hall.at[0] - 17, ROOMS.hall.at[2] - 6, 6, 9, 6, 2);
    pool(ROOMS.hall.at[0] + 16, ROOMS.hall.at[2] + 8, 7, 6, 6, 2);
    const fall = (x, z, from, to) => {
      for (let y = from; y > to; y--) this.set(x, y, z, FALL);
      this.set(x, from + 1, z, FLESH);
    };
    // Out of a hole high in the wall of the lake, and two in the hall.
    for (const [x, z] of [[84, 53], [85, 53], [86, 53], [85, 52]]) fall(x, z, this.roof(x, z, 14), 10);
    for (const [x, z] of [[27, 23], [28, 23], [27, 24]]) fall(x, z, this.roof(x, z, 10), 6);
    for (const [x, z] of [[63, 46], [64, 46]]) fall(x, z, this.roof(x, z, 10), 6);
  }
  /** Heaps of flesh around the mother, with her eggs on them. */
  mounds() {
    for (let i = 0; i < 11; i++) {
      const [a, far] = [(i / 11) * 2 * Math.PI + rnd(i, 31) * 0.3, 11 + rnd(i, 32) * 6];
      const [cx, cz, r, h] = [BED[0] + Math.cos(a) * far * 1.25, BED[1] + Math.sin(a) * far, 2.4 + rnd(i, 33) * 2, 1.6 + rnd(i, 34) * 2.2];
      for (let x = Math.floor(cx - r); x <= cx + r; x++)
        for (let z = Math.floor(cz - r); z <= cz + r; z++) {
          const up = Math.round(h * (1 - (Math.hypot(x - cx, z - cz) / r) ** 2));
          if (this.get(x, 13, z) !== AIR) continue;
          const y = this.floor(x, z, 13);
          if (up > 0 && y > 4 && y < 11 && ![ACID, FALL].includes(this.get(x, y - 1, z))) for (let k = 0; k < up; k++) this.set(x, y + k, z, rnd(x, k, z) > 0.4 ? BUMP : FLESH);
        }
    }
  }
  door() {
    const [x, y, z] = this.gate.map(Math.round);
    // A straight piece two blocks wide and two high, with a rim of shell that the keeper fits.
    const base = y - 2;
    for (let k = -4; k <= 5; k++)
      for (let i = -2; i <= 3; i++)
        for (let j = -1; j <= 3; j++) {
          const inside = i >= 0 && i < 2 && j >= 0 && j < 2;
          if (inside || (k > 1 && i > -2 && i < 3 && j >= 0 && j < 3)) this.set(x + i, base + j, z + k, AIR);
          else this.set(x + i, base + j, z + k, k === 1 ? CHITIN : FLESH);
        }
    this.gate = [x + 1, base, z];
  }
  furnish() {
    const put = (name, tile, x, y, z, turn = 0) => this.things.push({ name, tile, at: [x, y, z], turn });
    const free = (x, y, z) => this.get(x, y, z) === AIR && Math.hypot(x - this.gate[0], z - this.gate[2] - 2) > 5 && !DATA.cast.some(({ at, room }) => Math.hypot(x + 0.5 - at[0], z + 0.5 - at[2]) < room);
    this.each(2, (x, y, z) => {
      if (this.get(x, y, z) !== AIR) return;
      const ripe = this.ripe[this.id(x, y, z)];
      const [under, over] = [this.get(x, y - 1, z), this.get(x, y + 1, z)];
      const n = rnd(x, y * 7 + 3, z);
      const patch = noise(x / 5, y / 5, z / 5, 7);
      const alive = (b) => [FLESH, SLIME, VEIN, BUMP, STONES].includes(b);
      if (alive(under) && free(x, y, z)) {
        // Her own chamber is full of eggs, up to the walls, with a few ways through.
        const [a, b] = [ROOMS.hall.at, ROOMS.hall.size];
        const hers = Math.hypot((x - a[0]) / b[0], (z - a[2]) / b[2]) < 1.05 && y < 16 && patch > 0.4 && n > 0.3;
        if (hers || (patch > 0.63 && n > 0.78 - ripe * 0.15)) put(n > 0.95 ? 'brood_eggs_empty' : n > 0.72 ? 'brood_eggs_4' : n > 0.52 ? 'brood_eggs_2' : 'brood_eggs_1', 'brood_egg', x, y, z, Math.floor(rnd(x, 5, z) * 4) * 90);
        else if (patch < 0.36 && n > 0.86) put('feelers', 'feelers', x, y, z, Math.floor(rnd(x, 6, z) * 4) * 90);
      } else if (alive(over) && ripe > 0.3) {
        if (n > 0.968 - (y - 10) * 0.0012) put('acid_gland', 'acid_gland', x, y, z);
        else if (n > 0.8 && patch > 0.4) put('brood_fringe', 'brood_fringe', x, y, z);
        else if (n < 0.012 && this.get(x, y - 1, z) === AIR && this.get(x, y - 2, z) === AIR) put('cocoon', 'cocoon', x, y, z, Math.floor(rnd(x, 9, z) * 4) * 90);
      }
    });
    // The larder is full.
    const { at: [cx, cy, cz] } = ROOMS.larder;
    for (let i = 0; i < 15; i++) {
      const [x, z] = [Math.round(cx + (rnd(i, 21) - 0.5) * 13), Math.round(cz + (rnd(i, 22) - 0.5) * 13)];
      const y = this.roof(x, z, cy + 1);
      if (this.get(x, y, z) !== AIR) continue;
      const long = Math.min(y - cy - 2, Math.floor(rnd(i, 23) * 4));
      put('cocoon', 'cocoon', x, y - Math.max(0, long), z, (i % 4) * 90);
    }
    // A membrane is stretched where the larder opens into the hall.
    for (const [x, axis] of [[70, 0]])
      for (let y = 3; y < 24; y++)
        for (let z = 10; z < 36; z++) if (this.get(x, y, z) === AIR && this.ripe[this.id(x, y, z)] > 0.85 && z < 31) this.veils.push([x, y, z, axis]);
  }
  shine() {
    const queue = [];
    const seed = (x, y, z, v) => {
      const i = this.id(x, y, z);
      if (this.light[i] < v) (this.light[i] = v), queue.push([x, y, z]);
    };
    this.each(1, (x, y, z) => [ACID, FALL].includes(this.get(x, y, z)) && seed(x, y, z, 11));
    for (const { name, at } of this.things) {
      const level = { acid_gland: 14, brood_eggs_1: 5, brood_eggs_2: 6, brood_eggs_4: 8 }[name];
      if (level) seed(...at, level);
    }
    for (let i = 0; i < queue.length; i++) {
      const [x, y, z] = queue[i];
      const v = this.light[this.id(x, y, z)] - 1;
      if (v > 0) for (const [a, b, c] of [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]]) if (this.open(x + a, y + b, z + c)) seed(x + a, y + b, z + c, v);
    }
  }
  /** The colour of the light around a point, from the open blocks that touch it. */
  lit(blocks) {
    let [sum, n] = [0, 0];
    for (const p of blocks) if (this.open(...p)) (sum += this.light[this.id(...p)]), n++;
    const v = n ? sum / n / 15 : 0;
    const b = (v / (4 - 3 * v)) ** 0.6;
    return [0.52 + b * 0.7, 0.51 + b * 0.7, 0.56 + b * 0.48];
  }
}

const uvOf = (name) => {
  const [i, n, e] = [NAMES.indexOf(name), NAMES.length, 0.02];
  const at = (u, v) => [(i + u / 16) / n, v / 16];
  return [at(e, e), at(16 - e, e), at(16 - e, 16 - e), at(e, 16 - e)];
};
const push = (out, corners, normal, uv, tints) => corners.forEach((p, k) => out.push(...p, ...normal, ...uv[k], ...(Array.isArray(tints[0]) ? tints[k] : tints), 0, 0, 0, 0));
const NORMALS = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const SHADES = [1, 0.55, 0.68, 0.68, 0.85, 0.85];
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
function build(nest) {
  const [solid, wet] = [[], []];
  nest.each(0, (x, y, z) => {
    const what = nest.get(x, y, z);
    if (what === AIR) return;
    const p = [x, y, z];
    NORMALS.forEach((n, side) => {
      const q = p.map((v, i) => v + n[i]);
      const next = nest.get(...q);
      const [lo, hi] = [p.map((v) => v * 16), p.map((v) => v * 16 + 16)];
      if (what === ACID || what === FALL) {
        if (next !== AIR) return;
        if (side === 0) hi[1] -= 2;
        else if (what === ACID && nest.get(x, y + 1, z) === AIR) hi[1] -= 2;
        const c = [0.94, 0.6, 0.8, 0.8, 0.88, 0.88][side];
        push(wet, sideOf(lo, hi, side), n, uvOf(what === FALL && side > 1 ? 'acid_flow' : 'acid_still'), [c, c, c, 1]);
        return;
      }
      if (!nest.open(...q)) return;
      const axes = [0, 1, 2].filter((i) => !n[i]);
      const corners = sideOf(lo, hi, side);
      const tints = corners.map((c) => {
        const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (c[i] > p[i] * 16 ? 1 : -1) : v)));
        const d = q.map((v, j) => a[j] + b[j] - v);
        const shut = [a, b, d].filter((o) => !nest.open(...o)).length;
        return [...nest.lit([q, a, b, d]).map((v) => v * SHADES[side] * (1 - shut * 0.16)), 1];
      });
      let uv = uvOf(LOOKS[what]);
      if ([FLESH, BUMP, SLIME, VEIN].includes(what)) {
        const q = Math.floor(rnd(x + side * 31, y, z) * 4);
        uv = uv.map((_, i) => uv[(i + q) % 4]);
      }
      if (what === RIB) {
        const tall = [1, -1].some((d) => nest.get(x, y + d, z) === RIB);
        if (side < 2 && tall) uv = uvOf('chitin_rib_top');
        else if (!tall && (side > 1 || nest.get(x + 1, y, z) === RIB || nest.get(x - 1, y, z) === RIB)) uv = [uv[3], uv[0], uv[1], uv[2]];
      }
      // The veins give a little light of their own.
      if (what === VEIN) tints.forEach((t) => [0, 1, 2].forEach((i) => (t[i] = Math.max(t[i], 0.62 * SHADES[side]))));
      push(solid, corners, n, uv, tints);
    });
  });
  const model = (name, tile) => ({ elements: DATA.props[name], textures: { all: 'x/' + tile } });
  for (const { name, tile, at, turn } of nest.things) {
    const c = nest.lit([at]);
    const { elements, textures } = model(name, tile);
    // What glows is never darker than its own light; the rest takes the light of the place.
    for (const part of elements) {
      const from = solid.length;
      bake(solid, NAMES, { elements: [{ ...part, light_emission: 0 }], textures }, at.map((v) => v * 16), [0, turn]);
      const own = ((part.light_emission ?? 0) / 15) ** 1.2 * 1.1;
      for (let i = from; i < solid.length; i += STRIDE) for (let k = 0; k < 3; k++) solid[i + 8 + k] = Math.max(solid[i + 8 + k] * c[k], own);
    }
  }
  for (const [x, y, z] of nest.veils) {
    const c = nest.lit([[x, y, z], [x + 1, y, z]]).map((v) => 0.35 + v * 0.8);
    const quad = [[x * 16 + 8, y * 16 + 16, z * 16], [x * 16 + 8, y * 16 + 16, z * 16 + 16], [x * 16 + 8, y * 16, z * 16 + 16], [x * 16 + 8, y * 16, z * 16]];
    push(wet, quad, [1, 0, 0], uvOf('membrane'), [...c, 1]);
  }
  return { solid, wet };
}
