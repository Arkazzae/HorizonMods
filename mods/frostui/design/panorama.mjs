// Render all six views from one voxel scene. X points right, Y up, Z forward.
// Run with Node 24+. No external input, game data or rendering dependencies.
import { encodePng } from '../../furnitureanddecor/design/lib/png.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';

const directory = new URL('../../../web/alpine/', import.meta.url);
mkdirSync(directory, { recursive: true });
const { abs, min, max, floor, sin, cos, hypot, exp, sqrt } = Math;
const clamp = (t) => max(0, min(1, t));
const mix = (a, b, t) => a + (b - a) * t;
const ease = (t) => t * t * (3 - 2 * t);
function hash(x, y, z = 0) {
  let h = Math.imul(x, 2166136261) ^ Math.imul(y, 1597334677) ^ Math.imul(z, 3812015801);
  h = Math.imul(h ^ (h >>> 16), 2246822507);
  h = Math.imul(h ^ (h >>> 13), 3266489909);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
function noise(x, z, scale) {
  x = x / scale + 157.7;
  z = z / scale - 76.8;
  const i = floor(x),
    j = floor(z),
    u = ease(x - i),
    v = ease(z - j);
  return mix(mix(hash(i, j), hash(i + 1, j), u), mix(hash(i, j + 1), hash(i + 1, j + 1), u), v);
}
const half = 192,
  side = half * 2,
  height = 116,
  plane = side * side;
const cells = new Uint8Array(plane * height),
  surface = new Uint8Array(plane);
const at = (x, y, z) => x + half + (z + half) * side + y * plane;
function set(x, y, z, id) {
  if (x >= -half && z >= -half && x < half && z < half && y >= 0 && y < height) cells[at(x, y, z)] = id;
}
function box(x, y, z, w, h, d, id) {
  for (let i = 0; i < w; i++)
    for (let j = 0; j < h; j++) for (let k = 0; k < d; k++) set(x + i, y + j, z + k, id);
}
const [
  air,
  grass,
  soil,
  stone,
  snow,
  pine,
  wood,
  bark,
  leaf,
  gold,
  sand,
  slate,
  plaster,
  roof,
  light,
  trim,
  cherry,
  moss,
  foam,
  fall,
] = Array.from({ length: 20 }, (_, i) => i);
const palette = [
  0, 0x93bd4d, 0x966347, 0x898795, 0xf6faff, 0x34715a, 0xb57947, 0x654139, 0x78a748, 0xe89c34, 0xe3bd81,
  0x505568, 0xffdb9c, 0xbd5030, 0xffcf5a, 0x542c31, 0xc15a34, 0x638445, 0xedffff, 0x61dceb,
];
const lake = 16;
const peaks = [
  [-103, 118, 56],
  [-48, 131, 69],
  [11, 152, 62],
  [54, 126, 76],
  [82, 132, 65],
  [128, 79, 63],
  [111, -64, 58],
  [67, -143, 64],
  [-10, -116, 69],
  [-67, -131, 78],
  [-116, -77, 77],
  [-142, 7, 60],
];
function ground(x, z) {
  let mountain = 0;
  for (const [a, b, h] of peaks) mountain = max(mountain, h - hypot(a - x, b - z) * 0.88);
  const rugged = noise(x, z, 15) * 12 + noise(x, z, 6) * 6 + noise(x, z, 2) * 2 - 10;
  mountain += rugged;
  const r = hypot(x, z);
  const coast = 49 + 11 * sin(0.07 * x + 0.026 * z) + 9 * noise(x, z, 26);
  const hill = (r - coast) * 0.29 + 6 * noise(x, z, 32) + rugged * 0.43;
  const ledge = 5.1 - max(0, z - 3) * 1.32 - 0.016 * x * x + noise(x, z, 4);
  const island = (a, b) => min(3, 12 - hypot(x - a, z - b) * 0.93);
  return floor(lake + max(ledge, island(24, 22), island(-26, 30), island(42, -15), hill, mountain));
}
function tree(x, y, z, n, palette) {
  const fir = palette === pine;
  for (let k = 0; k < n; k++) {
    const radius = fir ? min((n - k) * 0.46, 1 + ((n - k) % 3)) : n * 0.46 - abs(n - 2 - k) * 0.7;
    if (k > n * (fir ? 0.24 : 0.36)) {
      for (let u = -4; u <= 4; u++)
        for (let v = -4; v <= 4; v++) {
          if (hypot(u, v) <= radius + hash(x + u, z + v, k) * 0.94 - 0.45) {
            set(x + u, y + k, z + v, palette);
            if (fir && y > 35 && k > n * 0.68 && hash(x + u, z + v, k) > 0.4)
              set(x + u, y + k + 1, z + v, snow);
          }
        }
    }
    set(x, y + k, z, k < n - 2 ? bark : palette);
  }
  if (fir) set(x, y + n, z, y > 35 ? snow : pine);
}
for (let z = -half; z < half; z++)
  for (let x = -half; x < half; x++) {
    const h = ground(x, z);
    surface[at(x, 0, z)] = h;
    const rock = h > 37 + 8 * noise(x, z, 18);
    const cap = h > 55 + 13 * noise(x, z, 7);
    const top = cap ? snow : rock ? stone : h <= lake ? sand : noise(x, z, 5) < 0.3 ? moss : grass;
    for (let y = 0; y < h; y++) set(x, y, z, y === h - 1 ? top : y < h - 4 || rock ? stone : soil);
  }
for (let z = -half; z < half; z++)
  for (let x = -half; x < half; x++) {
    const h = surface[at(x, 0, z)],
      r = hypot(x, z);
    if (h <= lake || h > 48 || r < 13 || (r < 41 && z > 0)) continue;
    if (hash(x, z, 14) > 0.018 + noise(x, z, 13) * 0.045) continue;
    const t = hash(x, z, 15);
    tree(
      x,
      h,
      z,
      6 + floor(hash(x, z, 16) * 7),
      h > 29 || t < 0.62 ? pine : t < 0.78 ? gold : t < 0.93 ? leaf : cherry,
    );
  }
// Twin lodges flanking the mouth of the lake, with gabled roofs and raised piers.
function lodge(x, z, w, material) {
  const y = 19;
  box(x - w, lake - 2, z, 2 * w + 1, 5, 8, stone);
  box(x - w, y, z, 2 * w + 1, 5, 8, plaster);
  for (const offset of [-w, 0, w]) {
    box(x + offset, y, z, 1, 6, 8, trim);
    if (offset !== 0) box(x + offset, y + 1, z + 2, 1, 2, 3, light);
  }
  for (const offset of [-w + 1, w - 2]) {
    box(x + offset, y + 2, z, 2, 2, 1, light);
    box(x + offset - 1, y + 1, z - 1, 4, 1, 1, wood);
  }
  box(x - w, y + 4, z, 2 * w + 1, 1, 8, bark);
  for (let i = -w - 1; i <= w + 1; i++) {
    const rise = w + 1 - abs(i);
    box(x + i, y + 5, z, 1, rise, 8, wood);
    box(x + i, y + 4 + rise, z - 1, 1, 2, 10, material);
    set(x + i, y + 4 + rise, z - 1, trim);
  }
  box(x - 1, y + 6, z, 3, 1, 1, light);
  box(x + 2, y + 5, z + 4, 2, w + 2, 2, slate);
  box(x + 2, y + 7 + w, z + 4, 2, 1, 2, stone);
  box(x - 2, lake, z - 11, 4, 1, 11, wood);
  for (const u of [-2, 1]) for (const v of [-10, -5]) box(x + u, lake - 2, z + v, 1, 4, 1, bark);
}
lodge(22, 18, 4, roof);
lodge(-25, 28, 5, slate);
lodge(42, -18, 4, roof);
for (const [x, z, n, t] of [
  [-13, 7, 15, pine],
  [-12, 14, 9, leaf],
  [-21, 30, 17, gold],
  [27, 22, 18, pine],
  [15, 24, 10, gold],
  [19, 31, 16, pine],
  [-33, 23, 11, cherry],
  [37, 13, 12, gold],
  [9, -4, 12, leaf],
  [-10, -8, 15, pine],
  [-6, -14, 13, gold],
  [10, 7, 8, pine],
  [-9, 3, 9, gold],
]) {
  const h = surface[at(x, 0, z)];
  if (h > lake) tree(x, h, z, n, t);
}
// A timber lookout on the near grassy promontory.
box(-2, 20, -13, 4, 1, 20, wood);
// Railings along the path and paired amber beacons on the water.
for (const x of [-9, 8]) {
  box(x, 13, 9, 1, 6, 1, bark);
  set(x, 19, 9, light);
  set(x, 20, 9, trim);
}
for (const x of [-2, 1]) box(x, 16, 6, 1, 4, 1, bark);
for (const x of [-2, 1])
  for (const z of [-10, -6]) {
    box(x, 17, z, 1, 5, 1, bark);
    set(x, 22, z, light);
    set(x, 23, z, trim);
  }
for (let z = 57; z <= 60; z++)
  for (let x = -20; x <= -17; x++) {
    box(x, lake, z, 1, 20, 1, fall);
    set(x, lake, z - 1, foam);
  }
for (let x = -25; x < -14; x++) for (let z = 58; z < 66; z++) box(x, lake, z, 1, 19, 1, stone);

const sun = [-0.733, 0.48, 0.483];
const rgb = (hex) => [hex >>> 16, (hex >>> 8) & 255, hex & 255];
const colors = palette.map(rgb);
function blend(a, b, t) {
  return [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
}
function sky(x, y, z) {
  const l = 1 / hypot(x, y, z);
  x *= l;
  y *= l;
  z *= l;
  const glow = clamp(x * sun[0] + y * sun[1] + z * sun[2]);
  let c = blend([255, 220, 171], [65, 148, 220], clamp(y * 1.76) ** 0.67);
  c = blend(c, [25, 70, 163], clamp((y - 0.42) * 1.7));
  c = blend(c, [255, 224, 145], glow ** 13 * 0.86);
  if (y > 0.05) {
    const u = floor((x / y) * 40),
      v = floor((z / y) * 40);
    const shape = noise(u, v, 17) + 0.25 * noise(u, v, 6) + 0.13 * noise(u, v, 2);
    if (shape > 0.73) c = blend(c, shape > 0.81 ? [255, 247, 218] : [233, 206, 198], 0.86 * clamp(y * 5));
    const a = abs(x * sun[2] - z * sun[0]),
      b = abs(y - sun[1]);
    if (glow > 0.94 && max(a, b) < 0.065) c = [255, 255, 239];
  }
  return c;
}
const ox = 0.23,
  oy = 24.35,
  oz = 0.93;
function trace(px, py, pz, dx, dy, dz, shadow = false) {
  let x = floor(px),
    y = floor(py),
    z = floor(pz);
  const sx = dx > 0 ? 1 : -1,
    sy = dy > 0 ? 1 : -1,
    sz = dz > 0 ? 1 : -1;
  const ax = 1 / abs(dx),
    ay = 1 / abs(dy),
    az = 1 / abs(dz);
  let tx = (sx > 0 ? x + 1 - px : px - x) * ax,
    ty = (sy > 0 ? y + 1 - py : py - y) * ay,
    tz = (sz > 0 ? z + 1 - pz : pz - z) * az;
  let t = 0,
    axis = 1;
  for (;;) {
    if (tx < ty && tx < tz) {
      x += sx;
      t = tx;
      tx += ax;
      axis = 0;
    } else if (ty < tz) {
      y += sy;
      t = ty;
      ty += ay;
      axis = 1;
    } else {
      z += sz;
      t = tz;
      tz += az;
      axis = 2;
    }
    if (x >= half || z >= half || x < -half || z < -half || y >= 100 || y < 0 || (shadow && t > 48)) break;
    if (!shadow && y < lake && sy < 0) {
      const u = px + dx * t,
        v = pz + dz * t;
      const pattern = hash(floor(u * 1.6), floor(v * 6));
      const ripple = (pattern - 0.5) * 0.032;
      const reflection = trace(u, lake + 0.01, v, dx + ripple, -dy, dz + ripple);
      const shallow = clamp((surface[at(x, 0, z)] - 10) * 0.18);
      const water = blend([23, 98, 149], [46, 198, 181], shallow);
      const fresnel = clamp(1.0 + dy);
      let c = blend(water, reflection, 0.18 + 0.57 * fresnel ** 3);
      if (pattern > 0.956) c = blend(c, [235, 255, 255], 0.36);
      const glint = clamp(dx * sun[0] - dy * sun[1] + dz * sun[2]);
      return blend(c, [255, 238, 168], glint ** 48 * (pattern > 0.66 ? 0.96 : 0.44));
    }
    let id = cells[at(x, y, z)];
    if (!id) continue;
    if (shadow) return true;
    const hx = px + dx * t,
      hy = py + dy * t,
      hz = pz + dz * t;
    const nx = axis === 0 ? -sx : 0,
      ny = axis === 1 ? -sy : 0,
      nz = axis === 2 ? -sz : 0;
    const u = axis === 0 ? hz - z : hx - x,
      v = axis === 1 ? hz - z : hy - y;
    const a = floor(8 * u),
      b = floor(8 * v);
    const seed = hash(x, y, z),
      pat = hash(a, b, id * 153 + floor(seed * 433));
    if ((id === grass || id === moss) && axis !== 1 && b < 5 + floor(pat * 2)) id = soil;
    const lightness = max(0, nx * sun[0] + ny * sun[1] + nz * sun[2]);
    const lit = lightness > 0 && !trace(hx + nx * 0.003, hy + ny * 0.003, hz + nz * 0.003, ...sun, true);
    const adj = at(x + nx, y + ny, z + nz);
    const edge = (u < 0.36 ? -1 : u > 0.64 ? 1 : 0) * (axis === 0 ? side : 1);
    const end = (v < 0.36 ? -1 : v > 0.64 ? 1 : 0) * (axis === 1 ? side : plane);
    const ao = (edge && cells[adj + edge] ? 1 : 0) + (end && cells[adj + end] ? 1 : 0);
    let tex = (0.94 + 0.14 * seed + 0.17 * (pat - 0.5)) * (1 - ao * 0.079);
    if (id === bark || id === wood) tex *= 0.87 + 0.22 * hash(a, id, floor(b / 5));
    if (id === roof || id === slate) tex *= b === 0 ? 0.73 : 1;
    if (id === pine || id === leaf || id === gold || id === cherry)
      tex *= pat > 0.68 ? 1.19 : pat < 0.23 ? 0.69 : 1;
    const diffuse = 0.57 + 0.13 * ny + 0.064 * nx;
    const k = lit ? 0.22 + 0.52 * lightness : 0;
    const col = colors[id];
    let color = [
      col[0] * tex * (diffuse * 0.92 + 1.15 * k) + 7,
      col[1] * tex * (diffuse * 0.98 + 0.94 * k) + 8,
      col[2] * tex * (diffuse * 1.2 + 0.63 * k) + 16,
    ];
    if (id === light) color = pat < 0.16 ? [255, 158, 56] : [255, 226, 121];
    if (id === fall || id === foam) color = blend(colors[id], [255, 255, 255], hash(a, z) * 0.5);
    const haze = 1 - exp(-((t / 139) ** 1.35));
    const mist = blend([166, 198, 235], [255, 223, 174], clamp(dx * sun[0] + dy * sun[1] + dz * sun[2]) ** 5);
    return blend(color, mist, haze);
  }
  return shadow ? false : sky(dx, dy, dz);
}
const faces = [
  (u, v) => [u, -v, 1],
  (u, v) => [1, -v, -u],
  (u, v) => [-u, -v, -1],
  (u, v) => [-1, -v, u],
  (u, v) => [u, 1, v],
  (u, v) => [u, -1, -v],
];
const size = 512;
for (const [i, ray] of faces.entries()) {
  const data = new Uint8ClampedArray(size * size * 4);
  for (let row = 0; row < size; row++)
    for (let col = 0; col < size; col++) {
      const d = ray(((col + 0.5) * 2) / size - 1, ((row + 0.5) * 2) / size - 1);
      const length = hypot(...d);
      const c = trace(ox, oy, oz, d[0] / length, d[1] / length, d[2] / length);
      const index = 4 * (row * size + col);
      data.set(c, index);
      data[index + 3] = 255;
    }
  writeFileSync(new URL('panorama_' + i + '.png', directory), encodePng(size, size, data));
}
