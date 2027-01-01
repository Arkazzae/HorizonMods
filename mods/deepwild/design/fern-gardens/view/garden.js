// A garden from the generator as triangles, with the light of its plants baked in.
const LIGHTS = `#version 300 es
precision highp float; precision highp int;
in vec3 N, W, G; centroid in vec2 T; in vec4 C; in float D, B; out vec4 o;
uniform sampler2D base; uniform int kind; uniform float time; uniform vec3 ambient, fog, mark, lamp, core; uniform vec2 far;
const float ROWS = float(/*ROWS*/1);
float h(vec2 q){ return fract(sin(dot(q, vec2(12.9898,78.233)))*43758.5453); }
void main(){
  if(kind==3){ vec4 c = texture(base, T)*C; if(c.a<.004) discard; o = vec4(c.rgb*c.a, 0.); return; }
  // C is the tint with its shade, G how much cool light, warm light and light of its own a face has.
  vec3 l = ambient + G.x*lamp + G.y*core;
  vec4 c;
  if(kind==2){
    vec2 t = T;
    if(abs(N.y)<.5 || C.a>.9){ float row = floor(t.y*ROWS); t.y = (row + fract(t.y*ROWS - floor(time*14.)/32.))/ROWS; }
    c = texture(base, t);
    vec2 q = floor(W.xz);
    float s = step(.965, h(q + floor(time*1.5 + h(q)*6.))) * step(.5, N.y);
    o = vec4(c.rgb*C.rgb*l*(1.+s*.8), 1.)*C.a;
    c = vec4(o.rgb/C.a, C.a);
  } else {
    c = texture(base, T);
    if(c.a<.1 || (C.a>.9 && B>0.)) discard;
    c.rgb *= C.rgb*max(l, vec3(G.z));
    c.a = 1.;
  }
  c.rgb = c.rgb*(1.+.18*c.rgb)/(1.+.42*c.rgb*c.rgb);
  float f = clamp((D-far.x)/(far.y-far.x),0.,1.);
  c.rgb = mix(c.rgb, fog, f*f*.94);
  o = vec4(c.rgb*c.a, c.a);
}`;
const CELL = 192;
const COLS = 10;
const NAMES = [...Object.keys(DATA.tiles), 'blank', 'puff'];
const ROWS = Math.ceil(NAMES.length / COLS);
const TILE = Object.fromEntries(NAMES.map((n, i) => [n, [i % COLS, Math.floor(i / COLS)]]));
async function paint(stage) {
  const sheet = Object.assign(document.createElement('canvas'), { width: COLS * CELL, height: ROWS * CELL });
  const pen = sheet.getContext('2d');
  pen.imageSmoothingEnabled = false;
  await Promise.all(Object.entries(DATA.tiles).map(async ([name, url]) => {
    const img = new Image();
    img.src = url;
    await img.decode();
    const [c, r] = TILE[name];
    pen.drawImage(img, 0, 0, img.width, img.width, c * CELL, r * CELL, CELL, CELL);
  }));
  const at = (name) => TILE[name].map((n) => n * CELL);
  pen.fillStyle = '#fff';
  pen.fillRect(...at('blank'), CELL, CELL);
  const [x, y] = at('puff');
  for (let u = 0; u < 16; u++) for (let v = 0; v < 16; v++) {
    pen.fillStyle = `rgba(255,255,255,${Math.max(0, 1 - Math.hypot(u - 7.5, v - 7.5) / 8) ** 1.5})`;
    pen.fillRect(x + u * 12, y + v * 12, 12, 12);
  }
  return stage.texture(sheet.toDataURL());
}

const rnd = (x, y = 0, z = 0) => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const hex = (c) => [16, 8, 0].map((s) => ((parseInt(c, 16) >> s) & 255) / 255);
const GREEN = hex('7fa04a').map((v) => v * 1.12);
const PAD = hex('208030').map((v) => v * 1.9);
const MANGROVE = hex('92c648');
const RIVER = [0.2, 0.74, 0.7];

/* What a block of the generator looks like. */
const CUBES = {
  Stone: 'stone', Tuff: 'tuff', Cobble: 'mossy_cobblestone', Moss: 'moss_block', Mud: 'mud', Clay: 'clay',
  Leaves: 'azalea_leaves', Flowering: 'flowering_azalea_leaves', Blooming: 'blooming_azalea_leaves',
  FernLog: 'tree_fern_log', FernLeaves: 'tree_fern_leaves', Mangrove: 'mangrove_leaves',
  DarkWood: 'dark_oak_log', OakWood: 'oak_log', DarkLog: 'dark_oak_log', OakLog: 'oak_log',
};
const THINGS = {
  Fern: () => ['fern', 0], Grass: () => ['short_grass', 0], Carpet: () => ['moss_carpet', 0], Azalea: () => ['flowering_azalea', 0],
  LilyPad: (r) => ['lily_pad', r * 4], Glowcaps: (r, s) => ['glowcaps_' + (1 + Math.floor(s * 3)), r * 4], Lamp: (r, s) => ['lamp_plant_' + (1 + Math.floor(s * 2)), r * 4],
  CaveVine: (r, s, { tip, lit }) => ['cave_vines' + (tip ? '' : '_plant') + (lit ? '_lit' : ''), 0],
  GlowVine: (r, s, { tip }) => ['glowing_vines_' + (tip ? 'tip' : 1 + Math.floor(s * 2)), r * 4],
  Strand: (r, s, { tip }) => ['willow_fronds_' + (tip ? 'tip_' : '') + (1 + Math.floor(s * 2)), r * 4],
  WillowLeaves: (r) => ['willow_leaves', r * 4],
  RiverFern: (r, s, { part, turn }) => ['river_fern_' + part, turn],
  FernTip: (r) => ['tree_fern_fronds', r * 4],
  // A plant of the game, for the shelf with the textures.
  Game: (r, s, { model }) => [model, 0],
  Fiddleheads: (r, s, { turn }) => ['fiddleheads', turn],
  RockFern: (r, s, { wall }) => ['rock_fern', wall],
};
/** Cool and warm light of a block, from 0 to 15. */
const SHINES = { Glowcaps: [8, 0], GlowVine: [8, 0], Lamp: [0, 10], CaveVineLit: [0, 14] };
const SOLID = new Set(['Stone', 'Tuff', 'Cobble', 'Moss', 'Mud', 'Clay', 'DarkWood', 'OakWood', 'DarkLog', 'OakLog', 'FernLog']);
const WATER = new Set(['Water', 'Falling', 'Cascade']);
const NONE = 255;
/** `RiverFern { part: "tall_top", turn: 2 }` as a name and its properties. */
const parsed = (text) => {
  const [name, rest] = text.split(' { ');
  const props = Object.fromEntries((rest ?? '').replace(' }', '').split(', ').filter(Boolean).map((p) => { const [k, v] = p.split(': '); return [k, JSON.parse(v)]; }));
  return { name, props, solid: SOLID.has(name), water: WATER.has(name), cube: CUBES[name], shines: SHINES[name + (props.lit ? 'Lit' : '')] };
};

class Garden {
  constructor({ from, size, names, plan }, cells) {
    const [W, H, L] = size;
    Object.assign(this, { from, W, H, L, cells, plan, kinds: names.map(parsed) });
    this.cool = new Uint8Array(W * H * L);
    this.warm = new Uint8Array(W * H * L);
    for (const [i, field] of [this.cool, this.warm].entries()) {
      const queue = [];
      cells.forEach((c, id) => { const v = this.kinds[c]?.shines?.[i]; if (v) (field[id] = v), queue.push(id); });
      for (let q = 0; q < queue.length; q++) {
        const id = queue[q];
        const v = field[id] - 1;
        const [x, y, z] = [id % W, Math.floor(id / W / L), Math.floor(id / W) % L];
        for (const [next, ok] of [[id - 1, x > 0], [id + 1, x < W - 1], [id - W, z > 0], [id + W, z < L - 1], [id - W * L, y > 0], [id + W * L, y < H - 1]])
          if (ok && field[next] < v && cells[next] !== NONE && !this.kinds[cells[next]].solid) (field[next] = v), queue.push(next);
      }
    }
  }
  static async open(packed) {
    const raw = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0));
    const all = new Uint8Array(await new Response(new Blob([raw]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
    const end = all.indexOf(10);
    return new Garden(JSON.parse(new TextDecoder().decode(all.subarray(0, end))), all.subarray(end + 1));
  }
  /** Like the ids of the generator, in its own coordinates. */
  kind(x, y, z) {
    [x, y, z] = [x - this.from[0], y - this.from[1], z - this.from[2]];
    if (x < 0 || y < 0 || z < 0 || x >= this.W || y >= this.H || z >= this.L) return null;
    return this.kinds[this.cells[(y * this.L + z) * this.W + x]] ?? null;
  }
}

const drawnAs = (tile, old) => (old && TILE['old_' + tile] ? 'old_' + tile : tile);

/** Faces go into one long buffer. */
class Faces {
  constructor() { this.data = new Float32Array(1 << 20); this.n = 0; }
  add(corners, normal, [u0, v0, u1, v1], tile, tint, light) {
    if (this.n + 64 > this.data.length) { const more = new Float32Array(this.data.length * 2); more.set(this.data); this.data = more; }
    const [c, r] = TILE[tile];
    const e = 0.02;
    const [a, b] = [Math.sign(u1 - u0) * e, Math.sign(v1 - v0) * e];
    const u = [(c + (u0 + a) / 16) / COLS, (c + (u1 - a) / 16) / COLS];
    const v = [(r + (v0 + b) / 16) / ROWS, (r + (v1 - b) / 16) / ROWS];
    corners.forEach((p, k) => {
      const t = tint.length === 4 && Array.isArray(tint[0]) ? tint[k] : tint;
      const l = Array.isArray(light[0]) ? light[k] : light;
      this.data.set([p[0], p[1], p[2], normal[0], normal[1], normal[2], u[k === 1 || k === 2 ? 1 : 0], v[k > 1 ? 1 : 0], t[0], t[1], t[2], t[3], 0, l[0], l[1], l[2]], this.n);
      this.n += 16;
    });
  }
  done() { return this.data.subarray(0, this.n); }
}
/** The corners of a side of a box as somebody in front of it sees them: top left, top right, bottom right, bottom left. */
const FACE = {
  up: [[0, 1, 0], ([a, , b], [x, y, z]) => [[a, y, b], [x, y, b], [x, y, z], [a, y, z]], 1],
  down: [[0, -1, 0], ([a, y, b], [x, , z]) => [[a, y, z], [x, y, z], [x, y, b], [a, y, b]], 0.56],
  south: [[0, 0, 1], ([a, b], [x, y, z]) => [[a, y, z], [x, y, z], [x, b, z], [a, b, z]], 0.84],
  north: [[0, 0, -1], ([a, b, z], [x, y]) => [[x, y, z], [a, y, z], [a, b, z], [x, b, z]], 0.84],
  east: [[1, 0, 0], ([, b, c], [x, y, z]) => [[x, y, z], [x, y, c], [x, b, c], [x, b, z]], 0.7],
  west: [[-1, 0, 0], ([x, b, c], [, y, z]) => [[x, y, c], [x, y, z], [x, b, z], [x, b, c]], 0.7],
};
const SIDES_OF = Object.entries(FACE);

/** `cut`: everything from this height on is left out. `old`: with the textures as they were. */
function build(garden, { cut = 1e9, old = false } = {}) {
  const [solid, water] = [new Faces(), new Faces()];
  const { W, H, L, from, cells, kinds, cool, warm } = garden;
  const top = Math.min(H, cut - from[1]);
  const inside = (x, y, z) => x >= 0 && y >= 0 && z >= 0 && x < W && y < H && z < L;
  const open = (x, y, z) => { if (!inside(x, y, z)) return false; if (y >= top) return true; const c = cells[(y * L + z) * W + x]; return c !== NONE && !kinds[c].solid; };
  const glow = (v) => (v / 15) ** 1.45;
  const shine = (list) => {
    let [a, b, n] = [0, 0, 0];
    for (const [x, y, z] of list) if (open(x, y, z)) { const i = (Math.min(y, H - 1) * L + z) * W + x; a += cool[i]; b += warm[i]; n++; }
    return n ? [glow(a / n), glow(b / n), 0] : [0, 0, 0];
  };
  for (let y = 0; y < top; y++) for (let z = 0; z < L; z++) for (let x = 0; x < W; x++) {
    const c = cells[(y * L + z) * W + x];
    if (c === NONE) continue;
    const kind = kinds[c];
    if (kind.name === 'Air') continue;
    const at = [x + from[0], y + from[1], z + from[2]].map((v) => v * 16);
    const box = [at, at.map((v) => v + 16)];
    const [r, s] = [rnd(x, y, z), rnd(z, x, y)];
    if (kind.water) {
      const above = y + 1 < top ? kinds[cells[((y + 1) * L + z) * W + x]] : null;
      const light = shine([[x, y + 1, z], [x, y, z], [x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]);
      const high = above?.water ? 16 : kind.name === 'Cascade' ? 13 : 14.2;
      const to = [at[0] + 16, at[1] + high, at[2] + 16];
      for (const [side, [n, corners, shade]] of SIDES_OF) {
        const q = [x + n[0], y + n[1], z + n[2]];
        if (side === 'down' || !open(...q)) continue;
        const next = q[1] < top ? kinds[cells[(q[1] * L + q[2]) * W + q[0]]] : null;
        if (next?.water || (side === 'up' && above?.water)) continue;
        const falls = kind.name !== 'Water' || n[1] === 0;
        water.add(corners(at, to), n, [0, 0, 16, side === 'up' ? 16 : high], falls ? 'water_flow' : 'water_still', [...RIVER.map((v) => v * (falls ? 1.5 : 1) * (0.8 + shade * 0.2)), falls ? 0.94 : 0.72], light);
      }
      continue;
    }
    if (kind.cube) {
      const leaves = !kind.solid;
      for (const [side, [n, corners, shade]] of SIDES_OF) {
        const q = [x + n[0], y + n[1], z + n[2]];
        // The rock that a cut goes through.
        if (side === 'up' && y === top - 1 && !leaves) { solid.add(corners(...box), n, [0, 0, 16, 16], 'blank', [0.07, 0.085, 0.08, 1], [0, 0, 1]); continue; }
        if (!open(...q)) continue;
        const points = corners(...box);
        const axes = [0, 1, 2].filter((i) => !n[i]);
        const [tints, lights] = [[], []];
        for (const p of points) {
          const [a, b] = axes.map((i) => q.map((v, j) => (j === i ? v + (p[i] > at[i] ? 1 : -1) : v)));
          const d = q.map((v, j) => a[j] + b[j] - v);
          const shut = leaves ? 0 : [a, b, d].filter((o) => !open(...o)).length;
          const k = shade * (1 - shut * 0.17);
          tints.push([k, k, k, leaves ? 0.5 : 1]);
          lights.push(shine([q, a, b, d]));
        }
        const log = /Log$/.test(kind.name) && n[1];
        const tile = kind.name === 'Blooming' && s > 0.5 ? 'blooming_azalea_leaves_2' : kind.cube + (log ? '_top' : '');
        if (kind.name === 'Mangrove') tints.forEach((t) => MANGROVE.forEach((v, i) => (t[i] *= v)));
        solid.add(points, n, [0, 0, 16, 16], drawnAs(tile, old || kind.props.old), tints, lights);
      }
      continue;
    }
    const [name, turn] = THINGS[kind.name](r, s, kind.props);
    const wall = kind.name === 'RockFern';
    const light = shine(wall ? [[x, y, z], [x, y - 1, z]] : [[x, y, z], [x, y + 1, z]]);
    thing(solid, name, at, Math.floor(turn) % 4, light, old || kind.props.old);
  }
  return { solid: solid.done(), water: water.done() };
}
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
/** Puts a model down, with quarter turns around the middle of its block. */
function thing(out, name, at, turn, light, old) {
  const spin = ([x, y, z]) => { for (let i = 0; i < turn; i++) [x, z] = [16 - z, x]; return [x + at[0], y + at[1], z + at[2]]; };
  const tone = name === 'lily_pad' ? PAD : GREEN;
  for (const { from, to, turn: r, up, faces } of DATA.models[name]) {
    const own = r && M.bone([0, 0, 0], r.by, [1, 1, 1]);
    for (const [side, f] of Object.entries(faces)) {
      const [n, corners, shade] = FACE[side];
      const points = corners(from, to).map((p) => {
        if (!r) return spin(p);
        let q = p.map((v, i) => v - r.at[i]);
        if (r.wide) q = q.map((v, i) => (r.by[i] ? v : v * r.wide));
        return spin(go(own, q).map((v, i) => v + r.at[i]));
      });
      const k = up ? 1 : 0.35 + 0.65 * shade;
      const tint = f.tint ? tone.map((v) => v * k) : [k, k, k];
      const bright = f.glow ? 0.5 + (0.62 * f.glow) / 15 : name.includes('vines') && name.includes('lit') ? 0.8 : 0;
      out.add(points, n, f.uv, drawnAs(f.tile, old), [...tint, 0.5], [light[0], light[1], bright]);
    }
  }
}
