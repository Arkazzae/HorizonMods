// Fishing HUD textures. Match MCC paint::panel's viewport and view::LAMPS.
// Each layer is a native-size transparent pixel buffer, shared with the PNG exporter.
const fishingScenes = [
  [
    'overworld',
    'Overworld · Woda',
    '78e4dc 43b6ca 258fac 176a90 124c72 10355b 0b2746 081e36',
    '301b17 704021 a26230 c98943 f1b970',
  ],
  [
    'nether',
    'Nether · Lawa',
    'ffd463 ff9a30 eb6422 c73b1b a1231c 741a20 451824 271321',
    '130e19 342234 534255 775060 e79453',
  ],
  [
    'end_void',
    'End · Pustka',
    '684380 50346e 422964 352153 291943 201634 170e28 100d1c',
    '100f21 312147 594372 846099 ddb3e2',
  ],
  [
    'end_water',
    'End · Woda na wyspie',
    '98ece3 62bfcf 448bb3 40649e 3d4985 343672 272657 17193d',
    '19142c 48305a 714c79 9c6e9a e3b6d2',
  ],
  [
    'brood_warrens',
    'Wylęgarnia · Kwas',
    'e2f06a b9cc34 93a724 6f8220 52631f 3b471f 2a2f20 1c1b1f',
    '1f1328 4a3a34 8f7b62 b7a284 f0e2bc',
  ],
];
// The bulbs from MCC paint::lamps: slack, green, yellow and red, each off and lit.
const lampSize = [6, 7];
const fishingLamps = ['3f8fe0 bfe4ff', '2fae58 b6ffca', 'e8a02a fff0b0', 'e0303a ffc0b8'].flatMap((inks) => {
  const [glass, core] = inks.split(' ').map((c) => '#' + c);
  return [false, true].map((lit) => {
    const rows = lit
      ? ['..00..', '122221', '123321', '123321', '122221', '112211', '.1111.']
      : ['..00..', '122221', '132221', '122221', '122221', '112211', '.1111.'];
    const colors = ['#16301f', '#120d10', lit ? glass : shadeHex(glass, 0.34), lit ? core : shadeHex(glass, 0.6)];
    return rows.flatMap((row) => [...row].map((c) => (c === '.' ? null : colors[+c])));
  });
});
const lampLeft = (i) => Math.round(8 + 14.2 * (i + 0.5)) - 3;
const lampBand = (i) => [0.18, 0.74, 0.88].filter((edge) => (i + 0.4) * 0.055 >= edge).length;
// Half the height of the fish above and below its middle, from the nose (0) to the tail (1).
function fishOutline(q, height) {
  const body = q < 0.8 ? Math.sin(Math.PI * (q / 0.84) ** 0.72) : 0;
  const tail = q > 0.74 ? (q - 0.74) / 0.26 : 0;
  const down = Math.max(height * 0.5 * body, tail * height * 0.52, 1);
  const fin = q > 0.34 && q < 0.58 ? Math.max(0, height * 0.2 * (1 - Math.abs(q - 0.46) * 8)) : 0;
  return [down + fin, down];
}
function fishingHud(d) {
  const [, , bands, frame] = fishingScenes[d];
  const colors = (s) => s.split(' ').map((c) => '#' + c);
  const p = colors(bands),
    wood = colors(frame),
    rand = rnd(291 + d * 17),
    r = (n) => Math.floor(rand() * n);
  const blank = () => Array(300 * 94).fill(null),
    background = blank(),
    border = blank(),
    action = blank();
  const lava = d === 1,
    voidSea = d === 2;
  let target = background;
  function box(x, y, w, h, c) {
    for (let i = y; i < y + h; i++)
      for (let j = x; j < x + w; j++) {
        if (j >= 0 && j < 300 && i >= 0 && i < 94) target[i * 300 + j] = c;
      }
  }
  const dot = (x, y, c) => box(x, y, 1, 1, c);
  function stamp(x, y, rows, inks) {
    rows.forEach((s, j) =>
      [...s].forEach((a, i) => {
        if (a !== '.') dot(x + i, y + j, inks[+a]);
      }),
    );
  }
  const bayer = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
  for (let y = 0; y < 76; y++)
    for (let x = 0; x < 288; x++) {
      let t = y / 16 + 0.65 + 0.09 * Math.sin(x * 0.09);
      if (!voidSea)
        for (const sun of [23, 100, 191, 249]) {
          const ray = x - sun - y * 0.38;
          if (Math.abs(ray) < 5 + y * 0.1 || (ray > 12 && ray < 17)) t -= 0.84 * (1 - y / 82);
        }
      const a = clamp(Math.floor(t + (bayer[(x % 4) + 4 * (y % 4)] + 0.5) / 16), 0, 6);
      dot(x + 6, y + 12, p[a]);
    }
  if (!voidSea) {
    for (let i = 0; i < 90; i++) box(6 + r(283), 12 + r(8), 2 + r(11), 1, p[r(2)]);
    for (let i = 0; i < 65; i++) box(10 + r(279), 22 + r(51), 1 + r(2), 1, p[1 + r(2)]);
  }
  if (d === 2 || d === 3) {
    for (let i = 0; i < 86; i++) {
      const x = 7 + r(286),
        y = 14 + r(69);
      const c = ['#b77ada', '#9a87da', '#e5bdff', '#74cec9'][r(4)];
      dot(x, y, c);
      if (i % 11 === 0) {
        box(x - 2, y, 5, 1, c);
        box(x, y - 2, 1, 5, c);
        dot(x, y, '#fffed9');
      }
    }
  }
  if (!voidSea) {
    for (let x = 6; x < 294; x += 4) {
      let y = Math.round(75 + 4 * Math.sin(x * 0.103) + 3 * Math.cos(x * 0.054) + r(4));
      box(x, y, 4, 88 - y, p[5]);
      y += 6 + r(3);
      box(x, y, 4, Math.max(1, 88 - y), p[7]);
      box(x, y, 4, 1, p[4]);
    }
  }
  if (d === 0) {
    for (const x of [11, 16, 19, 25, 48, 53, 102, 108, 197, 225, 249, 257, 261, 274, 282, 286, 291]) {
      const h = 7 + r(19) + (x < 30 || x > 273 ? 9 : 0);
      for (let j = 0; j < h; j++) {
        const a = x + Math.round(1.7 * Math.sin(j / 4 + x)),
          y = 85 - j;
        box(a, y, 2, 1, '#0b4051');
        if (j % 4 === 0) box(a + (j % 8 === 0 ? -2 : 1), y - 2, 3, 3, '#12605d');
        if (j % 3 !== 0) dot(a, y, '#238875');
      }
    }
    stamp(
      213,
      69,
      [
        '.00000000000000.',
        '0433444443333320',
        '0332222222222210',
        '0111111111111110',
        '0000000550000000',
        '0321110550111120',
        '0322220440222120',
        '0321111001111120',
        '0221111111111120',
        '0000000000000000',
      ],
      colors('101e2d 58412c 805537 a16e39 ce954c ffda7e'),
    );
    for (const [x, y] of [
      [41, 58],
      [215, 61],
      [222, 52],
      [226, 45],
      [116, 66],
      [273, 40],
    ])
      stamp(x, y, ['.0.', '1.0', '.0.'], colors('51bad4 c6fff9'));
  } else if (lava) {
    for (const x of [6, 12, 16, 24, 30, 36, 64, 70, 102, 208, 215, 221, 245, 268, 274, 280, 287, 292]) {
      const y = 70 + r(14) - (x < 30 || x > 265 ? r(30) : 0);
      box(x, y, 6, 88 - y, p[7]);
      box(x, y, 2, 85 - y, '#542438');
      box(x, y, 6, 2, p[5]);
      box(x, y, 5, 1, p[2]);
      for (let j = 0; j < 4; j++) box(x + r(4), y + 2 + r(8), 2, 1, p[6]);
    }
    for (const x of [19, 58, 98, 227, 249, 278]) {
      const y = 80 - r(11);
      stamp(x, y, ['..0..', '..10.', '.210.', '02120', '01210', '.000.'], colors('b53521 ff831e ffe376'));
    }
    for (let i = 0; i < 40; i++) box(8 + r(282), 19 + r(55), 1, 1 + r(2), r(2) ? '#ffb342' : '#ffe987');
  } else if (d === 4) {
    // Folds of flesh with eggs on them, sinews from above and bubbles.
    const flesh = colors('1d1426 32203f 4a3059 654477 86609a');
    for (let x = 6; x < 294; x += 3) {
      const y = Math.round(76 + 4 * Math.sin(x * 0.075) + 3 * Math.cos(x * 0.031) - 9 * clamp((44 - Math.min(x - 6, 293 - x)) / 16, 0, 1) + r(2));
      box(x, y, 3, 88 - y, flesh[1]);
      box(x, y, 3, 3 + r(3), flesh[2]);
      box(x, y, 3, 1, flesh[3 + r(2)]);
      if (r(3) === 0) box(x, y + 6 + r(4), 2, 2, flesh[0]);
    }
    for (const [x, long] of [[13, 34], [22, 21], [57, 13], [243, 15], [271, 38], [283, 25], [288, 14]]) {
      for (let j = 0; j < long; j++) {
        const a = x + Math.round(1.4 * Math.sin(j / 6 + x));
        box(a, 12 + j, 3, 1, flesh[j % 7 === 3 ? 3 : 2]);
        dot(a, 12 + j, flesh[1]);
      }
      stamp(x - 1, 11 + long, ['.010.', '01210', '01320', '.010.'], colors('32203f 86a01c d4ee48 f8ffb4'));
    }
    const egg = ['..000..', '.03320.', '0344320', '0335320', '0322210', '.01110.'];
    for (const [x, y] of [[9, 63], [17, 66], [28, 69], [104, 74], [112, 76], [206, 73], [259, 66], [268, 62], [277, 63], [285, 60]])
      stamp(x, y, egg, colors('3a2744 8a7568 b59f84 d9c7a2 f4e9c8 c4dc3a'));
    for (let i = 0; i < 46; i++) box(8 + r(282), 17 + r(56), 1 + r(2), 1 + r(2), ['#d9ea5e', '#f3fba6', '#a9bf2c'][r(3)]);
  } else {
    // Chorus branches and suspended shelves of end stone.
    for (const [x, y, w] of voidSea
      ? [
          [6, 53, 42],
          [71, 74, 22],
          [207, 24, 18],
          [236, 64, 25],
          [269, 44, 25],
        ]
      : [
          [7, 69, 34],
          [238, 72, 23],
          [271, 61, 23],
        ]) {
      const a = colors('352343 605068 927e86 c4ad92 ead699 fff4c3');
      for (let i = 0; i < w; i += 3) {
        const h = 3 + Math.floor(Math.sin((i / w) * Math.PI) * w * 0.3) + r(4);
        box(x + i, y, 3, h, a[1 + r(2)]);
        box(x + i, y, 3, 3 + r(3), a[3]);
        box(x + i, y, 3, 1 + r(2), a[4 + r(2)]);
      }
      if (w > 21) {
        const k = x + Math.floor(w / 2);
        box(k, y - 15, 3, 15, '#352045');
        box(k - 6, y - 9, 8, 3, '#352045');
        box(k - 6, y - 13, 3, 5, '#352045');
        box(k + 1, y - 12, 1, 12, '#855586');
        for (const [u, v] of [
          [k - 1, y - 19],
          [k - 7, y - 16],
        ])
          stamp(u, v, ['.010.', '01210', '01110', '.000.'], colors('4a2959 b676b6 f1bee8'));
      }
    }
  }
  for (let i = 0; i < background.length; i++) {
    const x = i % 300,
      y = Math.floor(i / 300);
    if (x < 6 || x >= 294 || y < 12 || y >= 88) background[i] = null;
  }
  target = border;
  for (let y = 6; y < 94; y++)
    for (let x = 0; x < 300; x++) {
      const t = Math.min(x, 299 - x, y - 6, 93 - y);
      if (t > 5 || ((y === 6 || y === 93) && (x === 0 || x === 299))) continue;
      const seam = (x + 17) % 42 === 0 && x > 6 && x < 293;
      dot(x, y, wood[t === 0 || t === 5 ? 0 : seam || t === 4 ? 1 : t === 1 ? 4 : r(4) ? 2 : 3]);
    }
  for (let x = 2; x < 298; x += 3) {
    const h = 1 + r(3);
    box(x, 7 - h, 3, h, wood[2]);
    box(x, 6 - h, 3, 1, wood[3]);
  }
  // The wire of the lights droops between them.
  for (let x = 0; x < 284; x++) dot(8 + x, 7 + Math.round(2 * Math.abs(Math.sin((x / 14.2) * Math.PI))), '#16301f');
  for (const x of [1, 294])
    for (const y of [6, 88]) {
      stamp(
        x,
        y,
        ['01110', '12221', '12321', '12221', '01110'],
        [wood[0], wood[1], wood[3], ['#ffdc83', '#ff8636', '#7ae4cc', '#9dfbef', '#d4ee48'][d]],
      );
    }
  target = action;
  // A sample of what the game draws from the state of the fight.
  for (let i = 0; i < 20; i++) {
    const lamp = fishingLamps[2 * lampBand(i) + Number(i < [11, 16, 13, 8, 12][d])];
    lamp.forEach((c, k) => {
      if (c) dot(lampLeft(i) + (k % lampSize[0]), 7 + Math.floor(k / lampSize[0]), c);
    });
  }
  const fx = [159, 175, 148, 133, 152][d],
    fy = [51, 48, 53, 51, 50][d],
    ink = '#070d1d';
  for (let x = 30; x < fx; x++)
    dot(
      x,
      Math.round(12 + ((fy - 12) * (x - 30)) / (fx - 30) + Math.sin((Math.PI * (x - 30)) / (fx - 30)) * 8),
      '#f4f8fb',
    );
  const rim = ['#2f6474', '#76371f', '#514169', '#445374', '#6c7a24'][d],
    pale = ['#17313d', '#331a18', '#241e34', '#1e263a', '#262b14'][d];
  for (let i = 0; i < 41; i++) {
    const q = i / 40,
      [up, down] = fishOutline(q, 14);
    const middle = fy + Math.sin(q * 4.2 - 1) * q * 2.8;
    const top = Math.round(middle - up),
      bottom = Math.max(top + 1, Math.round(middle + down)),
      fork = Math.max(0, (q - 0.88) / 0.12) * 4.2;
    box(fx + i, top, 1, bottom - top, ink);
    if (q < 0.7 && bottom - top > 5) {
      const belly = Math.round((bottom - top) * 0.28);
      box(fx + i, bottom - belly, 1, belly, pale);
    }
    if (q > 0.8 && i % 2 === 0) box(fx + i, top, 1, bottom - top, pale);
    if (i === 10) box(fx + i, Math.round(middle - 3), 1, 7, rim);
    const along = (q - 0.32) / 0.16;
    if (along >= 0 && along <= 1)
      box(fx + i, Math.round(middle + 1.1 + along * 2.2), 1, 1 + Math.round((1 - along) * 2.2), rim);
    box(fx + i, top, 1, 1, rim);
    if (fork >= 1)
      for (let y = Math.round(middle - fork); y < Math.round(middle + fork); y++) dot(fx + i, y, null);
  }
  box(fx + 5, fy - 2, 2, 2, '#ffe9ab');
  for (const [x, y] of [
    [0, -6],
    [5, -12],
    [4, -17],
    [9, -19],
  ])
    box(fx + x, fy + y, 2, 2, p[0]);
  return { background, border, action, preview: background.map((c, i) => action[i] || border[i] || c) };
}
