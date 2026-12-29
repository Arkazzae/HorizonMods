// The caves around the oasis, drawn from a seed: two loops that meet in the oasis, so nobody has to walk back the way
// they came. Every floor falls towards the water, and from every spot of light the next one can be seen. A mock-up of the
// layout, not the generator, but the rules here are the ones the generator is to follow.
const SIZE = [236, 118, 236];
const MID = 118;
const TOP = DEEP + 64;
const EYE = 2.3;
/** Kinds of chambers: name, half sizes, floor (world y), and how many bolts of glass reach it. */
const CHAMBERS = {
  oasis: { name: 'Oaza', size: [29, 24, 25], floor: -29, bolts: 6 },
  cistern: { name: 'Lustrzana Cysterna', size: [17, 11, 15], floor: -27, bolts: 0 },
  glass: { name: 'Szklany Las', size: [18, 14, 16], floor: -19, bolts: 13 },
  hourglass: { name: 'Klepsydra', size: [12, 0, 12], floor: -23, bolts: 1 },
  funnels: { name: 'Pole Lejów', size: [21, 10, 17], floor: -21, bolts: 3 },
  caravan: { name: 'Zaginiona Karawana', size: [8, 6, 7], floor: -13, bolts: 1 },
};
const HOURGLASS = { roof: 40, door: 27, pitch: 13 };
const DOOR = 6;
const dice = (seed) => { let n = 0; return (a = 1, b) => { const v = rnd(seed, ++n, 77); return b === undefined ? v * a : a + v * (b - a); }; };
const turn = (a, r) => [Math.cos(a) * r, Math.sin(a) * r];
const lerp = (a, b, f) => a + (b - a) * f;

/** Where everything is, before a single block is set. */
function plan(seed) {
  const d = dice(seed);
  const start = d(Math.PI * 2);
  const hand = d() > 0.5 ? 1 : -1;
  const rooms = { oasis: { x: MID, z: MID } };
  const slots = { glass: -0.62, hourglass: 0.62, cistern: Math.PI - 0.64, funnels: Math.PI + 0.64 };
  for (const [key, at] of Object.entries(slots)) {
    const [x, z] = turn(start + hand * (at + d(-0.12, 0.12)), d(68, 80));
    rooms[key] = { x: MID + x, z: MID + z };
  }
  const side = turn(start + hand * (Math.PI + 1.62 + d(-0.1, 0.1)), d(64, 74));
  rooms.caravan = { x: MID + side[0], z: MID + side[1] };
  for (const [key, room] of Object.entries(rooms)) Object.assign(room, { key, ...CHAMBERS[key], y: CHAMBERS[key].floor + DEEP });

  /** A dry river bed from one room to another. It bends, but never climbs more than one block in two. */
  const ways = [];
  const way = (from, to, o = {}) => {
    const [a, b] = [rooms[from], rooms[to]];
    const dir = Math.atan2(b.z - a.z, b.x - a.x);
    const edge = (r, angle) => { const [c, s] = [Math.cos(angle), Math.sin(angle)]; const k = 0.86 / Math.hypot(c / r.size[0], s / r.size[2]); return [r.x + c * k, r.z + s * k]; };
    const [p, q] = [edge(a, dir + d(-0.2, 0.2)), edge(b, dir + Math.PI + d(-0.2, 0.2))];
    const bend = (o.bend ?? d(9, 15)) * (d() > 0.5 ? 1 : -1);
    const [nx, nz] = [-Math.sin(dir), Math.cos(dir)];
    const [ya, yb] = [o.start ?? a.y, o.end ?? b.y];
    const cells = [];
    const n = Math.ceil(Math.hypot(q[0] - p[0], q[1] - p[1]) * 1.15);
    for (let i = 0; i <= n; i++) {
      const f = i / n;
      const s = Math.sin(f * Math.PI) * bend * (o.river ? 0.6 : 1) + Math.sin(f * Math.PI * 3) * bend * 0.22;
      cells.push({ x: lerp(p[0], q[0], f) + nx * s, z: lerp(p[1], q[1], f) + nz * s, y: lerp(ya, yb, Math.min(1, Math.max(0, (f - 0.05) / 0.9))), f });
    }
    let long = 0;
    cells.forEach((c, i) => { if (i) long += Math.hypot(c.x - cells[i - 1].x, c.z - cells[i - 1].z); c.at = long; });
    ways.push({ from, to, cells, long, ...o });
    return ways.at(-1);
  };
  way('hourglass', 'glass');
  way('glass', 'oasis');
  way('oasis', 'cistern', { river: true, end: rooms.cistern.y + 1 });
  way('cistern', 'funnels', { start: rooms.cistern.y + 1 });
  way('funnels', 'oasis');
  way('hourglass', 'oasis');
  way('funnels', 'caravan', { bend: 5, blind: true });

  // The canyon winds around the hourglass and comes out in the desert.
  const h = rooms.hourglass;
  const begin = Math.atan2(h.z - MID, h.x - MID);
  const canyon = [];
  for (let i = 0; i <= 150; i++) {
    const f = i / 150;
    const [x, z] = turn(begin + hand * (0.15 + f * 1.12), Math.hypot(h.x - MID, h.z - MID) + Math.sin(f * 7) * 4 + f * 7);
    canyon.push({ x: MID + x, z: MID + z, y: lerp(HOURGLASS.door + DEEP, TOP, f ** 1.05), f });
  }
  return { seed, rooms, ways, canyon, hand };
}

class Network extends World {
  constructor(seed) {
    super(...SIZE);
    this.cells.fill(KIND.SLATE);
    Object.assign(this, plan(seed), { d: dice(seed + 500), floors: new Map(), beams: [], falls: [], pools: [], plants: [], surface: [] });
    this.hollow();
    this.tunnels();
    this.gorge();
    this.water();
    this.pits();
    this.glassing();
    this.ground0();
    this.dress();
    this.daylight();
    this.route();
  }
  dune(x, z) { return TOP + Math.round((noise(x / 13, 0, z / 13, 40) - 0.5) * 5); }
  box(x, z, r, each) { for (let i = Math.max(1, Math.floor(x - r)); i <= Math.min(this.W - 2, x + r); i++) for (let k = Math.max(1, Math.floor(z - r)); k <= Math.min(this.L - 2, z + r); k++) each(i, k); }

  /** Rooms are flattened eggs with a floor of sand. */
  hollow() {
    for (const room of Object.values(this.rooms)) {
      const { key, x, z, y, size: [a, b, c] } = room;
      if (key === 'hourglass') { this.glassOfHours(room); continue; }
      this.box(x, z, Math.max(a, c) + 3, (i, k) => {
        const far = Math.hypot((i - x) / a, (k - z) / c);
        if (far > 1.15) return;
        const rise = Math.round(key === 'oasis' ? 7 * ease((far - 0.45) / 0.55) + (noise(i / 8, 0, k / 8, 51) - 0.4) * 3 * ease((far - 0.35) / 0.3) : 2.5 * ease((far - 0.6) / 0.4) + (key === 'cistern' ? 0 : noise(i / 7, 0, k / 7, 52) * 1.4 - 0.6));
        for (let j = y + rise; j < y + b * 1.25; j++) {
          const deep = far * far + ((j - y - b * 0.2) / b) ** 2;
          if (deep > 1.32) continue;
          if (deep > 0.68 && deep + (noise(i / 7, j / 5, k / 7, 3) - 0.5 + 0.4 * (noise(i / 3, j / 2.6, k / 3, 4) - 0.5)) * 0.45 >= 1) continue;
          this.set(i, j, k, AIR);
        }
      });
    }
  }
  /** A tall round room: sand runs from its roof onto a dune, and a ledge winds up along the wall. */
  glassOfHours({ x, z, y, size: [a] }) {
    const roof = HOURGLASS.roof + DEEP;
    this.box(x, z, a + 5, (i, k) => {
      const far = Math.hypot(i - x, k - z);
      const angle = Math.atan2(k - z, i - x) / (Math.PI * 2);
      for (let j = y; j < roof; j++) {
        const up = (j - y) / (roof - y);
        // Narrow in the middle, like the thing it is named after.
        const r = a * (0.74 + 0.42 * (2 * up - 0.95) ** 2) - ease((up - 0.86) / 0.14) * 7 + (noise(i / 6, j / 5, k / 6, 5) - 0.5) * 2.6;
        if (far > r) continue;
        const heap = far < 9 && j < y + 9 - far * 0.95;
        const step = (((j - y) / HOURGLASS.pitch - angle * this.hand) % 1 + 1) % 1;
        const ledge = far > r - 3.1 && step < 0.16 && j < HOURGLASS.door + DEEP + 1 && j > y;
        if (!heap && !ledge) this.set(i, j, k, AIR);
      }
    });
    this.falls.push({ x: Math.floor(x) + 0.5, z: Math.floor(z) + 0.5, low: y + 9, top: roof - 1 });
  }
  /** Water once ran here, so the walls lean over and back like waves and the floor is smooth. */
  tunnels() {
    for (const { cells, river, blind } of this.ways)
      for (const { x, y, z, at } of cells) {
        const w = (river ? 4.6 : 3.1) + Math.sin(at * 0.16) * 0.7 - (blind ? 0.6 : 0);
        const tall = (river ? 7 : 6.2) + Math.sin(at * 0.11 + 2) * 1.2;
        this.box(x, z, w + 2, (i, k) => {
          const far = Math.hypot(i - x, k - z);
          const low = Math.round(y);
          for (let j = low; j < low + tall; j++) {
            if (this.get(i, j, k) === AIR) continue;
            const lean = Math.sin((j - low) * 1.15 + at * 0.12) * 0.75 + (noise(i / 4, j / 3, k / 4, 6) - 0.5) * 1.4;
            const roof = ease((j - low - tall + 3) / 3) * w * 0.75;
            if (far < w + lean - roof) this.set(i, j, k, AIR);
          }
        });
      }
  }
  /** The way in: a slot that is open to the sky for its upper half. */
  gorge() {
    for (const { x, y, z, f } of this.canyon) {
      const w = 2.1 + ease((f - 0.75) / 0.25) * 3;
      this.box(x, z, w + 3, (i, k) => {
        const far = Math.hypot(i - x, k - z);
        const low = Math.round(y);
        const roof = f > 0.3 ? this.H : low + 7 + f * 14;
        for (let j = low; j < Math.min(roof, this.H); j++) if (this.get(i, j, k) !== AIR && far < w + Math.sin((j - low) * 0.55 + f * 20) * 0.9 + (noise(i / 5, j / 5, k / 5, 7) - 0.5) * 1.3 - (roof < this.H ? ease((j - roof + 4) / 4) * 1.6 : 0)) this.set(i, j, k, AIR);
      });
    }
  }
  water() {
    const { oasis, cistern } = this.rooms;
    const dig = (i, k, level, deep) => {
      for (let j = level + 1; j < level + 3; j++) if (this.get(i, j, k) !== AIR) this.set(i, j, k, AIR);
      for (let j = level; j > level - deep; j--) this.set(i, j, k, WATER);
    };
    this.pool = (x, z) => ((x - oasis.x) / 11) ** 2 + ((z - oasis.z) / 8) ** 2 + (noise(x / 4, 1, z / 4, 50) - 0.5) * 0.5;
    this.box(oasis.x, oasis.z, 15, (i, k) => { const p = this.pool(i, k); if (p < 1) dig(i, k, oasis.y - 1, p < 0.45 ? 4 : p < 0.8 ? 3 : 2); });
    // All of the cistern is under water but for the stones across it.
    const [a, , c] = cistern.size;
    this.stones = [];
    this.box(cistern.x, cistern.z, a + 1, (i, k) => { if (Math.hypot((i - cistern.x) / a, (k - cistern.z) / c) < 1.02 && this.get(i, cistern.y + 2, k) === AIR) dig(i, k, cistern.y, 3); });
    this.pools.push([oasis.x, oasis.y, oasis.z, 34], [cistern.x, cistern.y + 1, cistern.z, 30]);
    // The buried river comes down from the cistern in small steps.
    const river = this.ways.find((w) => w.river);
    river.cells.forEach(({ x, y, z, at }) => this.box(x, z, 2, (i, k) => {
      const far = Math.hypot(i - x, k - z);
      if (far < 1.7 + Math.sin(at * 0.21) * 0.4) { const level = Math.round(y) - 1; if (this.get(i, level + 1, k) === AIR && this.get(i, level, k) !== WATER) this.set(i, level, k, WATER); }
    }));
  }
  /** Funnels of antlions. There is always a way around them. */
  pits() {
    const { funnels: f } = this.rooms;
    this.traps = [];
    const angle = this.d(Math.PI * 2);
    for (let n = 0; n < 3; n++) {
      const [a, c] = turn(angle + (n * Math.PI * 2) / 3, 0.52);
      const [x, z, r] = [f.x + a * f.size[0], f.z + c * f.size[2], 4.6 + this.d(1.2)];
      let y = f.y;
      while (this.open(Math.floor(x), y - 1, Math.floor(z))) y--;
      this.box(x, z, r + 1, (i, k) => {
        const far = Math.hypot(i + 0.5 - x, k + 0.5 - z);
        if (far > r) return;
        for (let j = y + 3; j >= y - Math.round((1 - far / r) * 4.4); j--) this.set(i, j, k, AIR);
      });
      this.traps.push({ x, z, r, y: y - 4 });
    }
  }
  /** The floor under a point, looking down from `y`. */
  under(x, y, z) { let j = Math.floor(y); while (j > 1 && this.get(Math.floor(x), j - 1, Math.floor(z)) === AIR) j--; return j; }
  over(x, y, z) { let j = Math.floor(y); while (j < this.H - 1 && this.get(Math.floor(x), j + 1, Math.floor(z)) === AIR) j++; return j; }
  /** A bolt of glass from a roof up to the desert, and its light on the floor. `hang` is how far it sticks out below. */
  bolt(x, y, z, seed, hang = 2) {
    [x, z] = [Math.floor(x), Math.floor(z)];
    const roof = this.over(x, y, z);
    if (roof > TOP - 6) return false;
    const floor = this.under(x, y, z);
    const end = Math.max(floor + 3, roof - Math.floor(hang));
    const cells = [[x, end, z]];
    let side = rnd(seed, 1) > 0.5 ? 1 : -1;
    const surface = () => { const [i, , k] = cells.at(-1); return this.dune(i, k) + 1; };
    for (let i = 0; i < 200 && cells.at(-1)[1] < surface(); i++) {
      const step = (a, b, c) => { const p = cells.at(-1); cells.push([p[0] + a, p[1] + b, p[2] + c]); };
      const run = 2 + Math.floor(rnd(seed, i, 2) * 4);
      for (let k = 0; k < run && cells.at(-1)[1] < surface(); k++) step(0, 1, 0);
      if (rnd(seed, i, 3) > 0.4) side = -side;
      if (cells.at(-1)[1] > roof + 1 && cells.at(-1)[1] < TOP - 5) { const along = rnd(seed, i, 5) > 0.5; step(along ? side : 0, 0, along ? 0 : side); }
    }
    cells.reverse();
    if (cells.some((p) => this.pipes.has(this.id(...p)))) return false;
    this.pipe(cells, true);
    this.surface.push([cells[0][0], cells[0][2]]);
    this.beams.push([x + 0.5, end, z + 0.5, floor]);
    return true;
  }
  glassing() {
    const { d } = this;
    let n = this.seed * 100;
    const { oasis, cistern, glass, hourglass, funnels, caravan } = this.rooms;
    // One of them always stands over the water of the oasis: that is the light that plays on the walls.
    this.bolt(oasis.x + 2, oasis.y + 6, oasis.z - 1, ++n, 7);
    for (let i = 0, tries = 0; i < oasis.bolts - 1 && tries < 40; tries++) { const [a, c] = turn(i * 1.26 + d(0.5), d(0.5, 0.78)); if (this.bolt(oasis.x + a * oasis.size[0], oasis.y + 12, oasis.z + c * oasis.size[2], ++n, 4 + d(3))) i++; }
    for (let i = 0, tries = 0; i < glass.bolts && tries < 80; tries++) { const [a, c] = turn(d(Math.PI * 2), Math.sqrt(d()) * 0.8); if (this.bolt(glass.x + a * glass.size[0], glass.y + 6, glass.z + c * glass.size[2], ++n, 3 + d(10))) i++; }
    for (let i = 0; i < 3; i++) { const [a, c] = turn(i * 2.1 + d(0.6), 4.6); this.bolt(hourglass.x + a, hourglass.y + 34, hourglass.z + c, ++n, 3 + i * 2); }
    for (const f of [0.08, 0.22]) { const c = this.canyon[Math.round(f * 150)]; this.bolt(c.x, Math.round(c.y) + 2, c.z, ++n, 1); }
    // Beside every funnel, on the side of the middle, so that nobody walks into one in the dark.
    for (const { x, z, r } of this.traps) { const [a, c] = [funnels.x - x, funnels.z - z]; const far = Math.hypot(a, c); this.bolt(x + (a / far) * (r + 0.6), funnels.y + 5, z + (c / far) * (r + 0.6), ++n, 3); }
    this.bolt(caravan.x, caravan.y + 3, caravan.z, ++n, 2);
    // Along the ways a light about every 24 blocks, so that the next one is always in sight.
    for (const { cells, long, blind } of this.ways) {
      if (blind) continue;
      const count = Math.max(1, Math.round(long / 24));
      for (let i = 0; i < count; i++) {
        const c = cells.find((p) => p.at >= ((i + 0.5) / count) * long);
        for (const [a, b] of [[0, 0], [1, 0], [0, 1], [-1, 0], [0, -1]]) if (this.bolt(c.x + a, Math.round(c.y) + 2, c.z + b, ++n, 1)) break;
      }
    }
    // The old well above the cistern: a shaft that the sun shines down.
    const [x, z] = [Math.floor(cistern.x), Math.floor(cistern.z)];
    for (let j = cistern.y + 1; j < this.H; j++) for (let a = -1; a < 2; a++) for (let c = -1; c < 2; c++) if (Math.abs(a) + Math.abs(c) < 2) this.set(x + a, j, z + c, AIR);
    this.well = { x: x + 0.5, z: z + 0.5, low: cistern.y + 1, top: this.dune(x, z) };
  }
  /** What the rock looks like. Bands follow each other, redder the higher they are. */
  rock(x, y, z) {
    const wave = noise(x / 15, 0, z / 15, 60) * 7 + noise(x / 5, 0, z / 5, 61) * 1.6;
    const redder = noise(x / 9, y / 9, z / 9, 62) * 0.5 + ease((y - DEEP + 4) / 22);
    return (redder > 0.75 ? WARM : PALE)[(Math.floor(y * 0.72 + wave) + 40) % 18];
  }
  ground0() {
    const { W, H, L, cells } = this;
    const wet = new Set();
    for (let i = 0; i < cells.length; i++) if (cells[i] === WATER) wet.add(i % (W * L));
    this.moist = new Map();
    for (let y = 2; y < H - 1; y++) for (let z = 1; z < L - 1; z++) for (let x = 1; x < W - 1; x++) {
      const id = this.id(x, y, z);
      if (cells[id] > WATER) {
        const touches = cells[id + 1] <= WATER || cells[id - 1] <= WATER || cells[id + W] <= WATER || cells[id - W] <= WATER || cells[id + W * L] <= WATER || cells[id - W * L] <= WATER;
        if (!touches || cells[id] !== KIND.SLATE) continue;
        const roofed = cells[id + W * L] <= WATER;
        const soft = roofed || (cells[id + W * L * 2] <= WATER && y < H - 2);
        if (!soft) { cells[id] = this.rock(x, y, z); continue; }
        let near = 9;
        if (y < DEEP - 16) for (let a = -3; a <= 3; a++) for (let b = -3; b <= 3; b++) if (wet.has((z + b) * W + x + a)) near = Math.min(near, Math.hypot(a, b));
        const reach = near + (noise(x / 3, 0, z / 3, 70) - 0.5) * 2;
        cells[id] = cells[id + W * L] === WATER || reach < 1.2 ? KIND.WET : reach < 3 ? (noise(x / 2.5, 3, z / 2.5, 71) > 0.4 ? KIND.SPROUT : KIND.WET) : KIND.SAND;
        if (roofed && cells[id + W * L] === AIR) { this.floors.set(z * W + x, y); if (reach < 3) this.moist.set(z * W + x, near); }
      }
    }
  }
  dress() {
    const { d, W } = this;
    const { oasis, caravan, cistern, glass } = this.rooms;
    const put = (name, x, y, z, yaw) => this.things.push([name, x, y, z, yaw]);
    const taken = new Set();
    this.trunks = [];
    for (let i = 0, tries = 0; i < 7 && tries < 60; tries++) {
      const [a, c] = turn(i * 0.92 + d(0.4), d(13, 19));
      const [x, z] = [Math.floor(oasis.x + a), Math.floor(oasis.z + c * 0.86)];
      const y = this.floors.get(z * W + x);
      if (y === undefined || y > oasis.y + 6 || this.trunks.some(([p, , q]) => Math.hypot(p - x, q - z) < 6) || this.beams.some(([p, , q]) => Math.hypot(p - x, q - z) < 4)) continue;
      this.trunks.push([x, y + 1, z, 5 + Math.floor(d(4)), i & 3]);
      i++;
    }
    for (const [x, y, z, tall, way] of this.trunks) {
      const [a, b] = [[1, 0], [0, 1], [-1, 0], [0, -1]][way];
      const bend = Math.ceil(tall * 0.55);
      for (let i = 0; i < tall; i++) this.set(x + (i < bend ? 0 : a), y + i, z + (i < bend ? 0 : b), KIND.LOG);
      this.set(x, y + bend, z, KIND.LOG);
      for (const [part, dx, dy, dz] of DATA.palm) {
        if (part === 'trunk') continue;
        const [p, q] = [[dx, dz], [-dz, dx], [-dx, -dz], [dz, -dx]][way];
        put(part === 'leaves' ? 'palm_leaves' : 'palm_cluster', x + a + p, y + tall - 6 + dy, z + b + q, 0);
      }
      taken.add(z * W + x);
    }
    // What is left of a caravan, and the sand it lies in.
    const [cx, cz] = [Math.floor(caravan.x), Math.floor(caravan.z)];
    for (const [a, c, kind] of [[2, 1, KIND.BARREL], [3, 1, KIND.BARREL], [3, 2, KIND.PLANKS], [-2, -2, KIND.BARREL], [-3, 2, KIND.PLANKS]]) { const y = this.under(cx + a, caravan.y + 3, cz + c); this.set(cx + a, y, cz + c, kind); taken.add((cz + c) * W + cx + a); }
    for (const [a, c] of [[0, 2], [1, -2], [-1, 1], [-2, 0], [4, -1]]) { const key = (cz + c) * W + cx + a; const y = this.floors.get(key); if (y !== undefined) this.set(cx + a, y, cz + c, KIND.SUSPECT); }
    // Stones across the cistern, from one door to the other.
    for (const w of this.ways) {
      const at = w.from === 'cistern' ? w.cells[0] : w.to === 'cistern' ? w.cells.at(-1) : null;
      if (!at) continue;
      const far = Math.hypot(at.x - cistern.x, at.z - cistern.z);
      for (let s = 3.2; s < far + 2; s += 2.4) {
        const [x, z] = [cistern.x + ((at.x - cistern.x) / far) * s, cistern.z + ((at.z - cistern.z) / far) * s].map(Math.floor);
        for (const [a, c] of [[0, 0], [1, 0], [0, 1]]) if (this.get(x + a, cistern.y, z + c) === WATER) for (let j = cistern.y; j > cistern.y - 3; j--) this.set(x + a, j, z + c, KIND.SMOOTH);
      }
    }
    // Curtains of sand hang in two of the doors.
    for (const [n, w] of this.ways.entries()) if (n === 1 || n === 4) { const c = w.cells[Math.floor(w.cells.length * 0.2)]; const [x, z] = [Math.floor(c.x) + 1, Math.floor(c.z) + 1]; const low = this.under(x, Math.round(c.y) + 2, z); this.falls.push({ x: x + 0.5, z: z + 0.5, low, top: this.over(x, low + 2, z) + 1 }); }
    for (const f of this.falls) put('sand_heap', Math.floor(f.x), f.low, Math.floor(f.z), 0), taken.add(Math.floor(f.z) * W + Math.floor(f.x));
    this.queens = [];
    const lit = (x, z) => this.beams.some(([a, , c]) => Math.hypot(a - x, c - z) < 7);
    for (const [key, y] of this.floors) {
      const [x, z] = [key % W, Math.floor(key / W)];
      if (taken.has(key) || y > DEEP + 30 || this.get(x, y + 1, z) !== AIR || this.get(x, y + 2, z) !== AIR || this.pipes.has(this.id(x, y + 1, z))) continue;
      const [n, m, moist] = [rnd(x, 31, z), rnd(x, 32, z), this.moist.get(key)];
      const patch = noise(x / 4, 5, z / 4, 80);
      const home = Math.hypot((x - oasis.x) / 27, (z - oasis.z) / 24) < 1;
      if (moist !== undefined) {
        if (home && moist < 1.6 && patch > 0.4 && n > 0.3) { put('papyrus_stalk', x, y + 1, z); if (m > 0.4) put('papyrus_stalk', x, y + 2, z); put('papyrus', x, y + (m > 0.4 ? 3 : 2), z); }
        else if (n > 0.9) put('firefly_bush', x, y + 1, z);
        else if (n < 0.03) this.queens.push([x, y + 1, z]);
        continue;
      }
      // Plants follow the light: they grow where it falls, and dry grass shows the way to it.
      if (!lit(x, z) && !home) { if (n > 0.985) put('dead_bush', x, y + 1, z); continue; }
      if (n > 0.975) this.queens.push([x, y + 1, z]);
      else if (patch > 0.5 && n > 0.72) put(m > 0.5 ? 'short_dry_grass' : 'tall_dry_grass', x, y + 1, z);
      else if (patch < 0.36 && n > 0.86) put('prickly_pear', x, y + 1, z);
      else if (n < 0.02) put('dead_bush', x, y + 1, z);
    }
    // Shards that stand in the sand of the glass forest.
    for (let i = 0; i < 26; i++) { const [a, c] = turn(d(Math.PI * 2), Math.sqrt(d()) * 0.85); const [x, z] = [Math.floor(glass.x + a * glass.size[0]), Math.floor(glass.z + c * glass.size[2])]; const y = this.floors.get(z * W + x); if (y !== undefined) put('fulgurite_stub', x, y + 1, z, 0); }
    this.flood(this.lamp, this.queens.map(([x, y, z]) => [x, y, z, 11]));
  }
  daylight() {
    const seeds = [];
    const { W, H, L } = this;
    // The sky only comes in through the canyon and the well.
    for (const { x, z } of [...this.canyon, this.well]) this.box(x, z, 7, (i, k) => { for (let y = H - 1; y > 0 && this.open(i, y, k); y--) seeds.push([i, y, k, FULL]); });
    for (const [x, y, z, low] of this.beams) for (let j = y; j >= low; j--) seeds.push([Math.floor(x), j, Math.floor(z), Math.max(13, 19 - Math.floor((y - j) / 6))]);
    this.flood(this.sky, seeds);
  }

  /** The walk: in through the canyon, down the sand, and around both loops. */
  route() {
    const { rooms } = this;
    const out = [];
    const add = (x, y, z, room) => out.push({ x, y, z, room });
    const along = (from, to) => {
      const w = this.ways.find((v) => (v.from === from && v.to === to) || (v.from === to && v.to === from));
      const cells = w.from === from ? w.cells : [...w.cells].reverse();
      for (let i = 0; i < cells.length; i += 6) add(cells[i].x, cells[i].y + EYE, cells[i].z, null);
    };
    // Through a room on a bow that keeps away from its middle.
    const cross = (key, from, to, keep) => {
      const r = rooms[key];
      const door = (other) => { const w = this.ways.find((v) => (v.from === key && v.to === other) || (v.from === other && v.to === key)); return w.from === key ? w.cells[0] : w.cells.at(-1); };
      const [p, q] = [door(from), door(to)];
      const [a, b] = [Math.atan2(p.z - r.z, p.x - r.x), Math.atan2(q.z - r.z, q.x - r.x)];
      let sweep = ((b - a) % (Math.PI * 2) + Math.PI * 3) % (Math.PI * 2) - Math.PI;
      if (key === 'oasis' && Math.abs(sweep) < 1.6) sweep -= Math.sign(sweep) * Math.PI * 2;
      const n = Math.max(3, Math.round(Math.abs(sweep) * 5));
      for (let i = 1; i < n; i++) {
        const f = i / n;
        const quick = key === 'oasis' ? 7 : 2.4;
        const far = lerp(1, keep, Math.sin(Math.min(1, f * quick, (1 - f) * quick) * Math.PI * 0.5));
        const [c, s] = turn(a + sweep * f, 1);
        const [x, z] = [r.x + c * r.size[0] * 0.86 * far, r.z + s * r.size[2] * 0.86 * far];
        let y = r.y + 1;
        while (y < r.y + 14 && this.get(Math.floor(x), y, Math.floor(z)) !== AIR) y++;
        add(x, (key === 'cistern' ? r.y + 1 : Math.max(r.y, y)) + EYE, z, key);
      }
    };
    for (let i = this.canyon.length - 8; i >= 0; i -= 7) { const c = this.canyon[i]; add(c.x, c.y + EYE, c.z, 'canyon'); }
    const h = rooms.hourglass;
    for (let f = 0; f <= 1; f += 0.125) { const a = f * 5 * this.hand; add(h.x + Math.cos(a) * 5, lerp(HOURGLASS.door + DEEP + 2, h.y + 8, f), h.z + Math.sin(a) * 5, 'hourglass'); }
    along('hourglass', 'glass');
    cross('glass', 'hourglass', 'oasis', 0.35);
    along('glass', 'oasis');
    cross('oasis', 'glass', 'cistern', 0.62);
    along('oasis', 'cistern');
    cross('cistern', 'oasis', 'funnels', 0.3);
    along('cistern', 'funnels');
    cross('funnels', 'cistern', 'oasis', 0.12);
    along('funnels', 'oasis');
    cross('oasis', 'funnels', 'hourglass', 0.62);
    this.path = this.clear(out);
    let long = 0;
    this.path.forEach((p, i, all) => { if (i) long += Math.hypot(p.x - all[i - 1].x, p.y - all[i - 1].y, p.z - all[i - 1].z); p.at = long; });
    this.long = long;
  }
  /** Blocked for the eye: rock, a trunk or the leaves of a palm. */
  shut(x, y, z) {
    this.leaves ??= new Set(this.things.filter(([name]) => name.startsWith('palm')).map(([, a, b, c]) => this.id(a, b, c)));
    [x, y, z] = [x, y, z].map(Math.floor);
    return this.get(x, y, z) > WATER || this.leaves.has(this.id(x, y, z));
  }
  /** The place in a room with the best view of the point `at`: nothing in front of the lens, and most of the room in sight. */
  stand({ x, y, z, size: [a, , c] }, at, up) {
    let best = null;
    for (const far of [0.82, 0.7, 0.58]) for (let i = 0; i < 24; i++) {
      const [p, q] = turn((i / 24) * Math.PI * 2, far);
      const eye = [x + p * a, y + up, z + q * c];
      eye[1] = Math.max(eye[1], this.under(eye[0], y + up + 3, eye[2]) + 1.7);
      if (this.shut(...eye)) continue;
      const to = at.map((k, j) => k - eye[j]);
      const [yaw, pitch] = [Math.atan2(to[0], to[2]), Math.atan2(to[1], Math.hypot(to[0], to[2]))];
      let [sum, close] = [0, 9];
      for (const s of [-0.8, -0.55, -0.3, -0.1, 0.1, 0.3, 0.55, 0.8]) for (const t of [-0.4, -0.15, 0.15, 0.4]) {
        const d = [Math.sin(yaw + s) * Math.cos(pitch + t), Math.sin(pitch + t), Math.cos(yaw + s) * Math.cos(pitch + t)];
        let r = 0.5;
        while (r < 50 && !this.shut(eye[0] + d[0] * r, eye[1] + d[1] * r, eye[2] + d[2] * r)) r += 0.5;
        sum += Math.min(r, 34);
        close = Math.min(close, r / (t < 0 ? 0.6 : 1));
      }
      const worth = sum / 32 + close * 2.2;
      if (!best || worth > best.worth) best = { worth, eye };
    }
    return best?.eye ?? [x, y + up, z];
  }
  /** The same way in short steps, pulled tight like a string and pushed off whatever is too near to the eye. */
  clear(rough) {
    const way = [];
    rough.forEach((p, i) => {
      const q = rough[i + 1];
      if (!q) { way.push({ ...p }); return; }
      const n = Math.max(1, Math.round(Math.hypot(q.x - p.x, q.y - p.y, q.z - p.z) / 2));
      for (let k = 0; k < n; k++) way.push({ x: lerp(p.x, q.x, k / n), y: lerp(p.y, q.y, k / n), z: lerp(p.z, q.z, k / n), room: (k / n > 0.5 ? q : p).room });
    });
    for (const p of way) for (let i = 0; i < 8 && (this.shut(p.x, p.y, p.z) || this.shut(p.x, p.y - 1, p.z)); i++) p.y++;
    const ROOM = 1.5;
    for (let round = 0; round < 70; round++) for (let i = 1; i < way.length - 1; i++) {
      const [p, a, b] = [way[i], way[i - 1], way[i + 1]];
      const by = [0, 0, 0];
      const [x, y, z] = [p.x, p.y, p.z];
      for (let j = Math.floor(y - ROOM); j <= y + ROOM; j++) for (let k = Math.floor(z - ROOM); k <= z + ROOM; k++) for (let h = Math.floor(x - ROOM); h <= x + ROOM; h++) {
        if (!this.shut(h, j, k)) continue;
        // From the nearest point of the block, or from its middle for an eye that is inside.
        let d = [x - Math.min(h + 1, Math.max(h, x)), y - Math.min(j + 1, Math.max(j, y)), z - Math.min(k + 1, Math.max(k, z))];
        let far = Math.hypot(...d);
        if (far >= ROOM) continue;
        if (far < 1e-6) { d = [a.x + b.x - 2 * x + 0.01, 0.6, a.z + b.z - 2 * z + 0.01]; far = Math.hypot(...d); d.forEach((v, n) => (by[n] += (v / far) * 0.7)); continue; }
        d.forEach((v, n) => (by[n] += (v / far) * (ROOM - far) * 0.16));
      }
      const size = Math.max(1, Math.hypot(...by) / 0.7);
      p.x += (a.x + b.x - 2 * x) * 0.2 + by[0] / size;
      p.y += (a.y + b.y - 2 * y) * 0.2 + by[1] / size;
      p.z += (a.z + b.z - 2 * z) * 0.2 + by[2] / size;
    }
    return way;
  }
  /** What the rules ask for, measured in this very network. */
  measure() {
    const inside = this.path.filter((p) => p.room !== 'canyon');
    let [dark, last, longest] = [0, null, 0];
    for (const p of inside) {
      const s = this.sky[this.id(Math.floor(p.x), Math.floor(p.y), Math.floor(p.z))];
      if (s >= 5) { if (last !== null) longest = Math.max(longest, p.at - last); last = p.at; } else dark++;
    }
    const steps = this.ways.map(({ cells }) => Math.max(...cells.slice(8).map((c, i) => Math.abs(c.y - cells[i].y) / Math.max(0.1, c.at - cells[i].at))));
    return { long: Math.round(this.long), lights: this.beams.length, darkest: Math.round(longest), steepest: +Math.max(...steps).toFixed(2), dark: +(dark / inside.length).toFixed(2) };
  }
}

/* -------------------------------------------------------- into triangles */

/** Only the skin of the caves, seen from inside. Drawn without its back faces it can be looked into from any side. */
function cast(world) {
  const { W, H, L, cells } = world;
  const [solid, water, bare, veins] = [[], [], [], []];
  const jump = [W * L, -W * L, 1, -1, W, -W];
  const { sky, lamp } = world;
  for (let y = 1; y < H - 1; y++) for (let z = 1; z < L - 1; z++) for (let x = 1; x < W - 1; x++) {
    const id = world.id(x, y, z);
    const what = cells[id];
    if (what > WATER) continue;
    // Of the desert only the ground right around the way in is drawn.
    if (y > world.dune(x, z)) continue;
    if (what === WATER && cells[id + jump[0]] === AIR) push(water, cubeOf(x, y, z, 0, 14 / 16), SIX[0], uvOf('water_still'), [...HUE, 0.9], [...world.shine([[x, y + 1, z], [x, y, z]]), 1]);
    for (let side = 0; side < 6; side++) {
      const rock = cells[id + jump[side]];
      if (rock <= WATER) continue;
      const n = SIX[side].map((v) => -v);
      const face = side ^ 1;
      const at = [x + SIX[side][0], y + SIX[side][1], z + SIX[side][2]];
      const look = FACES_OF[rock];
      const axes = [0, 1, 2].filter((i) => !n[i]);
      const corners = cubeOf(...at, face);
      const [tints, lights] = [[], []];
      for (const c of corners) {
        const [a, b] = [c[axes[0]] > at[axes[0]] * 16 ? 1 : -1, c[axes[1]] > at[axes[1]] * 16 ? 1 : -1];
        const step = [1, W * L, W];
        const [i, j] = [a * step[axes[0]], b * step[axes[1]]];
        let [s, l, open, shut] = [0, 0, 0, 0];
        for (const k of [id, id + i, id + j, id + i + j]) if (cells[k] <= WATER) (s += sky[k]), (l += lamp[k]), open++; else shut++;
        const k = SHADES[face] * (1 - shut * 0.14) * (what === WATER ? 0.8 : 1);
        tints.push([...BASE.map((v) => v * k), 1]);
        lights.push([Math.min(0.8, (s / open / FULL) ** 1.35) * k, (l / open / FULL) ** 1.2 * k, 0]);
      }
      push(solid, corners, n, uvOf(look[face === 0 ? 0 : face === 1 ? 2 : 1] ?? look[0]), tints, lights);
    }
  }
  const PARTS = ['up', 'down', 'east', 'west', 'south', 'north'];
  // From outside the rock is left out, and the glass in it can be seen.
  for (const [id, { to, ends, host }] of world.pipes) {
    const [x, y, z] = world.where(id);
    const at = [x * 16, y * 16, z * 16];
    const extra = host && to.has('up') ? veins : bare;
    if (host) vein(bare, world, [x, y, z], to);
    if (!to.has('up')) { thing(extra, 'fulgurite_stub', at, [0.8, 0], 0, 0.55); continue; }
    const light = world.shine([[x, y, z]]);
    if (ends && !to.has('down')) { thing(extra, 'fulgurite_tip', at, light, 0, 0.8); continue; }
    thing(extra, 'fulgurite_core', at, light, 0, 0.55);
    for (const part of PARTS) if (to.has(part)) thing(extra, 'fulgurite_' + part, at, light, 0, 0.55);
  }
  for (const [name, x, y, z, yaw] of world.things) thing(bare, name, [x * 16, y * 16, z * 16], world.shine([[Math.floor(x + 0.5), Math.floor(y + 0.1), Math.floor(z + 0.5)]]), yaw ?? Math.floor(rnd(x, 8, z) * 8) * 45, name === 'fulgurite_stub' ? 0.2 : 0);
  // Round pieces of the desert around everything that can be seen from above.
  const seen = new Map();
  const patch = (x, z, r) => world.box(x, z, r, (i, k) => { if (Math.hypot(i + 0.5 - x, k + 0.5 - z) < r + (rnd(i, k, 5) - 0.5)) seen.set(k * W + i, [i, k]); });
  for (const [x, z] of world.surface) patch(x + 0.5, z + 0.5, 2.6);
  patch(world.well.x, world.well.z, 5);
  for (const c of world.canyon) if (c.f > 0.55 && c.f < 1) patch(c.x, c.z, 6 + c.f * 3);
  const desert = [];
  for (const [i, k] of seen.values()) {
    const y = world.dune(i, k);
    if (world.open(i, y, k)) continue;
    const flat = [[...BASE, 1], [0.8, 0, 0]];
    push(desert, cubeOf(i, y, k, 0), SIX[0], uvOf('sand'), ...flat);
    for (let side = 1; side < 6; side++) {
      const [a, , c] = SIX[side];
      const next = side > 1 && seen.has((k + c) * W + i + a) && !world.open(i + a, y, k + c);
      if (next) { if (world.dune(i + a, k + c) < y) push(desert, cubeOf(i, y, k, side), SIX[side], uvOf('sand'), [...BASE.map((v) => v * SHADES[side]), 1], [0.8 * SHADES[side], 0, 0]); continue; }
      for (let j = 0; j < (side === 1 ? 1 : 2); j++) push(desert, cubeOf(i, y - (side === 1 ? 1 : j), k, side), SIX[side], uvOf(j ? 'sandstone' : 'sand'), [...BASE.map((v) => v * SHADES[side]), 1], [0.62 * SHADES[side], 0, 0]);
    }
  }
  for (const [x, z] of world.surface) thing(bare, 'fulgurite_mouth_up', [x * 16, world.dune(x, z) * 16, z * 16], [0.8, 0]);
  // The rim of the old well.
  const rim = [];
  const { x, z, top } = world.well;
  for (let a = -2; a <= 2; a++) for (let c = -2; c <= 2; c++) if (Math.max(Math.abs(a), Math.abs(c)) === 2 && rnd(a, c, 9) > 0.18) for (let side = 0; side < 6; side++) push(rim, cubeOf(Math.floor(x) + a, top + 1, Math.floor(z) + c, side, rnd(a, c, 3) > 0.5 ? 1 : 0.5), SIX[side], uvOf('sandstone_top'), [...BASE.map((v) => v * SHADES[side]), 1], [0.8 * SHADES[side], 0, 0]);
  return { solid, water, extra: bare.concat(desert, rim), veins };
}
