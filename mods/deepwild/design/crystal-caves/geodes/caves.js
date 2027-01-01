// The caves of the preview as triangles, with the light that the game would give them. Blocks come from the generators.
const rnd = (x, y = 0, z = 0, w = 0) => {
  let h = (Math.imul((x | 0) + w * 977, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const ease = (t) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
const SIX = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const MC = ['up', 'down', 'east', 'west', 'south', 'north'];
const SHADES = [1, 0.55, 0.7, 0.7, 0.84, 0.84];
const LAYERS = Object.fromEntries(Object.keys(DATA.tiles).map((n, i) => [n, i]));
const [OPEN, WET, CUBE, CLEAR, SMALL] = [0, 1, 2, 3, 4];
// The parts of a tall crystal stand on each other and must not be turned.
const TALL = ['Base', 'Middle', 'Frustum', 'Tip'];

/** What a name from a generator looks like. `hue` is the colour of the cave, for blocks that leave it out. */
function lookOf(name, hue) {
  const [, kind, inner = ''] = name.match(/^(\w+)(?:\((.*)\))?$/);
  const a = inner.split(', ');
  const low = (s) => s.toLowerCase();
  const all = (t) => [t, t, t];
  const PLAIN = { Stone: 'stone', Cobble: 'cobblestone', Tuff: 'tuff', Basalt: 'smooth_basalt', Calcite: 'calcite', Gravel: 'gravel', Diamond: 'diamond_ore', Gold: 'raw_gold_block', Prism: 'rose_crystal_flash' };
  if (kind === 'Air') return { kind: OPEN };
  if (kind === 'Water') return { kind: WET };
  if (PLAIN[kind]) return { kind: CUBE, tiles: all(PLAIN[kind]), light: kind === 'Prism' ? 10 : 0 };
  if (kind === 'Barrel') return { kind: CUBE, tiles: ['barrel_top', 'barrel_side', 'barrel_bottom'] };
  if (kind === 'Bone') return { kind: CUBE, tiles: ['bone_block_top', 'bone_block_side', 'bone_block_top'], axis: 'XYZ'.indexOf(a[0]) };
  if (kind === 'Log') { const t = low(a[0]); return { kind: CUBE, tiles: [`${t}_log_top`, `${t}_log`, `${t}_log_top`], axis: 'XYZ'.indexOf(a[1]), rare: { [`${t}_log`]: [`${t}_log_split`, 6] } }; }
  if (kind === 'Dark') return { kind: CUBE, tiles: ['geode_dark_across', 'geode_dark', 'geode_dark_across'], axis: 'XYZ'.indexOf(a[0]), part: 'dark', dark: true, rare: { geode_dark: ['geode_dark_fault', 9] } };
  if (kind === 'Shade') return { kind: SMALL, model: `dark_${low(a[0])}`, way: +a[1], light: 0, tall: TALL.includes(a[0]), dark: true };
  const growth = { Small: 1, LitSmall: 1 }[kind];
  if (a.length === 3 && !growth) {
    const [part, axis] = [low(a[0]), 'XYZ'.indexOf(a[1])];
    if (part === 'milk') return { kind: CUBE, tiles: all('geode_milk'), axis, part, light: 3 };
    const t = `geode_${hue}_${part}`;
    return { kind: CLEAR, tiles: [`${t}_across`, t, `${t}_across`], axis, part, group: 'geode', light: a[2] === 'true' ? 12 : 5, rare: { [t]: [`${t}_fault`, 9] } };
  }
  if (growth) {
    if (/true|false/.test(a[2])) return { kind: SMALL, model: `${hue}_${low(a[0])}`, way: +a[1], light: a[2] === 'true' ? 9 : 0, tall: TALL.includes(a[0]) };
    return { kind: SMALL, model: `old_${low(a[1])}_${low(a[0])}`, way: +a[2], light: kind === 'LitSmall' ? (a[0] === 'Bud' ? 5 : 10) : 0 };
  }
  const t = low(a[0]) + '_crystal';
  return { kind: CLEAR, tiles: all(t), group: t, light: kind === 'Lit' ? 10 : 0, rare: { [t]: [t + '_flash', 12] } };
}

class Cave {
  static async load(text) {
    const bytes = Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
    const raw = new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
    const end = raw.indexOf(10);
    return new Cave(JSON.parse(new TextDecoder().decode(raw.subarray(0, end))), raw.subarray(end + 1));
  }
  constructor(head, cells) {
    Object.assign(this, { head, cells, hue: head.hue?.toLowerCase() });
    [this.w, this.h, this.l] = head.size;
    this.looks = head.names.map((n) => lookOf(n, this.hue));
    this.looks[255] = { kind: CUBE, tiles: ['stone', 'stone', 'stone'], outside: true };
    this.kinds = new Uint8Array(256).fill(CUBE);
    this.looks.forEach((l, i) => (this.kinds[i] = l.kind));
    this.shine();
    this.pale();
  }
  id(x, y, z) { return (y * this.l + z) * this.w + x; }
  inside(x, y, z) { return x >= 0 && y >= 0 && z >= 0 && x < this.w && y < this.h && z < this.l; }
  at(x, y, z) { return this.inside(x, y, z) ? this.cells[this.id(x, y, z)] : 255; }
  kind(x, y, z) { return this.kinds[this.at(x, y, z)]; }
  solid(x, y, z) { const k = this.kind(Math.floor(x), Math.floor(y), Math.floor(z)); return k === CUBE || k === CLEAR; }
  /** Light spreads through everything but solid blocks, and gets weaker by one with every block. */
  shine() {
    const { w, h, l, cells, looks } = this;
    const level = (this.level = new Uint8Array(cells.length));
    const rows = Array.from({ length: 16 }, () => []);
    cells.forEach((v, i) => { const s = looks[v]?.light; if (s) { level[i] = s; rows[s].push(i); } });
    for (let v = 15; v > 1; v--) for (const i of rows[v]) {
      if (level[i] !== v) continue;
      const x = i % w, z = Math.floor(i / w) % l, y = Math.floor(i / w / l);
      for (const [a, b, c] of SIX) {
        if (!this.inside(x + a, y + b, z + c)) continue;
        const j = this.id(x + a, y + b, z + c);
        if (this.kinds[cells[j]] === CUBE || level[j] >= v - 1) continue;
        level[j] = v - 1;
        rows[v - 1].push(j);
      }
    }
  }
  /** How far it is through the air to black crystal, up to 24 blocks. Rock is in the way. */
  pale() {
    const { w, l, cells, looks } = this;
    this.blocks = new Uint8Array(cells.length).fill(25);
    const queue = [];
    cells.forEach((v, i) => { if (looks[v]?.dark) { this.blocks[i] = 0; queue.push(i); } });
    for (const i of queue) {
      if (this.blocks[i] === 24) break;
      const x = i % w, z = Math.floor(i / w) % l, y = Math.floor(i / w / l);
      for (const [a, b, c] of SIX) {
        if (!this.inside(x + a, y + b, z + c)) continue;
        const j = this.id(x + a, y + b, z + c);
        if (this.blocks[j] < 25 || this.kinds[cells[j]] === CUBE) continue;
        this.blocks[j] = this.blocks[i] + 1;
        queue.push(j);
      }
    }
  }
  away(x, y, z) { return this.inside(x, y, z) ? this.blocks[this.id(x, y, z)] : 25; }
  /** The brightness of the game for a level of light. */
  bright(x, y, z) { const v = this.inside(x, y, z) ? this.level[this.id(x, y, z)] / 15 : 0; return v / (4 - 3 * v); }
  /** The place and the direction with the best view: far, with crystals and light in it, and nothing right in front. */
  vista(spots, pitches, far) {
    let [best, top] = [null, -1e9];
    for (const [x, y, z] of spots) for (let n = 0; n < 16; n++) for (const pitch of pitches) {
      const yaw = (n * Math.PI) / 8;
      let score = 0;
      for (let a = -4; a <= 4; a++) for (let b = -2; b <= 2; b++) {
        const [u, v] = [yaw + a * 0.16, pitch + b * 0.17];
        const d = [Math.sin(u) * Math.cos(v), Math.sin(v), Math.cos(u) * Math.cos(v)];
        let s = 1;
        while (s < far && !this.solid(x + d[0] * s, y + 1.6 + d[1] * s, z + d[2] * s)) s++;
        const at = (t) => [x + d[0] * t, y + 1.6 + d[1] * t, z + d[2] * t].map(Math.floor);
        const look = this.looks[this.at(...at(s))];
        score += s / far + (look?.part && s > 6 ? 0.45 : 0) + this.bright(...at(s - 1)) * 1.6 - (s < 6 ? 1.3 : 0);
      }
      if (score > top) [top, best] = [score, { at: [x, y, z], yaw, pitch }];
    }
    return best;
  }
}
// Light from crystals is nearly white, with a breath of their colour.
const WARM = { violet: [1.02, 0.97, 1.1], rose: [1.1, 0.99, 0.98], honey: [1.1, 1, 0.86], old: [1.08, 1, 0.98] };
const DIM = [0.215, 0.208, 0.235];
const lightOf = (cave, b) => WARM[cave.hue ?? 'old'].map((v, i) => DIM[i] + v * b * 2.1);

const sideOf = (from, to, side) => {
  const [normal, out, across, down] = SIDES[side];
  const [d0, d1] = down === 1 ? [to[1], from[1]] : [from[2], to[2]];
  return [[from[across], d0], [to[across], d0], [to[across], d1], [from[across], d1]].map(([a, d]) => { const p = [0, 0, 0]; [p[normal], p[across], p[down]] = [(out ? to : from)[normal], a, d]; return p; });
};
const faces = (c, n) => { const [u, v] = [1, 2].map((k) => c[k].map((q, i) => q - c[0][i])); return (u[1] * v[2] - u[2] * v[1]) * n[0] + (u[2] * v[0] - u[0] * v[2]) * n[1] + (u[0] * v[1] - u[1] * v[0]) * n[2] > 0; };
const UNIT = SIX.map((n, side) => { const c = sideOf([0, 0, 0], [1, 1, 1], side); return { c, order: faces(c, n) ? [0, 1, 2, 3] : [3, 2, 1, 0] }; });
const TURNED = [[0, 1], [0, 0], [1, 0], [1, 1]];
const FLAT = [[0, 0], [1, 0], [1, 1], [0, 1]];

/** Corners: place, picture, layer and light. */
const WIDE = 9;
class Bag {
  data = new Float32Array(1 << 18);
  n = 0;
  quad(corners, uv, layer, light) {
    if (this.n + 4 * WIDE > this.data.length) { const more = new Float32Array(this.data.length * 2); more.set(this.data); this.data = more; }
    for (let k = 0; k < 4; k++) { const t = Array.isArray(light[0]) ? light[k] : light; this.data.set([corners[k][0], corners[k][1], corners[k][2], uv[k][0], uv[k][1], layer, t[0], t[1], t[2]], this.n); this.n += WIDE; }
  }
  get full() { return this.data.subarray(0, this.n); }
}
const go = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
const TURNS = [[0, 0, 0], [180, 0, 0], [0, 0, -90], [0, 0, 90], [90, 0, 0], [-90, 0, 0]];
/** A small crystal around the middle of its block, turned to a side. Shades are baked in. */
function smallMesh(name, way, turn) {
  const bag = new Bag();
  const spin = M.mul(M.bone([0, 0, 0], TURNS[way], [1, 1, 1]), M.bone([0, 0, 0], [0, turn * 90, 0], [1, 1, 1]));
  for (const { from, to, rotation: r, faces: list } of DATA.models[name]) {
    const o = r?.origin ?? [8, 0, 8];
    const own = M.bone(o.map((v) => v - 8), r ? [r.x, r.y, r.z] : [0, 0, 0], [1, 1, 1]);
    const move = (p) => go(spin, go(own, p.map((v, i) => v - o[i])));
    MC.forEach((key, k) => {
      const f = list[key];
      if (!f) return;
      const c = sideOf(from, to, k).map(move);
      const [a, b] = [move(o), move(o.map((v, i) => v + SIX[k][i]))];
      const n = b.map((v, i) => v - a[i]);
      const order = faces(c, n) ? [0, 1, 2, 3] : [3, 2, 1, 0];
      const [u0, v0, u1, v1] = f.uv.map((v) => v / 16);
      const e = 0.002;
      const uv = [[u0 + e, v0 + e], [u1 - e, v0 + e], [u1 - e, v1 - e], [u0 + e, v1 - e]];
      const s = from[2] === to[2] ? 1 : 0.84 + 0.16 * n[1];
      bag.quad(order.map((i) => c[i].map((v) => v / 16)), order.map((i) => uv[i]), LAYERS[f.tile], [s, s, s]);
    });
  }
  return bag.full;
}

/** Everything of a cave in front of `cut` is left out. */
function triangles(cave, cut = Infinity) {
  const [solid, water] = [new Bag(), new Bag()];
  const clear = new Map();
  const small = new Map();
  const { w, h, l } = cave;
  const last = Math.min(l, cut);
  const lift = cut < Infinity ? 0.1 : 0;
  for (let y = 0; y < h; y++) for (let z = 0; z < last; z++) for (let x = 0; x < w; x++) {
    const v = cave.cells[cave.id(x, y, z)];
    const look = cave.looks[v];
    if (look.kind === OPEN || (v === 255 && z !== last - 1)) continue;
    if (look.kind === SMALL) {
      const turn = look.tall ? 0 : Math.floor(rnd(x, y, z + 5) * 4);
      const key = [look.model, look.way, turn].join();
      if (!small.has(key)) small.set(key, { model: look.model, way: look.way, turn, at: [] });
      const light = look.light > 7 ? [1.16, 1.14, 1.16] : lightOf(cave, cave.bright(x, y, z) + lift);
      // Off the grid a little, all parts of a column alike.
      const off = SIX[look.way].map((v, i) => (v ? 0.5 : 0.5 + (rnd(...[x, y, z].map((n, k) => (SIX[look.way][k] ? 7 : n)), i) - 0.5) * (look.model.startsWith('old') ? 0 : 0.26)));
      small.get(key).at.push(x + off[0], y + off[1], z + off[2], ...light);
      continue;
    }
    if (look.kind === WET) {
      if (cave.kind(x, y + 1, z) !== WET) water.quad([[x, y + 0.875, z + 1], [x + 1, y + 0.875, z + 1], [x + 1, y + 0.875, z], [x, y + 0.875, z]], FLAT, LAYERS.water_still, lightOf(cave, cave.bright(x, y + 1, z) + lift));
      continue;
    }
    const glass = look.kind === CLEAR;
    for (let side = 0; side < 6; side++) {
      const [a, b, c] = SIX[side];
      const [p, q, r] = [x + a, y + b, z + c];
      const sliced = side === 4 && z === last - 1 && cut < Infinity;
      if (!sliced) {
        const next = cave.at(p, q, r);
        const k = cave.kinds[next];
        if (next === 255 || k === CUBE) continue;
        if (k === CLEAR && glass && cave.looks[next].group === look.group) continue;
      }
      const { c: unit, order } = UNIT[side];
      const up = look.axis ?? 1;
      const end = side >> 1 === [1, 0, 2][up];
      let tile = look.tiles[end ? (side === 1 ? 2 : 0) : 1];
      const odd = look.rare?.[tile];
      if (odd && rnd(x, y * 3, z) * odd[1] < 1) tile = odd[0];
      // The grain runs along the crystal.
      const uv = !end && SIDES[side][2] === up ? TURNED : FLAT;
      const corners = unit.map((o) => [o[0] + x, o[1] + y, o[2] + z]);
      let light;
      if (sliced) {
        const s = look.outside ? 0.13 : glass ? 0.95 : 0.5;
        light = Array(4).fill([s, s * 0.98, s * 1.04]);
      } else if (look.light > 7) light = Array(4).fill([1.14, 1.12, 1.14].map((n) => n * (0.5 + 0.5 * SHADES[side])));
      else light = unit.map((o) => {
        // Soft light, and darker corners, as in the game.
        const ways = [0, 1, 2].filter((i) => !SIX[side][i]);
        const [s1, s2] = ways.map((i) => { const d = [p, q, r]; d[i] += o[i] ? 1 : -1; return d; });
        const both = [p, q, r].map((n, i) => s1[i] + s2[i] - n);
        const cells = [[p, q, r], s1, s2, both];
        let [sum, n, shut] = [0, 0, 0];
        for (const at of cells) if (cave.kind(...at) === CUBE) shut++; else { sum += cave.bright(...at); n++; }
        const k = SHADES[side] * (glass ? 1 : 1 - shut * 0.19);
        const own = glass ? Math.max(sum / Math.max(1, n), cave.bright(x, y, z)) : sum / Math.max(1, n);
        return lightOf(cave, own + lift).map((t) => t * k);
      });
      let bag = solid;
      if (glass) {
        const key = [x >> 3, y >> 3, z >> 3].join();
        if (!clear.has(key)) clear.set(key, new Bag());
        bag = clear.get(key);
      }
      bag.quad(order.map((i) => corners[i]), order.map((i) => uv[i]), LAYERS[tile], order.map((i) => light[i]));
    }
  }
  return { solid: solid.full, water: water.full, clear: [...clear.values()].map((b) => b.full), small };
}

const BLOCKS = [`#version 300 es
layout(location=0) in vec3 p; layout(location=1) in vec3 t; layout(location=2) in vec3 c; layout(location=3) in vec3 at; layout(location=4) in vec3 lit;
uniform mat4 view, lens; out vec3 T; out vec3 C; out float D;
void main(){ vec4 v = view*vec4((p + at)*16., 1.); T = t; C = c*lit; D = -v.z; gl_Position = lens*v; }`, `#version 300 es
precision highp float; precision highp sampler2DArray;
in vec3 T; in vec3 C; in float D; out vec4 o; uniform sampler2DArray base; uniform vec3 fog; uniform vec2 far; uniform float wet;
void main(){
  vec4 c = texture(base, vec3(T.xy, floor(T.z + .5)));
  if(c.a < .1) discard;
  c.rgb *= C;
  if(wet > .5) c = vec4(c.rgb*vec3(.34,.6,1.15), .72);
  // Strong light bends towards white and never cuts off.
  c.rgb = mix(c.rgb, 1. - .35*exp(-(c.rgb - .65)/.35), step(.65, c.rgb));
  float f = clamp((D/16. - far.x)/(far.y - far.x), 0., 1.);
  c.rgb = mix(c.rgb, fog, f*f*.94);
  o = vec4(c.rgb*c.a, c.a);
}`];

/** Draws caves. The mobs are drawn by the stage that it shares the canvas with. */
class Painter {
  constructor(stage) {
    const gl = (this.gl = stage.gl);
    this.stage = stage;
    const program = (this.program = gl.createProgram());
    BLOCKS.forEach((text, i) => {
      const s = gl.createShader(i ? gl.FRAGMENT_SHADER : gl.VERTEX_SHADER);
      gl.shaderSource(s, text);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s));
      gl.attachShader(program, s);
    });
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
    this.at = Object.fromEntries(['view', 'lens', 'base', 'fog', 'far', 'wet'].map((n) => [n, gl.getUniformLocation(program, n)]));
  }
  async pictures() {
    const { gl } = this;
    const names = Object.keys(DATA.tiles);
    const images = await Promise.all(names.map(async (name) => { const img = new Image(); img.src = DATA.tiles[name]; await img.decode(); return img; }));
    const pen = Object.assign(document.createElement('canvas'), { width: 16, height: 16 }).getContext('2d', { willReadFrequently: true });
    const all = new Uint8Array(names.length * 1024);
    for (const [i, img] of images.entries()) {
      pen.clearRect(0, 0, 16, 16);
      pen.drawImage(img, 0, 0, 16, 16, 0, 0, 16, 16);
      const { data } = pen.getImageData(0, 0, 16, 16);
      // Far away the empty pixels of a picture blend in, so they take its colour instead of black.
      const [sum, n] = [[0, 0, 0], data.reduce((n, v, k) => n + (k % 4 === 3 && v > 0), 0)];
      data.forEach((v, k) => { if (k % 4 < 3 && data[k | 3]) sum[k % 4] += v; });
      for (let k = 0; k < 1024; k++) if (k % 4 < 3 && !data[k | 3]) data[k] = sum[k % 4] / Math.max(1, n);
      all.set(data, i * 1024);
    }
    this.base = gl.createTexture();
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.base);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage3D(gl.TEXTURE_2D_ARRAY, 0, gl.RGBA8, 16, 16, names.length, 0, gl.RGBA, gl.UNSIGNED_BYTE, all);
    gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.NEAREST_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAX_LEVEL, 3);
    gl.activeTexture(gl.TEXTURE0);
  }
  mesh(data, places) {
    const { gl } = this;
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (let i = 0; i < 3; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, WIDE * 4, i * 12); }
    if (places) {
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(places), gl.STATIC_DRAW);
      for (let i = 0; i < 2; i++) { gl.enableVertexAttribArray(3 + i); gl.vertexAttribPointer(3 + i, 3, gl.FLOAT, false, 24, i * 12); gl.vertexAttribDivisor(3 + i, 1); }
    }
    const quads = data.length / WIDE / 4;
    const index = new Uint32Array(quads * 6);
    for (let q = 0; q < quads; q++) index.set([0, 1, 2, 0, 2, 3].map((i) => q * 4 + i), q * 6);
    const order = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, order);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.DYNAMIC_DRAW);
    return { vao, order, quads, count: quads * 6, times: places ? places.length / 6 : 0 };
  }
  ready(cave, cut) {
    const t = triangles(cave, cut);
    const clear = t.clear.map((data) => {
      const quads = data.length / WIDE / 4;
      const mid = new Float32Array(quads * 3);
      for (let q = 0; q < quads; q++) for (let i = 0; i < 3; i++) mid[q * 3 + i] = (data[q * 4 * WIDE + i] + data[(q * 4 + 2) * WIDE + i]) / 2;
      return { ...this.mesh(data), mid, middle: [0, 1, 2].map((i) => Math.floor(mid[i] / 8 - 1e-4) * 8 + 4), seen: null };
    });
    return { solid: this.mesh(t.solid), water: t.water.length ? this.mesh(t.water) : null, clear, small: [...t.small.values()].map((s) => this.mesh(smallMesh(s.model, s.way, s.turn), s.at)) };
  }
  /** Puts the faces of clear crystal in order, the far ones first. */
  sort(part, eye) {
    const { gl } = this;
    const far = Array.from({ length: part.quads }, (_, q) => [q, Math.hypot(part.mid[q * 3] - eye[0], part.mid[q * 3 + 1] - eye[1], part.mid[q * 3 + 2] - eye[2])]).sort((a, b) => b[1] - a[1]);
    const index = new Uint32Array(part.count);
    far.forEach(([q], i) => index.set([q * 4, q * 4 + 1, q * 4 + 2, q * 4, q * 4 + 2, q * 4 + 3], i * 6));
    gl.bindVertexArray(part.vao);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, part.order);
    gl.bufferSubData(gl.ELEMENT_ARRAY_BUFFER, 0, index);
    part.seen = eye;
  }
  /** `eye` is in blocks. `mobs` is drawn before everything that lets light through. */
  draw(meshes, { view, lens, eye, fog, far, patient }, mobs) {
    const { gl } = this;
    const use = () => {
      gl.useProgram(this.program);
      gl.uniformMatrix4fv(this.at.view, false, view);
      gl.uniformMatrix4fv(this.at.lens, false, lens);
      gl.uniform3fv(this.at.fog, fog);
      gl.uniform2fv(this.at.far, far);
      gl.uniform1i(this.at.base, 2);
      gl.uniform1f(this.at.wet, 0);
    };
    use();
    gl.enable(gl.CULL_FACE);
    const plain = (m) => { gl.bindVertexArray(m.vao); gl.vertexAttrib3f(3, 0, 0, 0); gl.vertexAttrib3f(4, 1, 1, 1); gl.drawElements(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0); };
    plain(meshes.solid);
    for (const m of meshes.small) { gl.bindVertexArray(m.vao); gl.drawElementsInstanced(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0, m.times); }
    gl.disable(gl.CULL_FACE);
    gl.useProgram(this.stage.program);
    mobs?.();
    use();
    gl.enable(gl.CULL_FACE);
    gl.depthMask(false);
    if (meshes.water) { gl.uniform1f(this.at.wet, 1); plain(meshes.water); gl.uniform1f(this.at.wet, 0); }
    const away = (p) => Math.hypot(...p.middle.map((v, i) => v - eye[i]));
    const list = meshes.clear.map((p) => [p, away(p)]).sort((a, b) => b[1] - a[1]);
    let left = patient ? Infinity : 10;
    for (let i = list.length - 1; i >= 0 && left > 0; i--) {
      const [p, d] = list[i];
      if (!p.seen || Math.hypot(...p.seen.map((v, k) => v - eye[k])) > 0.4 + d * 0.06) { this.sort(p, eye); left--; }
    }
    for (const [p] of list) plain(p);
    gl.depthMask(true);
    gl.disable(gl.CULL_FACE);
    gl.useProgram(this.stage.program);
  }
}

/** The way on foot through a list of places: up by one block, down by three. Places that can't be reached are passed over. */
function route(cave, stops) {
  const free = (x, y, z) => { const k = cave.kind(x, y, z); return k === OPEN || k === SMALL; };
  const stands = (x, y, z) => free(x, y, z) && free(x, y + 1, z) && cave.solid(x, y - 1, z);
  const near = ([x, y, z], ok) => {
    let best = null;
    let far = 1e9;
    for (let a = -9; a <= 9; a++) for (let b = -7; b <= 7; b++) for (let c = -9; c <= 9; c++) {
      const p = [x + a, y + b, z + c].map(Math.round);
      const d = a * a + b * b * 2 + c * c;
      if (d < far && stands(...p) && ok(cave.id(...p))) [best, far] = [p, d];
    }
    return best;
  };
  let from = near(stops[0], () => true);
  const all = [from];
  for (const stop of stops.slice(1)) {
    const back = new Map([[cave.id(...from), -1]]);
    const queue = [from];
    for (let i = 0; i < queue.length; i++) {
      const [x, y, z] = queue[i];
      for (const [a, , c] of SIX.slice(2)) for (const d of [0, 1, -1, -2, -3]) {
        const to = [x + a, y + d, z + c];
        if (!stands(...to) || back.has(cave.id(...to))) continue;
        let room = d <= 0 || free(x, y + 2, z);
        for (let k = d; k < 2 && d < 0; k++) room &&= free(to[0], y + k, to[2]);
        if (!room) continue;
        back.set(cave.id(...to), i);
        queue.push(to);
      }
    }
    const goal = near(stop, (id) => back.has(id));
    if (!goal) continue;
    const way = [];
    for (let i = back.get(cave.id(...goal)), p = goal; p; p = i < 0 ? null : queue[i], i = p ? back.get(cave.id(...p)) : -1) way.unshift(p);
    all.push(...way.slice(1));
    from = goal;
  }
  // Round corners, and steps that don't jolt.
  let way = all.map(([x, y, z]) => [x + 0.5, y, z + 0.5]);
  for (let k = 0; k < 4; k++) way = way.map((p, i) => (i && i < way.length - 1 ? p.map((v, j) => (way[i - 1][j] + v * 2 + way[i + 1][j]) / 4) : p));
  let long = 0;
  const marks = way.map((p, i) => (long += i ? Math.hypot(p[0] - way[i - 1][0], p[2] - way[i - 1][2]) : 0));
  return {
    long,
    at(s) {
      const d = Math.min(long - 1e-3, Math.max(0, s));
      let i = 1;
      while (i < marks.length - 1 && marks[i] < d) i++;
      const f = (d - marks[i - 1]) / Math.max(1e-6, marks[i] - marks[i - 1]);
      return way[i].map((v, j) => way[i - 1][j] + (v - way[i - 1][j]) * f);
    },
    /** How far along the way a place is. */
    near(p) {
      let [best, far] = [0, 1e9];
      way.forEach((q, i) => { const d = Math.hypot(...q.map((v, j) => v - p[j])); if (d < far) [best, far] = [marks[i], d]; });
      return best;
    },
  };
}
