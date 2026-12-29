// Mold: the only thing in Mushroom Halls that hurts. It grows in the dark as a film on walls, and on the ground as a mat,
// then as fuzz, then as pins whose heads swell. A step on ripe pins lets the spores out.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { fromRows, ink, put, ramps } from '../../../../shared/mobs/rig.mjs';
import { box, card, on } from '../kit.mjs';
import { PIXELS, assets, shape, tile } from './fungi.mjs';
import { COMMON } from './palette.mjs';

const SHADES = ramps(COMMON).mold;
const key = Object.fromEntries([...'0123456'].map((d) => [d, ink('mold', +d)]));

// The mat of every age, thin at first, so that the soil shows. The tufts stay in their places and grow together.
const MAT = [
  [
    '..23.....1....21',
    '2343.1..233.1..2',
    '24443..12443...1',
    '.24431..2321..2.',
    '1.221..1.1...232',
    '..1.....1...2342',
    '2..1..221..12443',
    '21...23421...232',
    '.2.1234432.1..2.',
    '232.12342.1....1',
    '44321.221...1...',
    '24321...1..21..1',
    '122...221.232..1',
    '..1..23321.23321',
    '1...123432234321',
    '12.1.2332.1221..',
  ],
  [
    '2.332.2333322.23',
    '3343322344332.13',
    '344433.3444331.2',
    '234432.13332..33',
    '223322.1..222333',
    '.22211.22.123443',
    '321..2332.223444',
    '33222334433.2344',
    '333223444432..33',
    '343321344332..12',
    '44432..33221...2',
    '344332.12.32..22',
    '2332.1332.3332.2',
    '221.234322343321',
    '1.22334433443332',
    '22.223331.333.22',
  ],
  [
    '2333222333322233',
    '3343322344332223',
    '3444332344433222',
    '2344322233332233',
    '2233222123222333',
    '2222112222223443',
    '3221122332223444',
    '3322233443322344',
    '3332234444322233',
    '3433223443322122',
    '4443222332221112',
    '3443322222322222',
    '2332223322333222',
    '2221233432343322',
    '1222334433443332',
    '2232233322333222',
  ],
];
// Where the mold ends, the mat frays. These are the quarters in the north-east, with the middle of the block at the
// bottom left: `+` is a shade darker.
const CORNERS = [
  ['........', '........', '++......', '##+.+...', '###+....', '####+...', '#####+..', '#####+..'],
  ['........', '.+......', '+#+.....', '####+...', '#####+..', '#####+..', '######+.', '######+.'],
];
const EDGES = [
  ['####+...', '#####+..', '#####+..', '######+.', '#####++.', '####+...', '####+.+.', '#####+..'],
  ['######+.', '#######.', '######+.', '#####+..', '#####+..', '######+.', '######++', '#####+..'],
];
/** What a quarter looks like: inside, at a corner, and where only its neighbour to the north or south, or the one to the
 * east or west, goes on. Each is a picture on a sheet of two by two. */
export const ENDS = { inside: [0, 0], corner: [1, 0], upright: [0, 1], across: [1, 1] };
const frayed = (end, u, v) => {
  if (end === 'inside') return '#';
  const [right, top] = [u > 7, v < 8];
  // The four quarters are mirrored, and those across from each other have the same edge.
  const [a, b] = [right ? u - 8 : 7 - u, top ? v : 15 - v];
  const set = right === top ? 0 : 1;
  if (end === 'corner') return CORNERS[set][b][a];
  return end === 'upright' ? EDGES[set][b][a] : EDGES[1 - set][7 - a][7 - b];
};
/** Every age has two sheets. The second one shows the same mold from another side. */
export const MATS = MAT.map((rows, age) =>
  [0, 1].map((other) => {
    const px = Buffer.alloc(32 * 32 * 4);
    for (const [end, [x, y]] of Object.entries(ENDS))
      for (let v = 0; v < 16; v++)
        for (let u = 0; u < 16; u++) {
          const shade = rows[other ? (u + 5) % 16 : v][other ? (v + 9) % 16 : u];
          const cut = frayed(end, u, v);
          if (shade === '.' || cut === '.') continue;
          px.writeUInt32BE(SHADES[Math.max(+shade - (cut === '+' ? 1 : 0), 0)] * 256 + 255, ((y * 16 + v) * 32 + x * 16 + u) * 4);
        }
    const name = `mold_mat_${age}${other ? '_2' : ''}`;
    put(assets, `textures/block/${name}.png`, encodePng(32, 32, px));
    PIXELS[name] = px;
    return name;
  }),
);
// A patch by itself, for the inventory.
tile('mold_patch', (u, v) => {
  const cut = frayed('corner', u, v);
  return cut === '.' ? null : ink('mold', +MAT[2][v][u].replace('.', 1) - (cut === '+' ? 1 : 0));
});

// On walls it is thin and dark. The three pictures hold more and fewer tufts, so that nobody sees where a patch ends.
const BLOTS = {
  mold_film: MAT[0].map((row) => row.replace(/[234]/g, (d) => d - 1)),
  mold_film_2: [
    '................',
    '........1.......',
    '.......121......',
    '..1....1231.....',
    '.121....121.....',
    '12321....1......',
    '.1221.......1...',
    '..1........121..',
    '......1....1221.',
    '.....1221...121.',
    '....123321......',
    '...1.12321......',
    '......121...1...',
    '..1....1........',
    '.121............',
    '..1.............',
  ],
  mold_film_3: [
    '................',
    '.....1..........',
    '....121.........',
    '....11.....1....',
    '..........121...',
    '..........1221..',
    '...........11...',
    '................',
    '..121...........',
    '.12321.....1....',
    '..1221..........',
    '...11....1......',
    '........121.....',
    '....1....11.....',
    '................',
    '................',
  ],
};
for (const [name, rows] of Object.entries(BLOTS)) tile(name, (u, v) => (frayed('corner', u, v) === '.' ? null : fromRows(rows, key)(u, v)));
export const FILMS = Object.keys(BLOTS);

// Fuzz grows in tufts, thick here and thin there. Pins stand among them, and every place has pins of its own.
const hair = { ...key, p: ink('pin', 0), q: ink('pin', 2) };
const TUFTS = {
  low: [[0, 0, 7, 5], ['..5....', '..4..5.', '5.4.54.', '4343543', '3234323']],
  small: [[8, 0, 6, 4], ['.5..4.', '.4.54.', '5434.5', '332343']],
  pin: [[0, 6, 5, 7], ['..p..', '..q..', '5.q..', '4.q5.', '4.q4.', '34343', '23232']],
  wide: [[6, 6, 8, 3], ['5..4..5.', '45343.45', '32323432']],
};
tile('mold_fuzz', on(Object.values(TUFTS).map(([place, rows]) => [...place, fromRows(rows, hair)])));
const tufts = (all, name) => all.map(([kind, x, z, y]) => card([x, 0, z], TUFTS[kind][0], { y }, 0, name));
const FUZZ = [
  [['low', 4, 5, 20], ['wide', 11, 4, 100], ['pin', 11, 11, 60], ['small', 5, 12, 140]],
  [['wide', 6, 10, 35], ['low', 12, 7, 120], ['small', 7, 3, 80]],
  [['pin', 4, 8, 110], ['small', 12, 12, 15], ['low', 10, 5, 65]],
  [['small', 9, 8, 50]],
];
const PINS = [
  { 1: 7, 4: 12, 7: 8, 10: 13, 13: 9 },
  { 2: 10, 6: 13, 12: 8 },
  { 3: 8, 8: 11, 11: 6, 14: 9 },
];
export const RIPE = ['mold_pins', 'mold_pins_2', 'mold_pins_3'];
RIPE.forEach((name, i) => tile(name, (u, v) => (15 - v < PINS[i][u] ? ink('pin', v < 6 ? 1 : 2) : null)));
tile('mold_head', (u, v) => (u < 3 && v < 3 ? ink('ripe', [[2, 3, 2], [1, 2, 1], [1, 1, 0]][v][u]) : u < 6 && u > 2 && v < 3 ? ink('ripe', [[2, 3, 2], [3, 3, 2], [2, 2, 1]][v][u - 3]) : null));

const cross = (name) => [45, 135].map((y) => card([8, 0, 8], [0, 0, 16, 16], { y }, 0, name));
// The short pins have small heads.
const heads = (pins) =>
  Object.entries(pins).flatMap(([x, top], i) =>
    [45, 135].filter((_, k) => (i + k) % 2 === 0).map((yaw) => {
      const far = +x + 0.5 - 8;
      const at = [8 + Math.cos((yaw * Math.PI) / 180) * far, top - 1, 8 - Math.sin((yaw * Math.PI) / 180) * far];
      const [wide, tall] = top < 9 ? [1, 2] : [1.5, 3];
      return box([at[0] - wide, at[1], at[2] - wide], [at[0] + wide, at[1] + tall, at[2] + wide], { side: [0, 0, 2 * wide, tall], up: [3, 0, 2 * wide, 2 * wide], down: [0, 0, 2 * wide, 2 * wide] }, { tile: 'mold_head', turn: [at, { y: i * 31 }] });
    }),
  );
export const FUZZY = FUZZ.map((_, i) => 'mold_fuzz' + (i ? '_' + (i + 1) : ''));
export const MOLD = {
  ...Object.fromEntries(FUZZY.map((name, i) => [name, shape(name, 'mold_fuzz', tufts(FUZZ[i], 'all'))])),
  ...Object.fromEntries(RIPE.map((name, i) => [name, shape(name, name, [...cross('all'), ...heads(PINS[i]), ...tufts(FUZZ[i], 'mold_fuzz')])])),
};
