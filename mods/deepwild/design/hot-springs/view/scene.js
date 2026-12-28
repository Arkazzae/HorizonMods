// The cave of the preview: terraces under a chimney that is open to the snow. It is built in blocks, with the light of
// the game (sky and block light spread by one step per block), and it is not the generator of the biome.
const NAMES = DATA.tiles.names;
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, i]));
const [W, H, L] = [54, 40, 60];
const AIR = 0, ROCK = 1, TRAV = 2, RUST = 3, OCHRE = 4, ALGAE = 5, SINTER = 6, SNOW = 7, WATER = 8;
const LOOKS = {
  [ROCK]: ['rock', 'rock'], [TRAV]: ['travertine', 'travertine_side'], [RUST]: ['rust_mat', 'travertine_side'], [OCHRE]: ['ochre_mat', 'travertine_side'],
  [ALGAE]: ['algae_mat', 'travertine_side'], [SINTER]: ['sinter', 'travertine_side'], [SNOW]: ['snow', 'snow_side'],
};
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

class Cave {
  cells = new Uint8Array(W * H * L);
  sky = new Uint8Array(W * H * L);
  glow = new Uint8Array(W * H * L);
  tiers = new Int8Array(W * L).fill(-1);
  spills = new Set();
  things = [];
  id = (x, y, z) => (y * L + z) * W + x;
  get(x, y, z) {
    return x < 0 || z < 0 || y < 0 || x >= W || z >= L ? ROCK : y >= H ? AIR : this.cells[this.id(x, y, z)];
  }
  set(x, y, z, v) {
    if (x >= 0 && y >= 0 && z >= 0 && x < W && y < H && z < L) this.cells[this.id(x, y, z)] = v;
  }
  open = (x, y, z) => this.get(x, y, z) === AIR || this.get(x, y, z) === WATER;
  top(x, z) {
    let y = 4;
    while (y < H && this.get(x, y + 1, z) !== AIR) y++;
    return y;
  }

  constructor() {
    const [cx, cz] = (this.spring = [26, 15]);
    this.cells.fill(ROCK);
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++)
        for (let y = 5; y < H; y++) {
          const n = noise(x / 5, y / 5, z / 5) - 0.5 + 0.5 * (noise(x / 2.3, y / 2.3, z / 2.3, 1) - 0.5);
          const hall = ((x - 27) / 23) ** 2 + ((y - 6) / 16) ** 2 + ((z - 26) / 22) ** 2 + n * 0.45 < 1;
          // The passage that leads in, where the terraces are seen for the first time.
          const way = z > 36 && Math.hypot(x - 36 + (z - 40) * 0.1, (y - 9.5) * 1.05) < 6.2 + n * 2;
          const wide = 3.6 + Math.max(0, y - 24) * 0.09 + n * 2.2;
          if (hall || way || (y > 8 && Math.hypot(x - cx, z - cz) < wide)) this.set(x, y, z, AIR);
        }
    this.terraces(cx, cz);
    this.snow(cx, cz);
    this.plant();
    // Nobody sits in a flower.
    this.things = this.things.filter(([, x, , z]) => DATA.lizards.every(({ at }) => Math.hypot(x + 0.5 - at[0], z + 0.5 - at[1]) > 1.9));
    this.light();
  }
  terraces(cx, cz) {
    const tier = (x, z) => this.tiers[z * W + x];
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++) {
        const [dx, dz] = [x - cx, z - cz];
        const angle = Math.atan2(dz, dx);
        const far = Math.hypot(dx, dz * 0.92) + 0.9 * Math.sin(angle * 5 + 1) + 0.5 * Math.sin(angle * 9 + 2) + 1.6 * (noise(x / 4, 3, z / 4, 7) - 0.5);
        const k = Math.max(0, Math.floor((far - 0.6) / 4.3));
        if (k < 5 && this.get(x, 11, z) === AIR) this.tiers[z * W + x] = k;
      }
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++) {
        const k = tier(x, z);
        if (k < 0) {
          // The floor of the hall, with rusty streaks where water ran.
          if (this.get(x, 5, z) === AIR) this.set(x, 4, z, noise(x / 3, 0, z / 3, 4) > 0.56 ? RUST : noise(x / 4, 1, z / 4, 5) > 0.5 ? TRAV : ROCK);
          continue;
        }
        const y = 10 - k;
        const near = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]].map(([a, b]) => tier(x + a, z + b));
        const straight = near.slice(0, 4);
        const lip = near.some((n) => n !== k && n !== k - 1);
        for (let i = 4; i <= y; i++) this.set(x, i, z, TRAV);
        for (let i = y + 1; i < 12; i++) if (this.get(x, i, z) === ROCK && near.every((n) => n >= 0)) this.set(x, i, z, AIR);
        if (lip) {
          const angle = Math.atan2(z - cz, x - cx);
          if (straight.includes(k + 1) && Math.sin(angle * 4 + k * 2.1) > 0.88) this.spills.add(z * W + x);
          continue;
        }
        const deep = k === 0 && Math.hypot(x - cx, z - cz) < 2.6 ? 3 : 1;
        for (let i = 0; i < deep; i++) this.set(x, y - i, z, WATER);
        this.set(x, y - deep, z, k ? TRAV : SINTER);
      }
    // Water is cooler by the outer lip, so every pool has a ring there: green, yellow, then rust.
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++) {
        const k = tier(x, z);
        const y = 10 - k;
        if (k < 0 || this.get(x, y, z) !== WATER) continue;
        if (![[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => this.get(x + a, y, z + b) !== WATER && this.get(x + a, y + 1, z + b) === AIR)) continue;
        let floor = y;
        while (this.get(x, floor, z) === WATER) floor--;
        this.set(x, floor, z, [ALGAE, OCHRE, RUST, RUST, RUST][k]);
      }
    // Walls near the water are coated, and a few columns hang from the roof.
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++)
        for (let y = 4; y < 22; y++) {
          if (this.get(x, y, z) !== ROCK || ![[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]].some(([a, b, c]) => this.get(x + a, y + b, z + c) === AIR)) continue;
          if (noise(x / 4, y / 7, z / 4, 9) > 0.2 + y * 0.034) this.set(x, y, z, TRAV);
          if (this.get(x, y - 1, z) === AIR && y > 14 && rnd(x, 5, z) > 0.94 && z < 32 && Math.hypot(x - cx, z - cz) > 7) for (let i = 1; i < 2 + rnd(x, 6, z) * 4; i++) this.set(x, y - i, z, TRAV);
        }
  }
  snow(cx, cz) {
    for (let x = 1; x < W - 1; x++)
      for (let z = 1; z < L - 1; z++)
        for (let y = 13; y < H; y++) {
          if (this.get(x, y, z) !== ROCK) continue;
          const far = Math.hypot(x - cx, z - cz);
          const ledge = this.get(x, y + 1, z) === AIR && far < 9;
          const face = y > 19 && far < 8 && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => this.get(x + a, y, z + b) === AIR) && rnd(x, y, z) > 0.96 - (y - 19) * 0.055;
          if (ledge || face) this.set(x, y, z, SNOW);
        }
    // Snow that slid in through a crack at the front, where it stays cold.
    for (let x = 36; x < 50; x++)
      for (let z = 30; z < 46; z++) {
        const pile = 3.2 - Math.hypot(x - 44, z - 38) * 0.62 + noise(x / 2, 0, z / 2, 3);
        for (let i = 0; i < pile; i++) if (this.get(x, 5 + i, z) === AIR) this.set(x, 5 + i, z, SNOW);
      }
  }
  plant() {
    const wet = (x, y, z) => [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => this.get(x + a, y, z + b) === WATER);
    for (let x = 4; x < W - 4; x++)
      for (let z = 4; z < L - 4; z++) {
        const y = this.top(x, z);
        const ground = this.get(x, y, z);
        const k = this.tiers[z * W + x];
        const n = rnd(x, 31, z);
        if (ground === WATER) {
          if (k < 4 && n > (k ? 0.955 : 0.9)) this.things.push(['snowmelt_lily', x, y, z]);
        } else if (this.get(x, y + 1, z) === AIR && y < 13 && !this.spills.has(z * W + x)) {
          if (k > 0 && wet(x, y, z) && noise(x / 3, 2, z / 3, 6) > 0.58 && n > 0.35) this.things.push(['whistling_horsetail', x, y, z]);
          else if ((ground === RUST && n > 0.86) || (ground === TRAV && n > (k > 0 ? 0.88 : 0.97))) this.things.push(['embercup', x, y, z]);
        }
      }
  }
  light() {
    const queue = [];
    const seed = (field, x, y, z, v) => {
      if (field[this.id(x, y, z)] < v) (field[this.id(x, y, z)] = v), queue.push([x, y, z]);
    };
    const flood = (field) => {
      for (let i = 0; i < queue.length; i++) {
        const [x, y, z] = queue[i];
        const v = field[this.id(x, y, z)] - (this.get(x, y, z) === WATER ? 2 : 1);
        for (const [a, b, c] of [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]])
          if (y + b >= 0 && y + b < H && this.open(x + a, y + b, z + c)) seed(field, x + a, y + b, z + c, v);
      }
      queue.length = 0;
    };
    for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) for (let y = H - 1; y > 0 && this.get(x, y, z) === AIR; y--) seed(this.sky, x, y, z, 15);
    flood(this.sky);
    for (const [name, x, y, z] of this.things) if (name !== 'whistling_horsetail') seed(this.glow, x, y + 1, z, name === 'embercup' ? 13 : 8);
    flood(this.glow);
  }
  /** The colour of the light around a point, from the open blocks that touch it. */
  shine(blocks) {
    let [s, g, n] = [0, 0, 0];
    for (const [x, y, z] of blocks)
      if (this.open(x, y, z)) {
        const i = y >= H ? -1 : this.id(x, y, z);
        s += i < 0 ? 15 : this.sky[i];
        g += i < 0 ? 0 : this.glow[i];
        n++;
      }
    if (!n) return [0.1, 0.1, 0.12];
    const curve = (v) => (v / 15 / (4 - (3 * v) / 15)) ** 0.55;
    const [a, b] = [curve(s / n), curve(g / n)];
    return [0.23 + a * 0.68 + b * 0.92, 0.23 + a * 0.8 + b * 0.82, 0.27 + a * 0.94 + b * 0.65].map((v) => Math.min(1.12, v));
  }
}

const FACES = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const SHADES = [1, 0.55, 0.68, 0.68, 0.85, 0.85];
const uvOf = (name, x = 0, y = 0, w = 16, h = 16) => {
  const e = 0.02;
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

function build(cave) {
  const solid = [];
  const water = [];
  for (let y = 0; y < H; y++)
    for (let z = 0; z < L; z++)
      for (let x = 0; x < W; x++) {
        const what = cave.get(x, y, z);
        if (what === AIR) continue;
        const p = [x, y, z];
        const spill = cave.spills.has(z * W + x) && what === TRAV && cave.get(x, y + 1, z) === AIR && y < 11;
        FACES.forEach((n, side) => {
          const q = p.map((v, i) => v + n[i]);
          const next = cave.get(...q);
          if (what === WATER) {
            if (side === 0 && next === AIR) {
              let floor = y;
              while (cave.get(x, floor, z) === WATER) floor--;
              const film = { [SINTER]: 'azure_film', [ALGAE]: 'algae_film', [OCHRE]: 'ochre_film', [RUST]: 'rust_film' }[cave.get(x, floor, z)];
              const c = cave.shine([q]).map((v) => 0.32 + v * 0.8);
              for (const [name, lift, hue] of [['blank', 0, film ? [0.45, 0.86, 0.86, 0.16] : [0.2, 0.8, 0.84, 0.5]], ...(film ? [[film, 0.3, [1, 1, 1, 1]]] : [])])
                push(water, sideOf(p.map((v) => v * 16), [x * 16 + 16, y * 16 + 14 + lift, z * 16 + 16], 0), n, uvOf(name), [...hue.slice(0, 3).map((v, i) => v * c[i]), hue[3]]);
            }
            return;
          }
          if (!cave.open(...q)) return;
          const corners = sideOf(p.map((v) => v * 16), p.map((v) => v * 16 + 16), side);
          const axes = [0, 1, 2].filter((i) => !n[i]);
          const under = next === WATER ? [1.12, 1.14, 1.14] : [1, 1, 1];
          const tints = corners.map((c) => {
            const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (c[i] > p[i] * 16 ? 1 : -1) : v)));
            const d = q.map((v, j) => a[j] + b[j] - v);
            const shut = [a, b, d].filter((o) => !cave.open(...o)).length;
            const lit = cave.shine([q, a, b, d]);
            return [...lit.map((v, i) => v * under[i] * SHADES[side] * (1 - shut * 0.16)), 1];
          });
          push(solid, corners, n, uvOf(LOOKS[what][side === 0 ? 0 : 1]), tints);
          if (side < 2) return;
          // A lip over the pool below, with drips under it, and water where it runs over.
          const lip = what === TRAV && y < 11 && y > 4 && cave.tiers[z * W + x] >= 0 && cave.get(x, y + 1, z) === AIR && next === AIR;
          if (!lip) return;
          const c = cave.shine([q]).map((v) => v * SHADES[side]);
          const [lo, hi] = [p.map((v) => v * 16), p.map((v) => v * 16 + 16)];
          const [axis, out] = SIDES[side];
          const [from, to] = [[...lo], [...hi]];
          from[1] = hi[1] - 2;
          if (out) (from[axis] = hi[axis]), (to[axis] = hi[axis] + 1.2);
          else (to[axis] = lo[axis]), (from[axis] = lo[axis] - 1.2);
          for (const s of [0, 1, side]) push(solid, sideOf(from, to, s), FACES[s], uvOf('travertine', 0, 0, 16, s < 2 ? (axis === 2 ? 1 : 16) : 2), [...c.map((v) => (v * [1.15, 0.7, 1.05][s === side ? 2 : s])), 1]);
          const hang = sideOf(lo, hi, side).map((v) => v.map((w, i) => (i === axis ? w + (out ? 0.5 : -0.5) : w)));
          push(solid, hang, n, uvOf('travertine_drips'), [...c, 1]);
          if (spill) {
            const sheet = sideOf(lo, hi, side).map((v) => v.map((w, i) => (i === axis ? w + (out ? 1.6 : -1.6) : i === 1 && w < hi[1] ? w - 2 : w + (i === 1 ? 0.8 : 0))));
            push(water, sheet, n, uvOf('fall'), [...cave.shine([q]).map((v, i) => [0.55, 0.95, 1][i] * (0.3 + v * 0.7)), 0.5]);
          }
        });
        if (spill) push(water, sideOf([x * 16 - 1.6, 0, z * 16 - 1.6], [x * 16 + 17.6, y * 16 + 16.8, z * 16 + 17.6], 0), FACES[0], uvOf('blank'), [...cave.shine([[x, y + 1, z]]).map((v, i) => [0.5, 0.9, 0.95][i] * (0.3 + v * 0.7)), 0.35]);
      }
  for (const [name, x, y, z] of cave.things) thing(solid, name, [x * 16, (y + 1) * 16 - (name === 'snowmelt_lily' ? 1.4 : 0), z * 16], cave.shine([[x, y + 1, z]]), rnd(x, 8, z) * 360);
  return { solid, water };
}
/** Puts a block model down, turned around the middle of its block. */
function thing(out, name, at, light, yaw) {
  const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
  const spin = M.bone([at[0] + 8, at[1], at[2] + 8], [0, yaw, 0], [1, 1, 1]);
  const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
  for (const { from, to, rotation, faces, light_emission: glow } of DATA.plants[name]) {
    const o = rotation?.origin ?? [0, 0, 0];
    const own = M.bone([o[0] - 8, o[1], o[2] - 8], rotation ? [rotation.x, rotation.y, rotation.z] : [0, 0, 0], [1, 1, 1]);
    MC.forEach((key, side) => {
      const f = faces[key];
      if (!f) return;
      const corners = sideOf(from, to, side).map((p) => go(spin, go(own, p.map((v, i) => v - o[i]))));
      const [u0, v0, u1, v1] = f.uv;
      const uv = uvOf(name, Math.min(u0, u1), v0, Math.abs(u1 - u0), v1 - v0);
      const c = glow ? [1.08, 1.05, 1] : light.map((v) => Math.min(1.15, v * [1.12, 0.75, 0.9, 0.9, 1.02, 1.02][side]));
      push(out, corners, FACES[side], uv, [...c, 1]);
    });
  }
}
