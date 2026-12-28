const fs = require('fs');
const { sin: s, cos: c, floor: F, round: R, abs: A, hypot: D, max, min, sqrt } = Math;
let seed = 5117;
const rand = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296,
  pick = (a) => a[F(rand() * a.length)];
let columns = new Map(),
  id = (x, z) => x + z * 256,
  at = (x, z) => columns.get(id(x, z)),
  set = (x, y, z, k) => {
    let p = at(x, z);
    if (p) p.b.set(y, k);
  },
  get = (x, y, z) => at(x, z)?.b.get(y);
let curve = (z) =>
  2.1 * s(z * 0.153 - 0.52) + 1.3 * s(z * 0.31) + 0.03 * z + 2.7 - 5.0 * Math.exp(-((z - 23) ** 2) / 54);
function river(x, z) {
  return (
    A(x - curve(z)) -
    (1.4 +
      0.68 * c(z * 0.47) +
      0.4 * s(z * 0.95) +
      3.6 * max(0, 1 - D(x - 3, z - 3) / 10) +
      2 * max(0, 1 - D(x + 2, z - 42) / 12))
  );
}
function bank(x, z) {
  return min(
    river(x, z),
    D(x - 8, (z - 7) * 1.3) - 4.5,
    D(x + 8, z - 38) - 4.8,
    A(x + 4) - 1.9 + max(0, A(z - 40) - 1),
  );
}
const rooms = [
  [-1, 0, 21, 19, 19],
  [-1, 43, 20, 16, 18],
  [-28, 17, 11, 12, 11],
  [24, 18, 11, 11, 13],
];
let trees = [
  [1, -7, 0, 2],
  [2, 11, 0, 2],
  [2, -9, 45, 2],
  [1, 11, 46, 2],
  [2, 23, 19, 2],
];
let routes = [];
function link(points, w, h) {
  for (let i = 0; i < points.length - 1; i++) {
    let [x, z] = points[i],
      [X, Z] = points[i + 1],
      n = D(x - X, z - Z);
    for (let j = 0; j <= n; j += 0.65)
      routes.push([
        x + ((X - x) * j) / n,
        z + ((Z - z) * j) / n,
        w + 0.6 * s(j * 0.61 + i),
        h + 0.8 * c(j * 0.53 + i),
      ]);
  }
}
link(
  [
    [-10, -33],
    [-6, -27],
    [-7, -18],
    [-2, -10],
    [1, 0],
  ],
  5,
  8,
);
link(
  [
    [-6, 1],
    [-12, 8],
    [-21, 9],
    [-27, 16],
    [-26, 24],
    [-17, 28],
    [-12, 35],
    [-9, 40],
  ],
  4.6,
  7.2,
);
link(
  [
    [11, 4],
    [19, 10],
    [25, 15],
    [22, 23],
    [16, 26],
    [14, 34],
    [10, 42],
  ],
  4,
  7,
);
link(
  [
    [0, 40],
    [-2, 55],
    [-10, 64],
    [-10, 69],
  ],
  5.2,
  8,
);
for (let z = -30; z <= 61; z++)
  routes.push([curve(z) - 0.7, z, 5.75 + 0.8 * c(z * 0.58), 9 + 0.9 * s(z * 0.89)]);
const shape = (x, z) => {
  let d = -100,
    roof = -5;
  for (let [a, b, w, l, h] of rooms) {
    let f = D((x - a) / w, (z - b) / l);
    d = max(d, (1 - f) * w);
    if (f < 1.15) roof = max(roof, h * sqrt(max(0.02, 1 - f * f * 0.83)));
  }
  for (let [a, b, w, h] of routes) {
    let f = D(x - a, z - b);
    d = max(d, w - f);
    if (f < w + 0.8) roof = max(roof, h * sqrt(max(0.1, 1 - ((f * f) / (w * w)) * 0.83)));
  }
  return [d, roof];
};
const stone = (x, y, z) => {
  let t =
    s(0.38 * x + 0.23 * z + 0.53 * y) +
    c(y * 0.94 + 0.22 * x - 0.41 * z) +
    s(y * 0.34 + z * 0.13) +
    rand() * 0.45;
  return t < -0.95 ? 'deepslate' : t < -0.24 ? 'tuff' : t > 2 ? 'andesite' : 'stone';
};
for (let z = -43; z < 80; z++)
  for (let x = -44; x < 41; x++) {
    let [dist, r] = shape(x, z);
    let deep = dist + 1.28 * s(0.6 * x + 0.38 * z) + 0.61 * c(0.91 * z - 0.22 * x) + rand() * 0.52;
    if (deep < -4) continue;
    let ceiling = F(
      r +
        1.05 * s(x * 0.49 + z * 0.54) +
        1.2 * c(z * 0.57 - x * 0.13) +
        0.6 * s(x * 1.14 - z * 0.42) +
        rand() * 0.9,
    );
    let band = bank(x, z);
    let h = F(
      1.34 +
        0.87 * s(x * 0.42 + z * 0.47) +
        0.64 * c(x * 0.59 - z * 0.5) +
        0.28 * s(z * 1.3 + x * 0.67) +
        rand() * 0.45,
    );
    if (band < 0) h = -1 - F(min(1.8, -band * 0.59));
    else h = band < 1 ? F(0.32 + 0.8 * rand()) : max(1, h);
    if (deep < 3.6 && band > 1) h += F(max(0, (3 - deep) * (1 + 0.36 * s(x * 0.5 + 0.51 * z))));
    if (deep < 0.8) ceiling -= F((0.8 - deep) * 3);
    if (deep <= 0) h = 99;
    for (let [i, tx, tz, base] of trees) {
      const f = D(tx - x, tz - z);
      if (f < 7 && deep > 0) ceiling = max(ceiling, 14 + F(0.6 * s(1.4 * z + x)));
      if (f < 3.9 && deep > 0) h = base;
    }
    if (z >= 13 && z <= 34 && (x == R(curve(z)) - 4 || x == R(curve(z)) - 3)) {
      h = 1;
      ceiling = max(ceiling, 6);
    }
    let p = { x, z, b: new Map(), h, ceiling, deep };
    columns.set(id(x, z), p);
    let rocky = rand() < 0.22;
    for (let y = -5; y <= 23; y++) {
      let b = stone(x, y, z);
      if (y === h - 1)
        b =
          h < 0
            ? rand() < 0.6
              ? 'clay'
              : pick(['tuff', 'gravel', 'mossy_cobblestone'])
            : h === 0 && rand() < 0.33
              ? 'clay'
              : 'moss_block';
      else if (y >= h && y < ceiling) b = y < 0 ? 'water' : 'air';
      else if (y == ceiling && h < ceiling)
        b =
          s(x * 0.34 + z * 0.13) + c(x * 0.63 - z * 0.46) + rand() * 0.45 > 0.4
            ? 'moss_block'
            : rand() < 0.31
              ? 'mossy_cobblestone'
              : b;
      else if (
        ((y < h - 1 && y >= h - 3) || (deep < 1.25 && deep > -1.65) || (y <= ceiling + 2 && y > ceiling)) &&
        rand() < 0.64
      )
        b =
          s(x * 0.62 + y * 0.37) + c(z * 0.4 - y * 0.29) + rand() * 0.48 > 0.45
            ? 'moss_block'
            : rand() < 0.1
              ? 'rooted_dirt'
              : 'mossy_cobblestone';
      set(x, y, z, b);
    }
  }
function waterfall(x, z, dx, dz, H, width) {
  let ux = dz,
    uz = -dx;
  for (let y = -2; y <= H + 1; y++)
    for (let s = -2; s < width + 2; s++) {
      for (let i = -1; i < 4; i++) {
        let X = x + ux * s + dx * i,
          Z = z + uz * s + dz * i;
        if (i === -1 && y >= 0 && s >= 0 && s < width) set(X, y, Z, 'air');
        if (i < 0) continue;
        let l = H - (s == 0 ? 1 : 0);
        if (i === 0 && s >= 0 && s < width) {
          if (y < 0) set(X, y, Z, 'water');
          else set(X, y, Z, y < l ? 'water[level=8]' : y === l ? 'water' : 'air');
        } else if (y <= l) {
          let green = rand();
          set(X, y, Z, green > 0.69 ? 'moss_block' : green > 0.3 ? 'mossy_cobblestone' : stone(X, y, Z));
        } else if (y === l + 1) set(X, y, Z, 'moss_block');
      }
    }
}
// An irregular bank wraps around the spring. Keep open rock above the river to the west.
for (let { x, z, ceiling } of columns.values()) {
  let q = D((x - 11) / 6.7, (z - 13) / 6.1);
  if (q > 1.3 || z < 7 || x <= 6) continue;
  let h = min(ceiling, F(15 * (1.34 - q * 0.94) + 1.4 * s(x * 0.85 + z * 0.61)));
  if (h < 1) continue;
  for (let y = -2; y < h; y++)
    set(
      x,
      y,
      z,
      y === h - 1
        ? 'moss_block'
        : c(z * 0.76 + x * 0.72 + y * 0.22) > 0.22
          ? 'mossy_cobblestone'
          : stone(x, y, z),
    );
  if (get(x, h, z) === 'air') set(x, h, z, pick(['glowcaps', 'fern', 'fern', 'lamp_plant']));
}
waterfall(9, 8, 0, 1, 13, 3);
waterfall(-11, 37, -1, 0, 11, 3);
waterfall(25, 23, 0, 1, 8, 2);
for (let [x, z, h] of [
  [7, 7, 3],
  [8, 7, 6],
  [12, 7, 7],
  [13, 7, 4],
  [12, 6, 2],
  [8, 6, 2],
  [13, 6, 2],
]) {
  for (let y = -2; y < h; y++)
    set(x, y, z, y === h - 1 ? 'moss_block' : y < h - 2 ? 'tuff' : 'mossy_cobblestone');
  set(x, h, z, h === 6 || h === 2 ? 'glowcaps' : h === 3 ? 'lamp_plant' : 'fern');
}
for (let [x, z, top] of [
  [7, 7, 11],
  [13, 7, 11],
  [12, 7, 12],
  [8, 7, 13],
  [12, 8, 14],
]) {
  for (let y = top; y > top - 3; y--) if (get(x, y, z) === 'air') set(x, y, z, 'willow_fronds');
}
const shapes = require('./trees.json');
let leafSet = new Set();
for (let [i, X, Z, Y] of trees) {
  for (let [x, y, z, k] of shapes[i]) {
    let xx = X + (X > 0 ? -x : x),
      yy = Y + y,
      zz = Z + z;
    if (k === 'pale_hanging_moss_tip' || k === 'pale_hanging_moss') k = 'willow_fronds';
    if (k === 'oak_log' && y > 2) k = 'oak_wood';
    if (k === 'dark_oak_log' && y > 2) k = 'dark_oak_wood';
    if (k === 'willow_leaves') k = 'willow_fronds';
    if (k === 'cherry_leaves' && rand() < 0.54) k = 'flowering_azalea_leaves';
    if (k === 'pale_hanging_moss_tip') k = 'pale_hanging_moss[tip=true]';
    if (k.includes('cave_vines')) k = k.replace('_lit', '[berries=true]');
    if (k.endsWith('_leaves')) k += '[persistent=true]';
    if (k.includes('vines') && get(xx, yy, zz) !== 'air') continue;
    set(xx, yy, zz, k);
    leafSet.add([xx, zz].join());
  }
}
let count = [0, 0],
  flower = (x, y, z, n) => {
    for (let j = 0; j < n; j++) if (get(x, y + j, z) !== 'air') return;
    for (let j = 0; j < n; j++) set(x, y + j, z, 'river_fern_' + n + '_' + j);
    count[n - 2]++;
  };
for (let p of columns.values()) {
  let { x, z, h, ceiling: r, deep } = p;
  if (h >= r || deep < 0.6) continue;
  let passage = z > 12 && z < 35 && A(x - R(curve(z)) + 3.5) < 1;
  if (rand() < 0.096 && r - h > 4 && get(x, r - 1, z) === 'air') {
    let len = min(r - max(h, 0) - 3, 1 + F(rand() ** 1.91 * min(8, r * 0.65)));
    if (A(x - curve(z)) < 4 || leafSet.has([x, z].join())) len = min(2, len);
    let lit = rand() < 0.52;
    for (let k = 1; k <= len; k++) {
      let yy = r - k;
      if (get(x, yy, z) !== 'air') break;
      let last = k === len || get(x, yy - 1, z) !== 'air';
      set(
        x,
        yy,
        z,
        (last ? 'cave_vines' : 'cave_vines_plant') + (lit && (last || rand() < 0.28) ? '[berries=true]' : ''),
      );
      if (last) break;
    }
  }
  if (h >= 0 && get(x, h, z) === 'air' && get(x, h - 1, z) === 'moss_block' && !passage) {
    let v = rand(),
      border = bank(x, z) < 2,
      tall = deep < 4 || D(x - 5, z - 5) > 4;
    if (v < 0.031) set(x, h, z, 'lamp_plant');
    else if (v < 0.066) set(x, h, z, 'glowcaps');
    else if (v < 0.16 && tall && deep > 1.3) flower(x, h, z, border || rand() < 0.62 ? 2 : 3);
    else if (v < 0.35) set(x, h, z, 'fern');
    else if (v < 0.56) set(x, h, z, 'short_grass');
    else if (v < 0.67) set(x, h, z, 'moss_carpet');
    else if (v < 0.71) set(x, h, z, 'flowering_azalea');
  } else if (h < 0 && get(x, 0, z) === 'air' && get(x, -1, z) === 'water' && rand() < 0.037)
    set(x, 0, z, 'lily_pad');
}
for (let [x, z, n] of [
  [-4, -6, 2],
  [-5, -6, 3],
  [6, -4, 2],
  [5, -4, 3],
  [-1, 22, 3],
  [7, 15, 2],
  [0, 9, 2],
]) {
  const h = at(x, z).h;
  if (h > 0 && h < 4) {
    for (let q = 0; q < 3; q++) set(x, h + q, z, 'air');
    flower(x, h, z, n);
  }
}
for (let z = 12; z <= 34; z++) {
  let x = R(curve(z)) - 4;
  if (z % 6 === 0) set(x - 1, at(x - 1, z).h, z, 'lamp_plant');
}
// Moss pockets on the wall under the spring.
for (let [x, z] of [
  [7, 8],
  [12, 8],
  [8, 8],
]) {
  for (let y = 0; y < 13; y++) if (y % 5 === 1) set(x, y, z, 'moss_block');
}
let palettes = [],
  chunkMap = new Map();
function idx(k) {
  if (!palettes.includes(k)) palettes.push(k);
  return palettes.indexOf(k);
}
for (let { x, z, b } of columns.values()) {
  let X = x - 128,
    Z = z + 400,
    key = (X & ~15) + ',' + (Z & ~15);
  if (!chunkMap.has(key)) chunkMap.set(key, []);
  let start = -5;
  for (let y = -4; y <= 24; y++) {
    if (b.get(y) == b.get(start)) continue;
    chunkMap.get(key).push([X & 15, start + 5 + 16, Z & 15, y - start, idx(b.get(start))]);
    start = y;
  }
}
let output = 'const BLOCKS:&[(&str,&[(&str,&str)])]=&[\n';
for (let s of palettes) {
  let [k, prop] = s.split('['),
    ns = /^river_fern|^lamp_plant|^glowing_vines|^glowcaps|^willow_fronds/.test(k)
      ? 'deepwild:'
      : 'minecraft:';
  output +=
    '("' + ns + k + '",&[' + (prop ? '("' + prop.slice(0, -1).replace('=', '","') + '")' : '') + ']),\n';
}
output += '];\nconst CHUNKS:&[(i32,i32,&str)]=&[\n';
for (let [key, runs] of chunkMap)
  output +=
    '(' +
    key +
    ',' +
    JSON.stringify(runs.map((r) => String.fromCharCode(...r.map((x) => x + 33))).join('')) +
    '),\n';
output += '];\n';
fs.writeFileSync('dist/fern-gardens/scene/deepwild/src/layout.rs', output);
console.log('chunks', chunkMap.size, 'columns', columns.size, 'palette', palettes.length, 'ferns', count);
