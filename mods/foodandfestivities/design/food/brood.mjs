import {artPalette} from './vanilla-art.mjs';
import {sculpt} from './everyday.mjs';
import {polarItems, polarTiles} from './polar.mjs';
import {shapes} from './shapes.mjs';

// Dishes made from what Deepwild's Brood Warrens give. They join the polar dishes.
const ink = {
  ...artPalette,
  // The acid, the bone and the thin skin of the nest.
  1: '#3a4309',
  2: '#667310',
  3: '#94a31a',
  4: '#bfcb2c',
  5: '#e4e95c',
  6: '#fcfdbd',
  7: '#54445c',
  8: '#7d6674',
  9: '#a68c84',
  0: '#c9b09c',
  C: '#e3d1b9',
  D: '#85698a',
  E: '#ceb0ac',
};
const arts = {
  crispy_larvae: `
.....bbbbbb...
...bbfcfecedb.
..bffcwfcfecdb
.bfwecffcedckb
.bfwecfecedc4b
..bddcedcdcckb
..bbbbbbbbbbb.
.bbfcfecbbb...
bffcwfcfecdb..
bfwecffcfecdb.
bdfecefcedcckb
.bddcdecedcc4b
..bbbbddcddckb
...b.bbbbbbbb.
`,
  sour_jelly: `
...2222.......
..25632522....
.265443454322.
.25644344W4532
.23544344334W2
..223324434432
...2222233332.
..222...22222.
.25632222.....
2654434543222.
256443454344W2
2354434433W432
.2333233244332
..222222333322
.......222222.
`,
  burrower_broth: `
..W.......777.
...W....77C07.
..W....7C0C97.
......7C09087.
..ccc7CC0987..
.cdfe7C09087ec
cdwyY7C0987fdc
cegOaw7987Ggec
cddeffffffeedc
.bcdddeeddccb.
.bcdddddcccb..
..bcddccccbb..
...bbcccbbb...
.....bbbb.....
`,
  brood_omelette: `
....bbbbbbb...
..bbYzYYyyebb.
.bYzYyyeyyyyeb
bYzYyyyyyyeyyb
bYYyyeyyyyyyeb
bYyyyyyyeyyydb
bbzYYYyyyYYedb
cfDE54bDE5bbfc
ceffDDffDDfedc
.bcdeeeeeddcb.
...bbbbbbbb...
`,
};
// The jelly of the sour sweets, darker towards the bottom.
const jelly = ['3c4b3bb4c3b4b3cb', '4bbb4bb4bbb44bbb', '34b4433b4434b343', '3343334333433343', '2332333233233323', '2232223222322232'];
const JELLY = {2: '#7d8a16', 3: '#a3b322', 4: '#bfcb2c', b: '#d3dc45', c: '#f1f59a'};
polarTiles.acid_jelly = Array.from({length: 256}, (_, i) => JELLY[jelly[(i >> 4) % 6][i % 16]]);
polarTiles.brood_skin = Array.from({length: 256}, (_, i) => ['#85698a', '#ac8a9c', '#ceb0ac', '#ac8a9c'][(i * 5 + (i >> 4) * 3) % 4]);

// Bone with a light edge, and a clear golden soup with drops of fat.
const tile = (colors, rows) => Array.from({length: 256}, (_, i) => colors[rows[(i >> 4) % rows.length][i % 16]]);
polarTiles.claw = tile(['#7d6674', '#a68c84', '#c9b09c', '#e3d1b9'], ['2332123221233212', '1221012210122101', '2321123211232112', '1210121001210121']);
polarTiles.bouillon = tile(
  ['#d98a1f', '#eda62c', '#f7bd33', '#ffd75a', '#ffe99a'],
  ['1122112211221122', '1223321122332211', '2234321233221122', '1223221222112332', '2112112233212321', '2211223443212211', '1122122332112112', '1121112211221223'],
);

const px = (c) => 'pixel_' + c;
/** A grub along the x axis, from its tail: rings of two widths, and a head that looks to the right. */
const grub = (x, y, z, rings, [wide, thin], face = []) => [
  ...Array.from({length: rings}, (_, i) => {
    const end = i === 0 ? 1 : 0;
    return i % 2 ? [x + i, y, z + 0.5, x + i + 1, y + 2.5, z + 3.5, thin] : [x + i, y, z + end / 2, x + i + 1, y + 3 - end, z + 4 - end / 2, wide];
  }),
  ...face.map(([a, b, c, A, B, C, m]) => [x + rings + a, y + b, z + c, x + rings + A, y + B, z + C, m]),
];
const HEAD = [
  [0, 0, 0.5, 2, 2, 3.5, 'roll_crust'],
  [2, 0.8, 0.8, 2.1, 1.5, 1.5, px('L')],
  [2, 0.8, 2.5, 2.1, 1.5, 3.2, px('L')],
];
const roasted = (x, y, z, rings) => grub(x, y, z, rings, ['loaf_gold', 'fried'], HEAD);
const across = (boxes) => boxes.map(([x, y, z, X, Y, Z, m]) => [z, y, x, Z, Y, X, m]);

// An omelette from above: folded once, with what is inside along its open side.
const FOLDED = ['...eyyyyee..', '.eyYyyyyyyye', 'eyYyyeyyyyye', 'eYyyyyyyeyye', 'yYyyyyyyyyye', 'yYyeyyyyyeye', 'yYYyyyyyyyye', '.eYYyyyyyee.'];
const omelette = sculpt((x, y, z) => {
  const c = FOLDED[z - 4]?.[x - 2];
  if (y < 2 || y > 4 || !c || c === '.') return;
  if (y === 3) return z > 9 && x % 4 === 1 ? 'acid_jelly' : 'brood_skin';
  return px(y === 2 ? 'e' : c);
});
const parts = {
  crispy_larvae: [shapes.plate, [...roasted(3, 2, 3, 7), ...roasted(4, 2, 9, 7), ...across(roasted(4, 5, 5.5, 6))]],
  sour_jelly: [
    [],
    [
      ...grub(3, 0, 3, 6, ['acid_jelly', 'acid_jelly'], [[0, 0, 0.5, 1.5, 2, 3.5, 'acid_jelly']]),
      ...grub(6, 0, 9, 5, ['acid_jelly', 'acid_jelly'], [[0, 0, 0.5, 1.5, 2, 3.5, 'acid_jelly']]),
    ],
  ],
  burrower_broth: [
    shapes.bowl_soup,
    [
      ...shapes.bowl_soup_top.map((box) => box.with(6, 'bouillon')),
      // The spade of a burrower with its four teeth.
      [8, 5, 7, 11, 10, 8, 'claw'],
      [9, 10, 7, 12, 13, 8, 'claw'],
      [7, 6, 7, 8, 7, 8, px('W')],
      [7, 8, 7, 8, 9, 8, px('W')],
      [8, 10, 7, 9, 11, 8, px('W')],
      [8, 12, 7, 9, 13, 8, px('W')],
      [4, 5.8, 5, 6, 6.2, 7, px('O')],
      [5, 5.8, 10, 7, 6.2, 12, px('O')],
      [10, 5.8, 10, 12, 6.2, 11, px('a')],
      [7, 5.8, 4, 8, 6.1, 5, 'leaf'],
      [9, 5.8, 9, 10, 6.1, 10, 'leaf'],
    ],
  ],
  brood_omelette: [shapes.plate, omelette],
};
for (const [id, art] of Object.entries(arts)) {
  const rows = art.trim().split('\n');
  const width = Math.max(...rows.map((row) => row.length));
  if (rows.length > 16 || width > 16 || rows.some((row) => [...row].some((c) => c !== '.' && !ink[c]))) throw Error('check icon ' + id);
  polarItems[id] = {id, rows: rows.map((row) => row.padEnd(width, '.')), palette: ink, parts: parts[id]};
}
