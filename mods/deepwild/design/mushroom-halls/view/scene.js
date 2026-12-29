// The hall of the preview, built in blocks. Light spreads by one step per block, in turquoise and in amber, and what it
// does not reach belongs to the mold. It is a mock-up for looking at the biome, not its generator.
const NAMES = [...Object.keys(DATA.tiles), 'blank', 'puff', 'beam'];
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, i]));
const [W, H, L] = [80, 44, 80];
const FULL = 20;
// top, side, bottom; `gill` is what the inner side of a hat shows.
const LOOKS = [
  null,
  ['deepslate'], ['cobbled_deepslate'], ['tuff'], ['stone'], ['smooth_basalt'],
  ['mycelium_top', 'mycelium_side', 'dirt'], ['podzol_top', 'podzol_side', 'dirt'], ['dirt'], ['coarse_dirt'], ['rooted_dirt'],
  ['mushroom_stem'],
  ['red_mushroom_block', 'red_mushroom_block', 'mushroom_block_inside'],
  ['brown_mushroom_block', 'brown_mushroom_block', 'mushroom_block_inside'],
  ['inkcap_block', 'inkcap_block', 'inkcap_block'],
  ['inkcap_block', 'inkcap_hem', 'inkcap_gills_wet'],
  ['chanterelle_top', 'chanterelle_side', 'chanterelle_side'],
  ['glowcap_block', 'glowcap_block', 'glowcap_gills'],
  ['glowcap_gills', 'glowcap_gills', 'glowcap_gills'],
  ['inkcap_gills', 'inkcap_gills', 'inkcap_gills'],
];
const [AIR, SLATE, COBBLE, TUFF, STONE, BASALT, MYCELIUM, PODZOL, DIRT, COARSE, ROOTED, STEM, RED, BROWN, INKCAP, HEM, KURKA, LAMP, GILL, ROOF] = LOOKS.keys();
const HATS_OF = new Set([RED, BROWN, LAMP]);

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
const ease = (t) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
const SIX = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
/** How a plant turns to have its back on the wall that lies in this direction. */
const BACK = { '1,0': 90, '-1,0': -90, '0,1': 0, '0,-1': 180 };

const RING = { x: 39, z: 38, y: 8, r: 6 };
const DEN = { x: 63, z: 33, r: 12 };
const CLIFF = 15;

class Hall {
  cells = new Uint8Array(W * H * L);
  teal = new Uint8Array(W * H * L);
  amber = new Uint8Array(W * H * L);
  axis = new Map();
  things = [];
  lamps = [];
  mold = [];
  id = (x, y, z) => (y * L + z) * W + x;
  inside = (x, y, z) => x >= 0 && y >= 0 && z >= 0 && x < W && y < H && z < L;
  get(x, y, z) {
    return this.inside(x, y, z) ? this.cells[this.id(x, y, z)] : SLATE;
  }
  set(x, y, z, v) {
    if (this.inside(x, y, z)) this.cells[this.id(x, y, z)] = v;
  }
  open = (x, y, z) => this.get(x, y, z) === AIR;
  /** The highest ground under a point, which is where feet stand. */
  ground(x, z, from = 30) {
    let y = from;
    while (y > 1 && (this.open(x, y, z) || this.get(x, y, z) > ROOTED)) y--;
    return y;
  }
  floor(x, z) {
    const hill = 8 + (noise(x / 9, 0, z / 9, 2) - 0.45) * 7;
    const far = Math.hypot(x - RING.x, z - RING.z);
    let y = RING.y + (hill - RING.y) * ease((far - 7) / 7);
    const den = Math.hypot(x - DEN.x, z - DEN.z);
    y += (5 - y) * ease((DEN.r + 2 - den) / 7);
    // The way in comes down from behind the camera.
    y += Math.max(0, z - 62) * 0.35;
    return y;
  }
  path(x, z) {
    const middle = z > RING.z ? 39 + Math.sin((z - 38) * 0.14) * 5 : 39 - (z - 38) * 0.25 + Math.sin(z * 0.3) * 1.5;
    const side = z > 30 && z < 44 && x > 44 ? Math.abs(z - 38 + (x - 44) * 0.18) : 99;
    return Math.min(z < 14 ? 99 : Math.abs(x - middle), side) + (noise(x / 3, 3, z / 3, 8) - 0.5) * 2.2;
  }

  constructor() {
    this.cells.fill(SLATE);
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++) {
        const floor = this.floor(x, z);
        for (let y = 2; y < H - 1; y++) {
          const n = noise(x / 7, y / 6, z / 7) - 0.5 + 0.45 * (noise(x / 2.8, y / 2.6, z / 2.8, 1) - 0.5);
          const hall = ((x - 40) / 36) ** 2 + ((y - 7) / 29) ** 2 + ((z - 37) / 34) ** 2 + n * 0.42 < 1;
          const way = z > 60 && Math.hypot((x - 42) * 0.8, y - 14) < 9 + n * 4;
          const ledge = x < CLIFF + n * 1.5 && y < 19 + n * 3 && z > 14 && z < 60;
          if ((hall || way) && y > floor + 0.5 && !ledge) this.set(x, y, z, AIR);
        }
      }
    this.rock();
    this.giants();
    this.light();
    this.rot();
    this.plant();
    this.walls();
  }
  rock() {
    for (let x = 0; x < W; x++)
      for (let z = 0; z < L; z++)
        for (let y = 0; y < H; y++) {
          if (this.open(x, y, z)) continue;
          const n = noise(x / 6, y / 4, z / 6, 3);
          const deep = y < 17 + (noise(x / 5, 0, z / 5, 6) - 0.5) * 12;
          this.set(x, y, z, n > 0.66 ? TUFF : n < 0.3 ? (deep ? COBBLE : TUFF) : noise(x / 4, y / 5, z / 4, 7) > 0.72 ? BASALT : deep ? SLATE : STONE);
          if (!this.open(x, y + 1, z) || y > 25) continue;
          const way = this.path(x, z);
          const soil = way < 1.2 && y < 20 ? (rnd(x, 2, z) > 0.45 ? COARSE : ROOTED) : noise(x / 5, y / 5, z / 5, 9) > 0.7 ? PODZOL : MYCELIUM;
          this.set(x, y, z, soil);
          for (let i = 1; i < 3; i++) if (!this.open(x, y - i, z)) this.set(x, y - i, z, rnd(x, y - i, z) > 0.75 ? ROOTED : DIRT);
        }
  }
  hat(x, y, z, kind, cx, cz) {
    if (!this.open(x, y, z)) return;
    this.set(x, y, z, kind);
    this.axis.set(this.id(x, y, z), [cx, cz]);
  }
  stem(x, z, tall, wide = 0) {
    const y = this.ground(x, z);
    for (let i = 0; i <= tall; i++)
      for (let a = -wide; a <= wide; a++) for (let b = -wide; b <= wide; b++) if (Math.abs(a) + Math.abs(b) < 2 || i < 2) if (this.open(x + a, y + i, z + b) || i === 0) this.set(x + a, y + i, z + b, STEM);
    return y;
  }
  /** `rows` are radii from the bottom of the hat up; a row is hollow when the next one covers it. */
  dome(cx, cz, y, rows, kind) {
    rows.forEach((r, i) => {
      const next = rows[i + 1] ?? -1;
      for (let x = Math.floor(-r); x <= r; x++)
        for (let z = Math.floor(-r); z <= r; z++) {
          const far = Math.hypot(x, z);
          if (far <= r + 0.3 && (far > next - 0.8 || i === rows.length - 1)) this.hat(cx + x, y + i, cz + z, Array.isArray(kind) ? kind[Math.min(i, kind.length - 1)] : kind, cx, cz);
        }
    });
  }
  giants() {
    const red = (x, z, tall, k = 1) => { const y = this.stem(x, z, tall, k > 1 ? 1 : 0); this.dome(x, z, y + tall - 2, [5.4, 5.8, 5.4, 4.5, 3].map((r) => r * k), RED); };
    const brown = (x, z, tall, r) => { const y = this.stem(x, z, tall, r > 6 ? 1 : 0); this.dome(x, z, y + tall, [r, r - 1.6], BROWN); for (let a = -r; a <= r; a++) for (let b = -r; b <= r; b++) if (Math.hypot(a, b) <= r + 0.2 && Math.hypot(a, b) > r - 1 && rnd(x + a, 1, z + b) > 0.45) this.hat(x + a, y + tall - 1, z + b, BROWN, x, z); };
    const inkcap = (x, z, tall, k = 1) => {
      const y = this.stem(x, z, tall);
      this.dome(x, z, y + tall - 7, [3.6, 3.2, 3, 3, 2.8, 2.5, 2, 1.2].map((r) => r * k), [HEM, INKCAP]);
      for (let a = -3; a <= 3; a++) for (let b = -3; b <= 3; b++) if (Math.hypot(a, b) <= 3.2 * k) this.hat(x + a, y + tall - 6, z + b, ROOF, x, z);
      this.things.push(['ink_drips', x, y + tall - 8, z, 3.6 * k]);
    };
    const kurka = (x, z, k = 1) => {
      const y = this.ground(x, z);
      const rows = [1.6, 1.3, 1.2, 1.3, 1.5, 1.9, 2.5, 3.3, 4.3, 5.4].map((r) => r * k);
      for (let i = 0; i <= rows.length; i++)
        for (let a = -8; a <= 8; a++)
          for (let b = -8; b <= 8; b++) {
            const angle = Math.atan2(b, a);
            const wave = Math.sin(angle * 5 + x) * 0.7 + Math.sin(angle * 3) * 0.5;
            const r = (rows[Math.min(i, rows.length - 1)] ?? 0) + (i > 6 ? wave * (i - 6) * 0.3 : 0);
            const far = Math.hypot(a, b);
            // The rim stands up, with a bowl inside.
            if (i === rows.length ? far <= r + 0.5 && far > r - 0.9 && wave > -0.2 : far <= r && (i < 8 || far > r - 2.6 || i === 8)) if (this.open(x + a, y + 1 + i, z + b)) this.set(x + a, y + 1 + i, z + b, KURKA);
          }
      this.lamps.push([x, y + 11, z, 15, 1]);
      return y + 10;
    };
    const lamp = (x, z, tall, r) => {
      const y = this.stem(x, z, tall);
      const top = y + tall;
      this.dome(x, z, top, [r, r - 0.2, r - 1.2, r - 2.6], LAMP);
      for (let a = -r; a <= r; a++) for (let b = -r; b <= r; b++) if (Math.hypot(a, b) <= r - 0.7 && (a || b)) { this.hat(x + a, top, z + b, GILL, x, z); }
      this.lamps.push([x + 1, top - 1, z, FULL, 0], [x - 1, top - 1, z, FULL, 0]);
      this.beams.push([x + 0.5, top, z + 0.5, r, y + 1]);
    };
    this.beams = [];
    // Placed by hand, so that every kind can be told by its outline.
    red(27, 42, 14, 1.12); red(56, 14, 12); red(66, 54, 9, 0.8);
    brown(27, 21, 13, 7); brown(53, 27, 9, 5); brown(23, 57, 8, 5);
    inkcap(38, 14, 21, 1.2); inkcap(45, 10, 16); inkcap(33, 10, 13, 0.85); inkcap(21, 25, 14, 0.9);
    kurka(54, 47); kurka(30, 50, 0.62);
    lamp(31, 31, 10, 4); lamp(47, 32, 7, 3); lamp(39, 24, 12, 4); lamp(52, 60, 8, 3); lamp(19, 49, 6, 3); lamp(20, 34, 10, 3); lamp(24, 14, 9, 3);
  }
  light() {
    const flood = (field, seeds) => {
      const queue = [];
      const seed = (x, y, z, v) => { if (v > 0 && this.open(x, y, z) && field[this.id(x, y, z)] < v) { field[this.id(x, y, z)] = v; queue.push(x, y, z); } };
      for (const s of seeds) seed(...s);
      for (let i = 0; i < queue.length; i += 3) for (const [a, b, c] of SIX) seed(queue[i] + a, queue[i + 1] + b, queue[i + 2] + c, field[this.id(queue[i], queue[i + 1], queue[i + 2])] - 1);
    };
    this.flood = flood;
    flood(this.teal, this.lamps.filter((l) => !l[4]));
    flood(this.amber, this.lamps.filter((l) => l[4]));
  }
  /** Mold takes what the light leaves, thicker towards the middle of its den. */
  rot() {
    for (let x = 2; x < W - 2; x++)
      for (let z = 2; z < L - 2; z++)
        for (let y = 2; y < 17; y++) {
          if (this.open(x, y, z) || this.get(x, y, z) > ROOTED) continue;
          const far = Math.hypot(x - DEN.x, (y - 5) * 0.9, z - DEN.z) + (noise(x / 3, y / 3, z / 3, 12) - 0.5) * 8;
          SIX.forEach((n, side) => {
            const q = [x + n[0], y + n[1], z + n[2]];
            if (side === 1 || !this.open(...q)) return;
            const lit = this.teal[this.id(...q)] / FULL;
            const depth = 1.5 - far / 8.5 - Math.max(0, lit - 0.35) * 2.4 - (side ? 0.25 : 0);
            if (depth < 0.12 + rnd(x, y, z) * 0.12) return;
            const stage = depth > 0.72 ? 3 : depth > 0.4 ? 2 : 1;
            const plant = side === 0 && stage > 1 && rnd(x, 41, z) > (stage > 2 ? 0.42 : 0.7) ? (stage > 2 && rnd(x, 42, z) > 0.45 ? 'mold_ripe' : 'mold_fuzz') : null;
            this.mold.push({ at: [x, y, z], side, stage, plant, gone: 0 });
          });
        }
    this.rotten = new Set(this.mold.filter((m) => !m.side).map((m) => m.at[2] * W + m.at[0]));
  }
  plant() {
    const small = ['red_mushroom', 'brown_mushroom', 'crimson_fungus', 'warped_fungus', 'chanterelle', 'inkcap', 'coral_fungus'];
    const clear = new Set();
    const taken = (x, z) => clear.has(z * W + x);
    // The ring: one of every kind, over and over.
    const ring = ['red_mushroom', 'chanterelle', 'warped_fungus', 'brown_mushroom', 'coral_fungus', 'crimson_fungus', 'inkcap'];
    for (let i = 0; i < 28; i++) {
      const a = (i / 28) * Math.PI * 2;
      const [x, z] = [Math.round(RING.x + Math.cos(a) * RING.r), Math.round(RING.z + Math.sin(a) * RING.r)];
      if (taken(x, z)) continue;
      clear.add(z * W + x);
      this.things.push([ring[i % 7], x, this.ground(x, z, 12), z]);
    }
    for (let x = 2; x < W - 2; x++)
      for (let z = 2; z < L - 2; z++) {
        const y = this.ground(x, z);
        const soil = this.get(x, y, z);
        if (![MYCELIUM, PODZOL].includes(soil) || !this.open(x, y + 1, z) || taken(x, z) || this.rotten.has(z * W + x)) continue;
        if (Math.hypot(x - RING.x, z - RING.z) < RING.r + 1.2 || this.path(x, z) < 1.8 || Math.hypot(x - DEN.x, z - DEN.z) < 7) continue;
        const n = rnd(x, 31, z);
        const patch = noise(x / 4, 5, z / 4, 20);
        const kind = small[Math.floor(noise(x / 7, 9, z / 7, 21) * 2.6 * 7) % 7];
        if (noise(x / 3.5, 1, z / 3.5, 22) > 0.68 && n > 0.45) this.things.push(['glowcaps_' + (1 + Math.floor(rnd(x, 3, z) * 3)), x, y, z]);
        else if (patch > 0.5 && n > 0.72) this.things.push([kind, x, y, z]);
        else if (n > 0.975) this.things.push([small[Math.floor(rnd(x, 4, z) * 7)], x, y, z]);
      }
    this.flood(this.teal, this.things.filter(([name]) => name.startsWith('glowcaps')).map(([, x, y, z]) => [x, y + 1, z, 11]));
    this.flood(this.amber, this.things.filter(([name]) => name === 'chanterelle').map(([, x, y, z]) => [x, y + 1, z, 5]));
  }
  walls() {
    const used = new Set();
    const put = (name, x, y, z, a, b) => {
      const spot = [x, y, z].join();
      if (used.has(spot) || !this.open(x, y, z) || this.open(x + a, y, z + b) || this.get(x + a, y, z + b) > ROOTED) return false;
      used.add(spot);
      this.things.push([name, x, y - 1, z, BACK[a + ',' + b]]);
      return true;
    };
    // The stairs of shelf mushrooms up the cliff: each one is a jump away from the last.
    this.steps = [];
    for (let i = 0; i < 6; i++) {
      const [y, z] = [this.floor(18, 46) + 2 + i * 1.75, 46 - i * 2];
      for (let x = 24; x > 8; x--) {
        const h = Math.round(y);
        if (!this.open(x - 1, h, z) && this.open(x, h, z)) { if (put('shelf_large', x, h, z, -1, 0)) this.steps.push([x + 0.35, h + 11 / 16, z + 0.5]); break; }
      }
    }
    for (let x = 2; x < W - 2; x++)
      for (let z = 2; z < L - 2; z++)
        for (let y = 7; y < 30; y++) {
          if (!this.open(x, y, z)) continue;
          for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
            if (this.open(x + a, y, z + b) || this.get(x + a, y, z + b) > ROOTED) continue;
            if (Math.hypot(x - DEN.x, z - DEN.z) < 13 && y < 14) continue;
            // Only on a real wall, never on a step in the floor.
            if ([-1, 1].some((d) => this.open(x + a, y + d, z + b) || !this.open(x, y + d, z))) continue;
            const n = rnd(x * 3 + a, y, z * 3 + b);
            const zone = noise(x / 5, y / 4, z / 5, 30);
            if (zone > 0.72 && n > 0.62 && ![[0, 1], [0, -1], [1, 0], [-1, 0]].some(([side, up]) => used.has([x + side * Math.abs(b), y + up, z + side * Math.abs(a)].join()))) put('lions_mane', x, y, z, a, b);
            else if (zone < 0.24 && n > 0.45) put('oyster', x, y, z, a, b);
            else if (zone > 0.47 && zone < 0.53 && n > 0.86) put(n > 0.93 ? 'shelf_large' : 'shelf_small', x, y, z, a, b);
          }
          if (y > 15 && !this.open(x, y + 1, z) && this.get(x, y + 1, z) <= ROOTED && noise(x / 4, 2, z / 4, 31) > 0.74 && rnd(x, y, z) > 0.4) this.things.push(['hanging_hyphae', x, y - 1, z]);
        }
  }
  /** The colour of the light around a point, from the open blocks that touch it. */
  shine(blocks) {
    let [t, a, n] = [0, 0, 0];
    for (const [x, y, z] of blocks)
      if (this.open(x, y, z) && this.inside(x, y, z)) {
        const i = this.id(x, y, z);
        t += this.teal[i];
        a += this.amber[i];
        n++;
      }
    if (!n) return [0.16, 0.15, 0.22];
    const curve = (v) => (v / FULL) ** 1.25;
    const [b, c] = [curve(t / n), curve(a / n)];
    return [0.36 + b * 0.62 + c * 1.1, 0.36 + b * 1.02 + c * 0.76, 0.41 + b * 0.92 + c * 0.32].map((v) => Math.min(1.35, v));
  }
}

const SHADES = [1, 0.6, 0.72, 0.72, 0.88, 0.88];
const uvOf = (name, x = 0, y = 0, w = 16, h = 16) => {
  const e = 0.03;
  const n = NAMES.length;
  const at = (u, v) => [(TILE[name] + u / 16) / n, v / 16];
  return [at(x + e, y + e), at(x + w - e, y + e), at(x + w - e, y + h - e), at(x + e, y + h - e)];
};
const push = (out, corners, normal, uv, tints) => corners.forEach((p, k) => out.push(...p, ...normal, ...uv[k], ...(Array.isArray(tints[0]) ? tints[k] : tints), 0, 0, 0, 0));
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

function build(hall) {
  const solid = [];
  for (let y = 0; y < H; y++)
    for (let z = 0; z < L; z++)
      for (let x = 0; x < W; x++) {
        const what = hall.get(x, y, z);
        if (what === AIR) continue;
        const look = LOOKS[what];
        const p = [x, y, z];
        const axis = hall.axis.get(hall.id(x, y, z));
        SIX.forEach((n, side) => {
          const q = p.map((v, i) => v + n[i]);
          if (!hall.open(...q) || !hall.inside(...q)) return;
          const axes = [0, 1, 2].filter((i) => !n[i]);
          const corners = sideOf(p.map((v) => v * 16), p.map((v) => v * 16 + 16), side);
          const glows = what === GILL || (what === LAMP && side !== 1);
          const tints = corners.map((c) => {
            const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (c[i] > p[i] * 16 ? 1 : -1) : v)));
            const d = q.map((v, j) => a[j] + b[j] - v);
            const shut = [a, b, d].filter((o) => !hall.open(...o)).length;
            const lit = hall.shine([q, a, b, d]);
            if (what === GILL) return [1.12, 1.2, 1.15, 1];
            return [...lit.map((v, i) => (glows ? Math.max(v, [0.75, 0.95, 0.95][i]) : v) * SHADES[side] * (1 - shut * 0.15)), 1];
          });
          let name = look[side === 0 ? 0 : side === 1 ? 2 : 1] ?? look[0];
          const inner = axis && side > 1 && (x - axis[0]) * n[0] + (z - axis[1]) * n[2] < 0;
          if (inner && HATS_OF.has(what)) name = look[2];
          if (inner && what === HEM) name = 'inkcap_gills_wet';
          push(solid, corners, n, uvOf(name), tints);
        });
      }
  for (const [name, x, y, z, yaw] of hall.things) {
    if (name === 'ink_drips') {
      // Ink runs off the edge of the bell.
      for (let a = -6; a <= 6; a++) for (let b = -6; b <= 6; b++) if (hall.get(x + a, y + 1, z + b) === HEM && hall.open(x + a, y, z + b)) for (const [c, d] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) if (hall.open(x + a + c, y + 1, z + b + d) && a * c + b * d > 0) {
        const side = c > 0 ? 2 : c < 0 ? 3 : d > 0 ? 4 : 5;
        const lo = [(x + a) * 16, y * 16, (z + b) * 16];
        push(solid, sideOf(lo, lo.map((v) => v + 16), side), SIX[side], uvOf('ink_drips'), [...hall.shine([[x + a, y, z + b]]).map((v) => v * 0.9), 1]);
      }
      continue;
    }
    thing(solid, name, [x * 16, (y + 1) * 16, z * 16], hall.shine([[x, y + 1, z]]), yaw ?? Math.floor(rnd(x, 8, z) * 8) * 45);
  }
  return solid;
}
const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
/** Puts a block model down, turned around the middle of its block. */
function thing(out, name, at, light, yaw = 0) {
  const spin = M.bone([at[0] + 8, at[1], at[2] + 8], [0, yaw, 0], [1, 1, 1]);
  const bright = name.startsWith('glowcaps');
  for (const { from, to, rotation: r, faces } of DATA.models[name]) {
    const o = r?.origin ?? [0, 0, 0];
    const angles = !r ? [0, 0, 0] : r.axis ? ['x', 'y', 'z'].map((a) => (a === r.axis ? r.angle : 0)) : [r.x, r.y, r.z];
    const own = M.bone([o[0] - 8, o[1], o[2] - 8], angles, [1, 1, 1]);
    MC.forEach((key, side) => {
      const f = faces[key];
      if (!f) return;
      const corners = sideOf(from, to, side).map((p) => go(spin, go(own, p.map((v, i) => v - o[i]))));
      const [u0, v0, u1, v1] = f.uv ?? [0, 0, 16, 16];
      let uv = uvOf(f.tile, Math.min(u0, u1), Math.min(v0, v1), Math.abs(u1 - u0), Math.abs(v1 - v0));
      if (u1 < u0) uv = [uv[1], uv[0], uv[3], uv[2]];
      if (v1 < v0) uv = [uv[3], uv[2], uv[1], uv[0]];
      const c = light.map((v, i) => Math.min(1.35, (bright ? Math.max(v, [0.95, 1.12, 1.1][i]) : v * 1.08) * [1.1, 0.72, 0.9, 0.9, 1, 1][side]));
      push(out, corners, SIX[side], uv, [...c, 1]);
    });
  }
}
/** Mold on one side of a block. It lies a little above it, like glow lichen. */
function film(out, hall, m, stage) {
  const [x, y, z] = m.at;
  const n = SIX[m.side];
  const q = m.at.map((v, i) => v + n[i]);
  const lit = hall.shine([q]).map((v) => v * 1.12 * SHADES[m.side]);
  const corners = sideOf(m.at.map((v) => v * 16), m.at.map((v) => v * 16 + 16), m.side).map((c) => c.map((v, i) => v + n[i] * 0.25));
  // Turned by quarters, so that a big patch doesn't show its tile.
  const turn = Math.floor(rnd(x, y, z) * 4);
  const uv = uvOf(['mold_film', 'mold_mat', 'mold_fur'][stage - 1]);
  push(out, corners, n, uv.map((_, i) => uv[(i + turn) % 4]), [...lit, 1]);
}
