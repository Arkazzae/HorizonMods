import {artPalette} from './vanilla-art.mjs';
import {shapes as s} from './shapes.mjs';
import {sculpt} from './everyday.mjs';
import {swatch} from './swatches.mjs';

// Each icon uses a centered 16 x 16 grid. The first model group holds the
// vessel when present. Keep the food portions and flask lid separate.
export const polarItems = {};
export const polarTiles = {};
const rep = (part, mats) => part.map(([a, b, c, A, B, C, m]) => [a, b, c, A, B, C, mats[m] || m]);
const pieces = (m, points) =>
  points.map(([x, y, z, w = 1, h = 1, d = 1]) => [x, y, z, x + w, y + h, z + d, m]);
const ink = {
  ...artPalette,
  k: '#31232b',
  b: '#582f20',
  c: '#8d4628',
  d: '#af6233',
  e: '#ce853f',
  f: '#f4bb66',
  w: '#ffebae',
  W: '#fffbdf',
  y: '#ffba35',
  Y: '#ffe67d',
  a: '#ef8d28',
  t: '#22414c',
  T: '#326765',
  v: '#529e92',
  V: '#9bd8c3',
  u: '#334462',
  U: '#546f96',
  i: '#80b6d2',
  I: '#c0edf3',
  o: '#c7541e',
  J: '#5a314c',
  q: '#8a456b',
  Q: '#bd659a',
  x: '#f1abcf',
  N: '#8e7554',
  n: '#ba9367',
  F: '#e9cd8d',
  D: '#c07746',
  E: '#ea9661',
  H: '#ffc595',
  A: '#e1fbfe',
};
function art(id, diagram, palette = ink) {
  const rows = diagram
    .trim()
    .split('\n')
    .map((r) => r.trim());
  if (rows.length > 16 || rows.some((r) => r.length > 16 || [...r].some((c) => c !== '.' && !palette[c])))
    throw Error('check icon ' + id);
  const width = Math.max(...rows.map((r) => r.length));
  polarItems[id] = {id, rows: rows.map((r) => r.padEnd(width, '.')), palette};
}
/** Adds dishes with a palette of their own: `arts` holds their icons and `parts` their models. */
export function serve(palette, arts, parts) {
  for (const [id, diagram] of Object.entries(arts)) {
    art(id, diagram, palette);
    polarItems[id].parts = parts[id];
  }
}
art(
  'glacier_chowder',
  `
.......I......
....W...A.W...
...I...A..I...
....A..I......
..cccccccccc..
.cdfefdddeedc.
cdwwWgGoyFwfdc
cegGfwyYwwTGec
cDdeffffffedDc
.bcdddeeddccb.
.bcdddddcccb..
..bcddccccbb..
...bbcccbbb...
.....bbbb.....
`,
);
art(
  'polar_pierogi',
  `
......nnn.....
.....nwwwF....
....nWWFwFn...
...nFwTGFFn...
..nnnnnNNnnn..
.nwwFFnnwWwFn.
nWWwGfNWwwFFnN
nwwGffNwGFffNN
bnnffNNgffnNNb
cffffeeffeeddc
.bcdddddddccb.
...bbbbbbbb...
`,
);
art(
  'echo_blossom_tea',
  `
.....w.......
...W..W..w...
..I...w..I...
...W.........
.tttttttt....
tVvyyYyat....
tVvvvaaTtttt.
tVvvvTTTtTtTt
tVvTfTTTt..Tt
tvTfYfTTt..Tt
tvTTfTTTtttTt
tTvvTTTttttt.
.ttTTTttt....
..bbbbbb.....
`,
);
art(
  'frost_bun',
  `
.....bbbb.....
...befwffeb...
..efWwQQwwfb..
.bfwQxqJqWFfb.
.efeJqQJqeffd.
bfewWqqqWwdfdb
bdeffWwwfeeedb
bccdeeeeddcdcb
.bccddddccccb.
..bbccccccbb..
....bbbbbb....
`,
);
art(
  'ice_pancakes',
  `
......IA......
....IiWAIi....
...efaIAifdb..
..ewfffYwiieb.
.bdfffeeedUidb
.bcccddccccUb.
.efwfFFFFefib.
.bcddeedccUib.
.efwffFefeebb.
.bccddddcccb..
cFeffeeeffeedc
.bcdddddddccb.
...bbbbbbbb...
`,
);
art(
  'polar_sorbet',
  `
.......l.VV...
.....GlGVg....
.....uAAu.....
....uAIIiiu...
..uuiuIiuuYfb.
.uAAVuuuYWWYfb
uAVVvTtfwYYyeb
bvvTTTtfeeeedb
ceeffffffeeddc
.bdddddddcccb.
.bccddddcccb..
..bbccccccb...
....bbbbbb....
`,
);
art(
  'candied_fan',
  `
.....bbbbb.....
...bbffwwfbb...
..bfwWWfffwfb..
.bfwyeaaayaefb.
bfwyaoaeoaayefb
befaoayoyaoaefb
.bdoeooaoooedb.
..bcoaoeoaccb..
...bcdoyodcb...
....bccdccb....
.....bcdcbb....
......bbb......
`,
);
art(
  'echo_candy',
  `
......kkkk......
.k..ktVWWvtk..k.
kvkktvVyYvtTkkvk
kVtkVWYytVWktTtk
ktTkVYYytVktTvtk
.kttVyytVWttttk.
kTtkVytVVttktVtk
kvkkttVVvtttkkvk
.k..kttttttk..k.
......kkkk......
`,
);
art(
  'expedition_flask',
  `
...bbbbbb...
..bEHEDDdb..
..bDDDDdcb..
...kUIUuk...
..bHEEDDDb..
.bEDDDDDdcb.
.bvTTTTTttbk
.bvVtVTvttbD
.bvTVAVTttbc
.bvVtVTvttbc
.btTTTTtttbk
.bEEEEddccb.
.bDddddcccb.
.bbccccccbb.
..bbbbbbbb..
`,
);

export function pattern(name, pal, rows) {
  const colors = pal.split(' ').map((v) => '#' + v);
  const line = rows.trim().split(/\s+/);
  const data = Array.from({length: 256}, (_, i) => {
    let r = line[(i >> 4) % line.length];
    return colors[parseInt(r[(i % 16) % r.length], 16)];
  });
  if (data.some((c) => !c)) throw Error(name);
  polarTiles[name] = data;
}
pattern(
  'chowder',
  'aa5823 d47a2c e89836 f4ae4c f9c560 fadd91 ffefbf fff9da 566e35 809640 ff7926 eb5b1b ffe46a',
  `
1122112221211112
1223312233322121
1222344333333321
2133544483345332
2234638775943321
123566876543aa42
222445534665b332
2239933cc6543352
2338944c43337752
2255453833467742
234aa44983564432
223bb45543343331
1234553366654322
1213334444433321
1222211222332121
1112211221111211`,
);
pattern(
  'cup',
  '112b33 163942 204c50 2c6363 39796e 4b9484 86bba0',
  `
3455533444344444
3455444334434443
2344334333443343
2343433333333433
2343333233334333
2343333223323323
2333332222332222
2332322223222232
1233222212221222
1122221212122121
0112111111211111
0010111001001011`,
);
pattern(
  'honey',
  '753218 a44a18 cb6719 df871b f2a123 ffc03d ffdf76 fff4ae',
  `
1233312234321222
2354446543255532
3466565334564543
4455545554323355
3456544354463455
2343334433322233
1232122333322122
1221120211121110`,
);
pattern(
  'sugarice',
  '315079 42628d 557ea5 71a6c4 96cbda b8e9eb d9f7f3 f7fff4',
  `
3455644333455545
4455334545543445
3244356654343544
4345344545534554
4333435354334433
3334233433243322
2133222322232232
1112211121111221`,
);
pattern(
  'copper',
  '582e28 76422e 9a4f32 b76843 d18053 ee9c6d ffc291 ffe2b1',
  `
2345654323455354
3456765434456455
3345654344345434
2344554343444334
2334343333434333
1234322323343222
2233322222233211
1111211111111111`,
);
pattern(
  'tin_band',
  '31323c 454450 656471 919298 c3c3bc ebe8d5',
  `
2234453322344334
2345443233344333
1234322212322323
0111221101111111`,
);
pattern(
  'frosting',
  '92a6c3 bac9d5 d5dee2 eeead9 fff8de fffdee',
  `
3344443554433444
2445343444454434
2334434543344333
1223332233322332`,
);
pattern(
  'jam_dark',
  '461938 602144 792344 903354 ad4764 c66681 e899a2',
  `
24553223542334
23444325433332
12433211234443
01212321223321`,
);
const px = (c) => 'pixel_' + c;
polarTiles.coffee = swatch('pixel_b');
const dots = (c, positions) => pieces(px(c), positions);
const artshapes = (rows, x, y, z, offset, layer = 'xy') =>
  rows.flatMap((r, j) =>
    [...r].flatMap((c, i) =>
      c === '.'
        ? []
        : [
            layer === 'xy'
              ? [x + i, y - j - 1, z, x + i + 1, y - j, z + offset, px(c)]
              : [x + i, y, z + j, x + i + 1, y + offset, z + j + 1, px(c)],
          ],
    ),
  );

// Wooden soup bowl from the current mod. The broth is a continuous top surface.
polarItems.glacier_chowder.parts = [
  s.bowl_soup,
  [
    [4, 5, 3, 12, 6, 13, 'chowder'],
    [3, 5, 4, 4, 6, 12, 'chowder'],
    [12, 5, 4, 13, 6, 12, 'chowder'],
    ...dots('w', [
      [7, 6, 4, 2, 0.34, 1],
      [9, 6, 6, 1, 0.26, 2],
      [11, 6, 8, 1, 0.28, 2],
    ]),
    ...dots('l', [
      [6, 6, 5, 1, 0.32, 1],
      [8, 6, 9, 1, 0.38, 1],
    ]),
    ...dots('a', [
      [5, 6, 10, 2, 0.27, 1],
      [11, 6, 5, 1, 0.28, 1],
    ]),
    ...dots('Y', [
      [7, 6, 7, 1, 0.44, 1],
      [8, 6, 7, 1, 0.24, 1],
      [7, 6, 8, 1, 0.28, 1],
    ]),
  ],
];
const dumpling = ([x, y, z], i) => [
  ...s.pierog.map(([a, b, c, A, B, C, m]) => [
    a * 0.75 + x + 2,
    b + y,
    c * 0.8 + z + 1,
    A * 0.75 + x + 2,
    B + y,
    C * 0.8 + z + 1,
    m,
  ]),
  ...dots(i === 0 ? 'l' : 'T', [[7.35 + x, 10 + y, 6.6 + z, 0.92, 0.19, 0.85]]),
  ...dots(i === 0 ? 'G' : 'v', [[8.2 + x, 9 + y, 7.53 + z, 0.86, 0.27, 0.68]]),
];
polarItems.polar_pierogi.parts = [
  s.plate,
  ...[
    [-3, -4, 2],
    [3, -4, 2],
    [0, -4, -3],
  ].map(dumpling),
];
polarItems.echo_blossom_tea.parts = [
  [
    ...rep(s.mug_tea.slice(0, 8), {olive: 'cup'}),
    ...artshapes(['..y..', '.vYv.', 'vYzYv', '.vYv.', '..y..'], 5.5, 8.5, 12, 0.06),
    ...pieces('pine', [
      [4, 9.23, 3.98, 8, 0.78, 1.04],
      [4, 9.23, 10.98, 8, 0.78, 1.04],
      [3.98, 9.23, 5, 1.04, 0.78, 6],
      [10.98, 9.23, 5, 1.04, 0.78, 6],
    ]),
  ],
  [
    [5, 8, 5, 11, 9, 11, 'honey'],
    ...artshapes(['..T', 'vT.', '.g.'], 6, 9, 6, 0.12, 'xz'),
    ...dots('Y', [[9, 9, 8, 0.8, 0.2, 0.9]]),
  ],
];
// The bun's darker base, baked crown, icing and berry filling use the same grids as the garden foods.
const round = (x, z) =>
  Math.max(Math.abs(x - 7.5), Math.abs(z - 7.5)) + 0.5 * Math.min(Math.abs(x - 7.5), Math.abs(z - 7.5));
const bun = sculpt((x, y, z) => {
  let d = round(x, z);
  if (y > 6 || d > [5.4, 6.5, 6.9, 6.9, 6.5, 5.9, 4.35][y]) return;
  if (y === 0) return 'bread_crust';
  if (y === 1) return 'roll_crust';
  if (y === 2) return 'loaf_gold';
  if (y === 6 && d < 2.8) return 'jam_dark';
  return y === 5 || y === 6 ? 'bun' : (x * 3 + z) % 8 === 0 ? 'bun' : 'loaf_gold';
});
polarItems.frost_bun.parts = [
  [],
  [
    ...bun,
    ...artshapes(
      ['.WW..W..', 'W..Q...W', '..qJxJ..', '.WJqJq.W', '..qRJJ..', '.W..q.W.', '..WW..W.'],
      4,
      7,
      4,
      0.41,
      'xz',
    ).filter(([x, y, z]) => round(x, z) < 4.35),
    ...pieces('frosting', [
      [5, 6, 12, 2, 0.28, 1],
      [7, 6, 12, 1, 0.26, 1],
      [11, 6, 10, 2, 0.3, 1],
      [3, 6, 7, 1, 0.42, 2],
      [7, 6, 3, 2, 0.35, 1],
    ]),
  ],
];
// Three thin pancakes. Pale crumb and toasted edges remain visible below the glaze.
const pancakes = [];
for (let j = 0; j < 3; j++) {
  let y = 2 + j * 2;
  for (let [x, z, w, d] of [
    [6, 3, 4, 10],
    [4, 4, 2, 8],
    [10, 4, 2, 8],
    [3, 6, 1, 4],
    [12, 6, 1, 4],
  ]) {
    let X = x + (j === 1 ? 1 : 0),
      Z = z + (j === 2 ? 1 : 0);
    pancakes.push(
      [X, y, Z, X + w, y + 1, Z + d, 'pancake_in'],
      [X, y + 1, Z, X + w, y + 2, Z + d, 'pancake'],
    );
  }
}
polarItems.ice_pancakes.parts = [
  s.plate,
  [
    ...pancakes,
    ...rep(
      s.pancake_0.filter((a) => a[1] === 8),
      {syrup: 'sugarice'},
    ),
    ...pieces('sugarice', [
      [6, 8, 13, 1, 0.9, 1],
      [6, 5.2, 14, 1, 3.7, 0.45],
      [12, 8, 7, 1, 0.86, 1],
      [13, 6.05, 7, 0.5, 2.81, 1],
      [9, 8, 11, 1, 0.86, 1],
    ]),
    ...artshapes(['..I..', '.iWi.', 'IWWWI', '.iWi.', '..I..'], 6, 9, 6, 0.34, 'xz'),
  ],
];
function scoop(x, y, z, colors) {
  return sculpt((i, j, k) => {
    let a = Math.abs(i + 0.5 - x),
      b = Math.abs(k + 0.5 - z),
      c = j - y;
    if (c < 0 || c > 3 || a > 2 || b > 2 || a + b > [4, 3, 3, 1][c]) return;
    if (c === 2 && a + b === 3 && i < x) return px(colors[3]);
    if (c === 2 && b <= 1 && i === Math.floor(x) - 1) return px('W');
    return px(colors[c]);
  });
}
polarItems.polar_sorbet.parts = [
  s.bowl_soup,
  [
    ...rep(s.bowl_soup_top, {broth: 'sugarice'}),
    ...scoop(5.5, 6, 9.5, 'TvvV'),
    ...scoop(10.5, 6, 9.5, 'ayYz'),
    ...scoop(8.5, 7, 4.5, 'UiII'),
    ...pieces('sugarice', [
      [6, 6, 4, 5, 1, 3],
      [7, 6, 3, 3, 1, 1],
    ]),
    ...dots('W', [
      [4, 10, 9, 1, 0.26, 1],
      [10, 10, 10, 1, 0.25, 1],
    ]),
    ...dots('g', [[8, 11, 4]]),
    ...dots('l', [
      [9, 11, 4, 2, 1, 1],
      [6, 11, 4, 2, 1, 1],
    ]),
    ...dots('L', [
      [10, 12, 4, 1, 1, 1],
      [6, 12, 4],
    ]),
  ],
];
const fanTop = [
  '.....ccc.....',
  '....cdddc....',
  '...cdoaodc...',
  '..ccoeoeocc..',
  '..coyaoyaoc..',
  '.coyoayaoyoc.',
  'cfoayeoeyaofc',
  'cfaayeoeaayfc',
  'cfeyyyoyyyefc',
  '.cfeffeffefc.',
  '..cwwfwfwwc..',
  '...cfwwwfc...',
  '.....cfc.....',
];
const fanBase = sculpt((x, y, z) => {
  let c = fanTop[z - 1]?.[x - 1];
  if (y !== 6 || !c || c === '.') return;
  return c === 'c' ? 'roll_crust' : 'honey';
});
polarItems.candied_fan.parts = [
  [],
  [
    ...fanBase,
    ...artshapes(fanTop, 1, 7, 1, 0.66, 'xz'),
    ...dots('z', [
      [5, 7.66, 11, 0.7, 0.25, 0.7],
      [8, 7.66, 9, 0.8, 0.25, 0.8],
      [4, 7.66, 7, 0.67, 0.2, 0.66],
      [9, 7.66, 6, 0.72, 0.24, 0.71],
    ]),
  ],
];
const mint = sculpt((x, y, z) => {
  let dx = Math.abs(x - 7.5),
    dy = Math.abs(y - 7.5),
    dz = Math.abs(z - 7.5);
  if (dx < 3 && dy < 3 && dz < 2 && dx + dy + dz < 6 && dx + dy < 5) {
    const stripe = (x + y + 18) % 5;
    return px(stripe < 2 ? 'V' : stripe === 2 ? 'T' : 't');
  }
  if (dx > 2.5 && dx <= 4.5 && dy < 1 && dz < 1) return px('T');
  if (dx > 4.5 && dx <= 7.5 && dy <= dx - 4 && dz < 1) {
    if (dx === 7.5 && dy < 1) return;
    return px(y === 8 || y === 5 ? 'V' : y === 7 ? 't' : 'T');
  }
});
polarItems.echo_candy.parts = [
  [],
  [...mint, ...artshapes(['..y..', '.yYy.', 'yYzYy', '.yYy.', '..y..'], 5.5, 10.5, 10, 0.08)],
];
const flask = [],
  lid = [];
function ring(parts, y, h, w, m, border = 1) {
  const l = 8 - w / 2,
    r = 8 + w / 2;
  parts.push(
    [l + border, y, l, r - border, y + h, r, m],
    [l, y, l + border, l + border, y + h, r - border, m],
    [r - border, y, l + border, r, y + h, r - border, m],
  );
}
for (let [y, h, w, m] of [
  [0, 1, 7, 'leather'],
  [1, 1, 8, 'copper'],
  [2, 1, 8, 'roll_crust'],
  [3, 6, 8, 'cup'],
  [9, 1, 8, 'leather'],
  [10, 1, 8, 'copper'],
  [11, 1, 7, 'tin_band'],
  [12, 1, 6, 'tin_band'],
])
  ring(flask, y, h, w, m);
ring(lid, 13, 1, 7, 'roll_crust');
ring(lid, 14, 1.4, 7, 'copper');
ring(lid, 15.4, 0.6, 6, 'copper');
flask.push(
  ...artshapes(['v.I.v', '.VIV.', 'IIWII', '.VIV.', 'v.I.v'], 5.5, 8.5, 12, 0.09),
  ...pieces('leather', [
    [12, 9, 7, 2, 1, 2],
    [13, 3, 7, 1, 6, 2],
    [12, 2, 7, 2, 1, 2],
  ]),
  [6, 13, 6, 10, 13.01, 10, 'coffee'],
  ...pieces('copper', [
    [12.45, 8.95, 9, 1, 1, 0.18],
    [12.45, 2, 9, 1, 1, 0.18],
  ]),
  ...dots('f', [
    [5, 9, 12, 1, 1, 0.09],
    [10, 9, 12, 1, 1, 0.09],
  ]),
);
polarItems.expedition_flask.parts = [flask, lid];
