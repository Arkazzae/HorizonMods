import {artPalette} from './vanilla-art.mjs';
import {pattern, serve} from './polar.mjs';

// A dish made from what Deepwild's Crystal Caves give: a gingerbread ball that cracks open like a geode.
const ink = {
  ...artPalette,
  k: '#3d1a10',
  b: '#8c4420',
  g: '#a85828',
  G: '#d98a4a',
  i: '#ecdac6',
  v: '#64479e',
  V: '#8d6acc',
  w: '#fecbe6',
  W: '#fffdf0',
  r: '#ab3f63',
  R: '#e27c92',
  h: '#c47719',
  H: '#f2bb48',
};
const arts = {
  geode_cookie: `
.....kkkkkk.....
...kkgGGggkkk...
..kgGiiiiiigbk..
..kGiivVvViigk..
.kgiivVwwVviibk.
.kGivVwWWwrRibk.
.kgihHwWWwrRibk.
.kGihHhWwrRrigk.
.kgiihHhwRriibk.
..kgiihhrriigk..
..kbgiiiiiigbk..
...kbbggggbbk...
....kkbbbbkk....
......kkkk......
`,
};
// Sugar crystals: a lit edge, a flat face and an edge in shadow.
const facets = `
2334311233421123
2334311233421123
2344311223421124
1344321223431124
1334321223431223
1334321123432223
2334421123432123
2334421133432123
2334431233442113
2234431233442113
2234431234442112
1234331234432112
1234331244432122
1233321244332122
1233321243322123
2233321143322123`;
pattern('sugar_violet', '5d3a9a 7a5bb5 8d6acc b38ef3 cfa0f3', facets);
pattern('sugar_rose', '8c2b4e c95878 e27c92 f3a2ab fbc6c2', facets);
pattern('sugar_honey', '7d3b0d c47719 df9a2b f2bb48 fbd776', facets);
pattern('sugar_tip', 'fecbe6 fee4d6 feedae fff6d8 fffdf0', facets);
pattern(
  'geode_crust',
  '743119 8c4420 a85828 b9632d cc7a3c',
  `
2223222222223222
2232221222222332
2222222222122222
1222233222222221
2222222222322222
2223222122222232
2122222222222222
2222322223322122
2222222222222222
3222212222222322
2222222232212222
2212222222222222
2222332222222232
2222222122322222
1222222222222212
2223222222122222`,
);
pattern(
  'icing',
  'c4a68f dcc4ae ecdac6 f7ead9',
  `
2223222222322222
2232222122222232
2222232222222222
2122222222322122
2222222232222222
2223222222222232
2222122222212222
2222222322222222
2322222222232222
2222232222222212
2122222222222222
2222222122322222
2232222222222232
2222223222122222
2222222222222222
2212222222232222`,
);

// One half of the cookie, its hollow to the south. A row of `disc` is [y, half of its width].
const disc = (z, Z, mat, rows) => rows.map(([y, Y, half]) => [8 - half, y, z, 8 + half, Y, Z, mat]);
const ring = (z, Z, mat) => [
  [6, 2, z, 10, 3, Z, mat],
  [4, 3, z, 7, 4, Z, mat],
  [9, 3, z, 12, 4, Z, mat],
  [3, 4, z, 5, 6, Z, mat],
  [11, 4, z, 13, 6, Z, mat],
  [2, 6, z, 4, 10, Z, mat],
  [12, 6, z, 14, 10, Z, mat],
  [3, 10, z, 5, 12, Z, mat],
  [11, 10, z, 13, 12, Z, mat],
  [4, 12, z, 7, 13, Z, mat],
  [9, 12, z, 12, 13, Z, mat],
  [6, 13, z, 10, 14, Z, mat],
];
const crystal = (x, y, w, Z, hue) => [
  [x, y, 7, x + w, y + w, Z, 'sugar_' + hue],
  [x + w / 4, y + w / 4, Z, x + (3 * w) / 4, y + (3 * w) / 4, Z + 1, 'sugar_tip'],
];
const parts = {
  geode_cookie: [
    disc(4, 5, 'geode_crust', [
      [4, 5, 2],
      [5, 11, 4],
      [11, 12, 2],
    ]),
    disc(5, 7, 'geode_crust', [
      [3, 4, 3],
      [4, 6, 4],
      [6, 10, 5],
      [10, 12, 4],
      [12, 13, 3],
    ]),
    ring(7, 10, 'geode_crust'),
    // The crust breaks off ragged.
    [
      [2, 7, 10, 3, 9, 11, 'geode_crust'],
      [4, 12, 10, 6, 13, 11, 'geode_crust'],
      [9, 13, 10, 10, 14, 11, 'geode_crust'],
      [13, 6, 10, 14, 8, 11, 'geode_crust'],
      [11, 4, 10, 12, 5, 11, 'geode_crust'],
      [6, 2, 10, 8, 3, 11, 'geode_crust'],
    ],
    disc(7, 7.5, 'icing', [
      [3, 4, 2],
      [4, 6, 3],
      [6, 10, 4],
      [10, 12, 3],
      [12, 13, 2],
    ]),
    [
      [4, 6, 7.5, 5, 10, 9.5, 'icing'],
      [11, 6, 7.5, 12, 10, 9.5, 'icing'],
      [5, 10, 7.5, 6, 12, 9.5, 'icing'],
      [10, 10, 7.5, 11, 12, 9.5, 'icing'],
      [5, 4, 7.5, 6, 6, 9.5, 'icing'],
      [10, 4, 7.5, 11, 6, 9.5, 'icing'],
      [6, 12, 7.5, 10, 13, 9.5, 'icing'],
      [6, 3, 7.5, 10, 4, 9.5, 'icing'],
    ],
    crystal(6, 9, 2, 10, 'violet'),
    crystal(8, 10, 2, 9, 'violet'),
    crystal(5, 8, 1, 9, 'violet'),
    crystal(9, 7, 2, 10, 'rose'),
    crystal(9, 5, 1, 9, 'rose'),
    crystal(10, 9, 1, 9, 'rose'),
    crystal(5, 6, 2, 9, 'honey'),
    crystal(7, 4, 2, 10, 'honey'),
    crystal(7, 7, 1, 10, 'honey'),
    // Icing in a wavy line and crumbs of sugar on the outside.
    [
      [5, 9, 3.5, 7, 10, 4, 'icing'],
      [7, 8, 3.5, 9, 9, 4, 'icing'],
      [9, 9, 3.5, 11, 10, 4, 'icing'],
      [5, 6, 3.5, 7, 7, 4, 'icing'],
      [7, 5, 3.5, 9, 6, 4, 'icing'],
      [9, 6, 3.5, 11, 7, 4, 'icing'],
      [6, 7, 3.5, 7, 8, 4, 'sugar_violet'],
      [9, 7, 3.5, 10, 8, 4, 'sugar_rose'],
      [8, 10, 3.5, 9, 11, 4, 'sugar_honey'],
    ],
  ],
};
serve(ink, arts, parts);
