// Painted on the same grid as MCC's catch items. Each row is 16 texels.
function sprite(id, colors, rows) {
  const palette = colors.split(' ').map((s) => '#' + s);
  const image = Array(256).fill(null);
  for (const [j, row] of rows.entries()) {
    if (row.length > 16) throw Error(id + ' exceeds the item grid');
    for (const [i, t] of [...row].entries())
      if (t !== '.') image[(Math.floor((16 - rows.length) / 2) + j) * 16 + i] = palette[parseInt(t, 36)];
  }
  pixels[id] = image;
}
sprite('rainbow_trout', '223c40 3b5f58 60876a 9ba67e d1cc98 d77b6c ea9a80 d6ddd0 f7ead0 191f25', [
  '.......11.......',
  '......212....1..',
  '....010101..12..',
  '..11212122112...',
  '.23923333532....',
  '1555556555621...',
  '..774676747112..',
  '....18771....1..',
  '.....11.........',
]);
sprite('magma_carp', '211e29 382d37 543744 7b4540 b84722 eb6d27 ffad3a ffe36b 301924 fff6b5', [
  '.....3434.......',
  '....112223..41..',
  '...12131214.52..',
  '..122431231432..',
  '.169251223553...',
  '112232512342....',
  '.232124532254...',
  '..335322123.52..',
  '...4565443..41..',
  '.....43.........',
]);
sprite('void_koi', '241b38 3d2950 64447e 89669f c8a6c5 edd5c8 349b90 6ed9ba a7ffdb 151220', [
  '......22........',
  '....12123....67.',
  '...1354121..76..',
  '..01455123662...',
  '.18722235432....',
  '119344145321....',
  '.232552113267...',
  '6.344543342.67..',
  '...61322.....78.',
  '....6...........',
]);
sprite('soul_ray', '0c1e28 13343c 185356 27645f 318a86 42b2b1 64e8d8 affffa 051619 ffe9c0', [
  '......6.........',
  '.....451........',
  '....5321........',
  '...532112.......',
  '..58812422......',
  '.612123121......',
  '71224543211223..',
  '.612123121....4.',
  '..58812422....6.',
  '...532112.....7.',
  '....5321........',
  '.....451........',
  '......6.........',
]);

// A scale ramp, two fin colours and a distinctive marking for each catch.
// Dimensions are in model pixels: head length, trunk length, height, girth, peduncle.
const speciesSkins = {
  rainbow_trout: ['203b3d 385952 557968 819776 b5b991 ded9b5 fff1cf 964943 e27966 f69c88', 5, 10, 6, 5, 4],
  polar_grayling: ['2f2845 46395e 63527d 7e70a0 a193b6 d4c7cf fbe5d2 893d77 d85098 ff89bc', 4, 9, 6, 4, 4],
  vendace: ['243655 36537c 5077a1 7399bb 99b8d2 bdcfe0 ecf9ff 30476c 6295c7 c1e5ff', 4, 8, 5, 3.8, 3],
  ice_pike: ['1e354e 285473 347397 5899af 7cbaca b1deee e0fcff 5a8caf a6e0f6 ffda66', 6, 11, 5, 4, 5],
  burbot: ['2d221c 443222 63492c 80633e a18654 c9ac76 efdaa9 4a3123 987244 e1ac5c', 6, 9, 5, 6, 6],
  christmas_carp: ['542a1b 82421a a45d20 c8862b e8a63b f7cf67 ffedba 9b1d2c df3443 ff6955', 5, 9, 9, 6, 3],
  mossback: ['26311e 38491e 526528 748137 9da549 c2bb6c efe2a5 526b26 93be35 d7eb6a', 5, 9, 7, 5, 3],
  lanternling: ['432219 713817 9a5019 bd7223 e99d38 ffce55 fff1a6 984116 ec7825 fff97a', 4, 6, 6, 4, 2],
  vine_catfish: ['29321f 404722 58612c 788139 969750 bcae6e e6ce98 607128 a7c732 f2a688', 6, 8, 5.5, 7, 5],
  gummy_fish: ['631024 941329 bc1f37 e03550 f45c71 ff8a9d ffb8c8 a40d2c fb4566 ffe6ea', 4, 6, 8, 6, 2],
  iced_crucian: ['743a27 9c4a2d c47748 e89c77 f6c7bf f9dce1 fff7f2 da5269 69bfd6 ffbd3a', 5, 7, 8, 5, 3],
  silver_herring: ['24354b 325371 416e8b 6692a9 91b3c5 ccdde5 f6fbfa 3b5f80 6f9dbc e0f2fd', 4, 9, 5, 3.5, 3],
  glass_ray: ['305572 45829c 69abc1 8dcddd b0e5ef d7f4ff f6ffff 589abb 9de9ed ffffff', 5, 8, 3, 6, 7],
  magma_carp: ['241c2a 352333 4a3340 694043 924134 c95323 ff932c bb351a ff6a16 ffdd67', 5, 9, 9, 6, 3],
  scalder: ['581c1b 882017 b12a15 cf3c1b ee6524 fd9032 ffd37a 932028 ef4d1f ffecb1', 4, 7, 5, 4, 3],
  sulfur_roach: ['643317 8b5018 b47518 d6991d eebc37 f9df6a fff3bf af4619 ec8223 d42c1a', 4, 8, 6, 4, 3],
  precooked_trout: ['602823 8e362a b74838 cd5948 df8065 f1a587 ffd6b4 623920 a65a37 90a23c', 5, 9, 6, 4.5, 4],
  soul_ray: ['0b1725 122e38 155054 19726f 339990 56dbcc a4fff1 07726e 45e6db b9ffff', 6, 9, 3, 7, 9],
  void_koi: ['24172f 392046 56336b 82518c b782ad e6becd ffe1d5 1d787c 55d8bf b0ffea', 5, 9, 7, 5, 4],
  gingerbread_eel: ['432316 6d331c 90481c b1662a d68b40 eead5a ffedc5 7a3918 d18733 fff8db', 5, 11, 4, 4, 7],
  phantom_tuna: ['213943 37545e 49787b 629e97 8ec7be b0e3d2 e6fff1 4f4273 9574c3 bdf8ff', 6, 10, 8, 5, 5],
  the_fish_that_remembers: [
    '1d0f1f 321322 4a1930 6b2b40 853551 ae4054 db6b69 891930 e5273b ffe8bf',
    5,
    9,
    8,
    6,
    3,
  ],
};
const relatedMobs = { deep_sea_shark: 'greenland_shark', lightkeeper: 'anglerfish' };
function mobSkin(key) {
  const dye = {
    mob_rekin_skora: '1d2332 252f40 303e50 3b4c60',
    mob_rekin_brzuch: '899bad 9badbc b2c2d0 c9dbe1',
    mob_rekin_skrzela: '151e2f 243045 2e4052 384b61',
    rekin_glowa: '10131f 172033 263346 35455a 43556c dc272c ff624a',
    mob_zabnica_skora: '20152c 291d36 352642 402d4c',
    mob_zabnica_gardlo: '240f22 391327 4c1b34 6d2940',
    zabnica_bok: '181221 2d2037 382842 5b4264 9dabc9 f4ffff',
    zab_szklany: '938097 c4acaf f4d4b8 fff5d4',
    zabnica_pletwa: '40244b 72467c ac739d',
    mob_zabnica_wedka: '341e3b 492952 593460 70436b',
    zabnica_wabik: 'ed942c ffd344 fff8b0',
  }[key];
  if (!dye) return pixels[key];
  const colors = dye.split(' ').map((c) => '#' + c);
  const ramp = [...new Set(pixels[key].filter(Boolean))].sort();
  if (ramp.length !== colors.length) throw Error('Update the palette for ' + key);
  return pixels[key].map((c) => (c ? colors[ramp.indexOf(c)] : null));
}
function finPatterns(o) {
  const id = o.id;
  if (o.shape === 'ray') {
    const rows = [
      '2223443433222',
      '233345433322.',
      '.2234343232..',
      '..23234322...',
      '...223432....',
      '....2322.....',
      '.....8.......',
    ];
    return {
      wing: [
        0,
        8,
        rows.map((row, i) =>
          id === 'soul_ray' ? row.replace('2', i % 3 === 0 ? '9' : '8') : row.replaceAll('3', '5'),
        ),
      ],
    };
  }
  if (o.shape === 'eel') return { tail: [0, 8, ['78.', '898', '878', '78.']], dorsal: [8, 8, ['7778', '8887']] };
  const colorful = ['magma_carp', 'void_koi', 'christmas_carp', 'phantom_tuna', 'scalder'].includes(id);
  const fork = ['....22', '..1223', '.1223.', '1233..', '.1223.', '..1223', '....22'];
  const fan = ['..122', '12234', '23333', '1234.', '23333', '12234', '..122'];
  const streamers = ['....89a9', '..7889..', '.788....', '778.....', '.788....', '..7889..', '....89a9'];
  const cat = o.shape === 'cat';
  const rounded = cat || ['puff', 'carp', 'memory', 'magma'].includes(o.shape);
  let tail = rounded ? fan : fork;
  if (id === 'void_koi') tail = streamers;
  else if (colorful) tail = tail.map((row) => row.replaceAll('2', '7').replaceAll('3', '8'));
  const dorsal =
    id === 'polar_grayling'
      ? ['...7777.', '..887787', '78897787', '77777777']
      : id === 'ice_pike'
        ? ['...55', '..454', '.3444', '22233']
        : cat
          ? ['.22.2222', '12333323', '22222222']
          : colorful
            ? ['...7..', '..87..', '.7877.', '788787']
            : ['..22..', '.232..', '123223', '222222'];
  const side = colorful ? ['7777.', '88878', '77887'] : ['1222.', '33423', '22332'];
  return { tail: [0, 8, tail], dorsal: [8, 8, dorsal], side: [8, 12, side] };
}
function makeSkin(o) {
  const id = o.id;
  const palette = speciesSkins[id][0].split(' ').map((c) => '#' + c);
  palette.push('#10131c', '#fffbe1');
  const noise = rnd([...id].reduce((n, c) => n + c.charCodeAt(0), 0));
  const tile = Array(256).fill(null);
  function pixel(x, y, k) {
    tile[y * 16 + x] = palette[k];
  }
  for (let y = 0; y < 8; y++)
    for (let x = 0; x < 16; x++) {
      let k = [1, 2, 2, 3, 3, 4, 5, 6][y];

      if (noise() < 0.27) k -= 1;
      if (x === 4 && y >= 2 && y <= 5) k -= 1;
      switch (id) {
        case 'rainbow_trout':
          if (y === 4 || (y === 3 && x > 3 && x % 3)) k = x > 3 ? 8 : 9;
          if (y < 3 && (3 * x + y * 5) % 8 < 2) k = 0;
          break;
        case 'polar_grayling':
          if (y === 5) k = 5;
          if (y === 3 && x === 4) k = 8;
          break;
        case 'vendace':
        case 'silver_herring':
          if (y === 4) k = id === 'vendace' ? 5 : 6;
          break;
        case 'ice_pike':
          if (x > 4 && y > 1 && y < 5 && (x + y * 2) % 4 === 0) k = 5;
          break;
        case 'burbot':
          if (y < 5 && noise() < 0.35) k = noise() < 0.5 ? 1 : 4;
          break;
        case 'christmas_carp':
          if (x >= 13) k = [7, 8, 7, 9][(x + y) % 4];
          else if (x > 4 && y > 1 && y < 6) k = 3 + ((x + y * 2) % 4 === 0 ? 2 : (x + y) % 2);
          break;
        case 'mossback':
          if (y < 2 || (y === 2 && x % 4)) k = noise() < 0.4 ? 8 : 7;
          break;
        case 'lanternling':
          if (y >= 4) k = x > 3 ? 6 : 5;
          break;
        case 'vine_catfish':
          if (y === 4 && x > 4) k = 5;
          if (y === 1 && x % 3) k = 1;
          break;
        case 'gummy_fish':
          if ((y === 1 && x >= 5 && x < 9) || (y === 2 && x === 5)) k = 9;
          if (y === 5) k = 5;
          break;
        case 'iced_crucian':
          k = y > 4 + (x % 3 === 0 ? 1 : 0) ? (y === 7 ? 1 : 2) : y < 2 ? 6 : 5;
          if (x >= 4 && y >= 1 && y < 5 && (x + 3 * y) % 7 === 0) k = 7 + (x % 3);
          break;
        case 'magma_carp':
          k = y > 5 ? 4 : 1 + ((x + y) % 2);
          if (
            (x === 7 && y < 4) ||
            (x === 6 && y > 2 && y < 6) ||
            (x === 10 && y > 4) ||
            (x === 12 && y < 3) ||
            (x === 11 && y >= 2 && y < 5) ||
            y === 7
          )
            k = (x + y) % 4 ? 8 : 9;
          break;
        case 'scalder':
          if ([4, 5, 10, 11, 15].includes(x)) k = 9;
          else if ([3, 6, 9, 12, 14].includes(x)) k = 0;
          break;
        case 'sulfur_roach':
          if (x > 4 && y === 4) k = 6;
          break;
        case 'precooked_trout':
          if (y < 5 && x > 4 && (x + Math.floor(y / 2)) % 4 === 0) k = 7;
          break;
        case 'void_koi':
          if ((x >= 4 && x <= 6 && y > 2) || (x >= 9 && x <= 11 && y <= 3) || (x === 14 && y > 3))
            k = 5 + (y % 2);
          else if (y > 4) k = 2;
          break;
        case 'gingerbread_eel':
          if (y === 3 + (x % 6 > 2 ? 1 : 0)) k = 6;
          break;
        case 'phantom_tuna':
          if (y === 4 && x > 4) k = 9;
          if (x % 3 === 0 && y < 3) k = 1;
          break;
        case 'the_fish_that_remembers':
          k = 1 + ((x + y) % 2);
          if (y === 3 && x > 4) k = x % 4 === 0 ? 8 : 7;
          break;
      }

      pixel(x, y, Math.max(k, 0));
    }
  // Eye socket and lip, deliberately absent from the dorsal and ventral strips.
  if (id === 'the_fish_that_remembers') {
    for (let y = 1; y < 6; y++)
      for (let x = 0; x < 5; x++)
        if ((x > 0 && x < 4) || (y > 1 && y < 5)) pixel(x, y, x >= 1 && x <= 2 && y >= 2 && y <= 4 ? 10 : 9);
  } else {
    const iris = ['ice_pike', 'sulfur_roach', 'magma_carp', 'void_koi'].includes(id) ? 9 : 11;
    for (const y of [2, 3]) {
      pixel(1, y, 10);
      pixel(2, y, iris);
    }
  }
  pixel(0, 5, 0);
  if (o.shape === 'ray') for (let y = 2; y < 4; y++) for (let x = 1; x < 3; x++) pixel(x, y, 3);
  for (const [u, v, rows] of Object.values(finPatterns(o)))
    rows.forEach((row, j) =>
      [...row].forEach((ch, i) => {
        if (ch !== '.') pixel(u + i, v + j, parseInt(ch, 16));
      }),
    );
  for (let n = 0; n < 12; n++) pixel(n, 15, n);
  return tile;
}
const skins = {};
for (const o of fish.flat()) {
  const source = relatedMobs[o.id];
  const layers = {};
  if (source) for (const [, , , [key]] of entities[source]) layers[key] ??= mobSkin(key);
  else layers[o.id + '_skin'] = makeSkin(o);
  skins[o.id] = layers;
}

// A cuboid rig with separate gills, swept pectoral fins and a thin tail.
// Surface pixels use the side map, or the swatches along its bottom edge.
function buildFish(o, patch) {
  const id = o.id,
    tex = id + '_skin',
    tile = skins[id][tex];
  const [, head, length, height, width, root] = speciesSkins[id];
  const end = head + length,
    tail = end + root;
  const is = (...ids) => ids.includes(id);
  const mark = (n) => [n, 15];
  const fins = finPatterns(o);
  const plane = (origin, a, b, columns, rows, sample) => {
    const u = mul3(a, 1 / columns),
      v = mul3(b, 1 / rows);
    for (let i = 0; i < columns; i++)
      for (let j = 0; j < rows; j++) {
        const uv = sample(i, j);
        if (!uv) continue;
        const [x, y] = uv;
        patch(add3(origin, add3(mul3(u, i + 0.5), mul3(v, j + 0.5))), u, v, tile[x + y * 16], [tex, x, y]);
      }
  };
  function block(x, y, z, w, h, d, material, turn = 0, grid = [w, h, d]) {
    const axes = [
      [w * Math.cos(turn), 0, w * Math.sin(turn)],
      [0, h, 0],
      [-d * Math.sin(turn), 0, d * Math.cos(turn)],
    ];
    const center = add3([x, y, z], mul3(axes[0], 0.5));
    const sizes = grid.map((n) => Math.max(1, Math.round(n)));
    for (let axis = 0; axis < 3; axis++)
      for (let sign of [-1, 1]) {
        const a = (axis + 1) % 3,
          b = (axis + 2) % 3;
        const start = sub3(add3(center, mul3(axes[axis], sign * 0.5)), mul3(add3(axes[a], axes[b]), 0.5));
        plane(start, axes[a], axes[b], sizes[a], sizes[b], (i, j) => {
          const local = [0.5, 0.5, 0.5];
          local[a] = (i + 0.5) / sizes[a];
          local[b] = (j + 0.5) / sizes[b];
          local[axis] = sign > 0 ? 1 : 0;
          return typeof material === 'function' ? material(...local, axis, sign) : mark(material);
        });
      }
  }
  function section(x, y, z, w, h, d, left, count, turn = 0) {
    block(
      x,
      y,
      z,
      w,
      h,
      d,
      (s, t, q, axis, sign) => {
        const u = left + Math.min(count - 1, Math.floor(s * count)),
          v = 7 - Math.min(7, Math.floor(t * 8));
        if (axis === 2) return [u, v];
        const fleck = (Math.floor(s * w) * 7 + Math.floor(q * d) * 5) % 9;
        if (axis === 1) {
          if (id === 'iced_crucian') return mark(sign === 1 ? (fleck === 2 ? 8 : 6) : 1);
          if (id === 'mossback' && sign > 0) return mark(fleck < 3 ? 8 : 7);
          if (id === 'magma_carp') return mark(fleck === 2 ? 8 : sign > 0 ? 1 : 4);
          return mark(sign > 0 ? (fleck < 3 ? 2 : 1) : fleck < 3 ? 5 : 6);
        }
        if (x === 0 && sign < 0 && v === 5) return mark(0);
        return mark([1, 2, 2, 3, 3, 4, 5, 5][v]);
      },
      turn,
      [count, 8, d],
    );
  }
  function vane(start, a, b, rows) {
    if (typeof rows === 'string') {
      const [u, v, pattern] = fins[rows];
      plane(start, a, b, pattern[0].length, pattern.length, (x, y) =>
        pattern[y][x] === '.' ? null : [x + u, y + v],
      );
      return;
    }
    plane(start, a, b, rows[0].length, rows.length, (x, y) => {
      const code = rows[y][x];
      if (!code || code === '.') return;
      return mark(parseInt(code, 16));
    });
  }
  function whisker(x, y, z, dx, dy, dz, size, color) {
    const dir = [dx, dy, dz],
      u = mul3(unit3(cross3(dir, [0, 0, 1])), size),
      v = mul3(unit3(cross3(dir, u)), size);
    for (const sign of [-0.5, 0.5]) {
      for (const [a, b] of [
        [u, v],
        [v, u],
      ])
        patch(add3(add3([x, y, z], mul3(dir, 0.5)), mul3(a, sign)), dir, b, tile[240 + color], [tex, color, 15]);
    }
  }
  if (o.shape === 'ray') {
    const soul = id === 'soul_ray';
    section(0, 0, 0, head, height, width, 0, 5);
    section(head, 0, 0, length, height * 0.86, width * 0.87, 5, 8);
    for (const sign of [-1, 1]) {
      block(1, 1.55, sign * 1.9, 1.8, 0.85, 1.3, 10);
      block(1.3, 2, sign * 1.9, 0.75, 0.22, 0.85, soul ? 9 : 5);
      block(-1.6, 0, sign * 2.35, 2.1, 1, 1.1, soul ? 8 : 5);
      vane([0.25, 0.25, sign * (width * 0.5 - 0.6)], [head + length, 0, 0], [3, 1.3, sign * 10], 'wing');
      if (soul) vane([9, 1.48, sign * 12.65], [6, 0, 0], [0, 0.8, sign * 0.55], ['898772', '..982.']);
    }
    block(end, 0, 0, root, 0.9, 0.95, 2);
    block(tail, -0.35, 0, 3, 0.65, 0.7, soul ? 8 : 4);
    return;
  }
  const eel = id === 'gingerbread_eel',
    cat = o.shape === 'cat',
    pike = id === 'ice_pike';
  const bigHead = is('gummy_fish', 'the_fish_that_remembers');
  const hh = height * (bigHead || cat ? 1 : 0.86),
    hw = width * (cat || bigHead ? 1.06 : 0.92);
  section(0, 0, 0, head, hh, hw, 0, 5);
  if (eel) {
    let x = head,
      z = 0;
    for (const [i, angle] of [0.45, 0.68, 0.22, -0.48, -0.77, -0.44].entries()) {
      const w = 4 - i * 0.38;
      section(x - 0.18, 0, z, 3.8, w, w * 0.88, 5 + i, 4, angle);
      vane([x, w / 2 - 0.3, z], [3.6 * Math.cos(angle), 0, 3.6 * Math.sin(angle)], [0, 1, 0], 'dorsal');
      x += 3.4 * Math.cos(angle);
      z += 3.4 * Math.sin(angle);
    }
    vane([x, 2, z], [3, 0, 0.4], [0, -4, 0], 'tail');
    return;
  }
  section(head, 0, 0, length, height, width, 5, 8);
  section(end, 0, 0, root, height * (cat ? 0.72 : 0.51), width * 0.56, 13, 3);
  if (pike || cat) {
    const snout = pike ? 4 : 1.55;
    block(-snout, -0.45, 0, snout, 1.5, hw * 0.84, 3);
    block(-snout - 0.35, -1.7, 0, snout + 0.35, 0.65, hw * 0.89, 5);
    block(-snout + 0.3, -1.28, 0, snout, 0.27, hw * 0.8, 0);
  }
  const heightFin = height * (o.shape === 'sail' ? 0.85 : 0.55);
  if (id === 'burbot') whisker(-1.5, -1.7, 0, -0.8, -3.3, 0, 0.5, 5);
  for (const sign of [-1, 1]) {
    const z = sign * (width * 0.5 - 0.2);
    vane([head + 0.45, 0, z], [4.4, -0.54, 0], [1.5, -height * 0.42, sign * 2.7], 'side');
    vane([end - 3.1, -height * 0.45, sign * 0.72], [2.5, 0, 0], [1.1, -1.7, sign * 0.6], ['222', '33.']);
    if (is('vine_catfish', 'christmas_carp', 'void_koi', 'magma_carp')) {
      const from = cat ? -1.25 : 0.12,
        dy = cat ? -3.2 : -1.9,
        c = id === 'void_koi' ? 8 : cat ? 2 : 3;
      whisker(from, -1.5, sign * hw * 0.32, -1, dy, sign * 1.8, 0.38, c);
      if (cat) {
        whisker(from - 1, dy - 1.5, sign * (hw * 0.32 + 1.8), 2.6, -1.4, sign * 1.75, 0.48, 8);
        whisker(-0.5, -1, sign * hw * 0.35, 2.4, -1.5, sign * 3.35, 0.42, 7);
        vane(
          [from + 0.6, dy - 2.7, sign * (hw * 0.32 + 3.1)],
          [2.5, -0.4, 0],
          [0, -1.6, sign * 0.55],
          ['888', '.79'],
        );
      }
    }
  }
  const finHeight = height * (bigHead ? 0.94 : 1.21);
  vane([tail - 0.44, finHeight * 0.5, 0], [id === 'void_koi' ? 8 : 5, 0, 0.5], [0, -finHeight, 0], 'tail');
  const base = pike ? end - 4 : head + length * 0.23;
  vane(
    [base, height * 0.5 + heightFin - 0.18, 0],
    [cat || o.shape === 'sail' ? length * 0.85 : 5, 0, 0],
    [0, -heightFin, 0],
    'dorsal',
  );
  if (id === 'mossback') {
    for (const [x, y] of [
      [6, 1],
      [9, 2],
      [11, 1],
    ])
      block(x, 3.5 + y * 0.5, 0.4, 2, y, 2, 8);
    vane([8, 8, 1.4], [5, 0, 0], [0, -3, 0], ['...99', '89.8.', '.88..', '..8..']);
  }
  if (id === 'lanternling') {
    whisker(5, 2, 0, -1, 3, 0, 0.45, 2);
    whisker(4, 5, 0, -4, 0, 0, 0.45, 2);
    block(-1, 4, 0, 2, 2, 2, 9);
  }
  if (id === 'phantom_tuna') for (let x = 0; x < 3; x++) block(end + 1 + x, 2.3, 0, 0.7, 1, 0.52, 8);
  if (id === 'precooked_trout') vane([head + 3, 4.8, 1.4], [4, 0, 0], [0, -2.4, 0], ['..99', '999.', '.9..']);
}
