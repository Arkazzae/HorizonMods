import {artPalette} from './vanilla-art.mjs';
import {polarItems} from './polar.mjs';
import {shapes} from './shapes.mjs';

// Dishes made from what Deepwild's Fern Gardens give. They join the polar dishes.
const ink = {
  ...artPalette,
  K: '#152a24',
  C: '#136164',
  D: '#258581',
  E: '#55bda3',
  F: '#b4f7cf',
  Z: '#784028',
};
const arts = {
  fern_rolls: `
....gggg......
..gglwwfg.ggg.
.gLwSSpfgglLgg
glWPsRswgwwfgK
glwsssffgSsfgK
GgfffeglgsSfgK
gGglGggglwwegK
gGgGlgKggggggK
KgGggKKgGlggKK
.KKKKKggGgKgK.
.....KKggKKK..
.......KK.....
`,
  snatcher_juice: `
.....bbbb.....
.....ceeb.....
....uIIIiu....
....uUiiUu....
.....uIiu.....
....uiWiiu....
...uWWiIIiu...
..uIfyYYyafu..
.uiWyOaaOosiu.
.uIsSOOsRssUu.
.uiSssRmsRmUu.
.uUmmRrssrriu.
..uiRrrrrrUu..
...uUiIIiUu...
....uuuuuu....
`,
  stuffed_cap: `
......g..gg.....
....ggLgglGg....
....glLfSLGbb...
..bcffwPSSlfcb..
.bdefRssflYwfdc.
bdeefGfSSwffedcb
bcdeeffffffedccb
cbbccdeeeedccbbc
dcbcccddddccbbcd
edbbccccccccbbde
.cdbbbbbbbbbbdc.
..cdefffffffec..
...bcccdddccb...
....bbbbbbbb....
`,
};
const parts = {
  fern_rolls: [
    shapes.plate,
    ...[
      [3, 3],
      [9, 3],
      [3, 9],
      [9, 9],
    ].map(([x, z]) => [
      [x, 2, z, x + 4, 6, z + 4, 'vine'],
      [x, 6, z, x + 4, 7, z + 4, 'leaf'],
      [x + 1, 7, z, x + 3, 8, z + 4, 'pixel_f'],
      [x, 7, z + 1, x + 4, 8, z + 3, 'fish_flesh'],
      [x + 1, 8, z + 1, x + 3, 9, z + 3, 'pixel_S'],
      [x + 3, 7, z + 3, x + 4, 9, z + 4, 'leaf'],
      [x + 2, 4, z + 4, x + 3, 6, z + 4.03, 'leaf'],
    ]),
  ],
  snatcher_juice: [
    [
      ...shapes.syrup_glass.slice(0, 1),
      [5, 7, 5, 11, 8, 11, 'glass'],
      [6, 8, 6, 10, 10, 10, 'glass'],
      [6, 10, 6, 10, 11, 10, 'glass'],
    ],
    [
      [4, 1, 4, 12, 6, 12, 'apple_skin'],
      [3.98, 1.1, 10.96, 5, 5.92, 12.02, 'pixel_p'],
      [4, 6, 4, 12, 7, 12, 'apple_shine'],
      [5.01, 2, 11, 6, 5, 12.02, 'pixel_P'],
      [6, 5, 11, 7, 6, 12.02, 'pixel_w'],
      [9, 3, 11, 10, 4, 12.02, 'pixel_p'],
      [4.1, 2, 4, 5, 4, 4.01, 'pixel_R'],
      [3.98, 2, 5, 4.01, 5, 6, 'pixel_S'],
      [5, 4, 3.98, 6, 6, 4, 'pixel_p'],
      ...shapes.syrup_cork,
    ],
  ],
  stuffed_cap: [
    shapes.plate,
    ...[0, 1, 2, 3].map((q) => {
      const boxes = [
        [4, 2, 4, 8, 3, 8, 'pixel_f'],
        [4, 3, 3, 8, 6, 8, 'roll_crust'],
        [3, 3, 4, 4, 6, 8, 'roll_crust'],
        [4, 6, 3, 8, 7, 5, 'loaf_gold'],
        [3, 6, 5, 5, 7, 8, 'loaf_gold'],
        [5, 6, 5, 8, 7, 8, 'fried'],
        [6, 7, 5, 8, 8, 7, q % 2 ? 'fish_flesh' : 'apple_shine'],
        [5, 7, 7, 7, 8, 8, 'leaf'],
        [6, 8, 6, 7, 9, 7, 'pixel_L'],
      ];
      return boxes
        .map(([x, y, z, X, Y, Z, t]) => (q % 2 ? [16 - X, y, z, 16 - x, Y, Z, t] : [x, y, z, X, Y, Z, t]))
        .map(([x, y, z, X, Y, Z, t]) => (q >= 2 ? [x, y, 16 - Z, X, Y, 16 - z, t] : [x, y, z, X, Y, Z, t]));
    }),
  ],
};
for (const [id, art] of Object.entries(arts)) {
  const rows = art.trim().split('\n');
  const width = Math.max(...rows.map((row) => row.length));
  if (rows.some((row) => [...row].some((c) => c !== '.' && !ink[c]))) throw Error('check icon ' + id);
  polarItems[id] = {id, rows: rows.map((row) => row.padEnd(width, '.')), palette: ink, parts: parts[id]};
}
