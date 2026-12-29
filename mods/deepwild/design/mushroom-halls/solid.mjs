// The game's red and brown mushrooms, crimson and warped fungi with a body instead of two crossed pictures. A resource
// pack inside the mod puts them in place of the flat ones: see `solid` in export.mjs and pack.rs.
import { fromRows, ink } from '../../../../shared/mobs/rig.mjs';
import { box, on } from '../kit.mjs';
import { key, shape, tile } from './fungi.mjs';

const w = { w: ink('wart', 1), W: ink('wart', 2), v: ink('wart', 0) };
const e = { e: ink('ember', 1), E: ink('ember', 2), d: ink('ember', 0) };

/* The top of a cap is drawn once for all its steps: a smaller step shows the middle of the same picture. */

tile('red_mushroom', on([
  [0, 0, 8, 8, fromRows([
    '12222w21',
    '22333322',
    'w3Ww3332',
    '23wv3432',
    '223343Ww',
    '2w333wv2',
    '22333322',
    '122w2221',
  ], key('agaric', w))],
  [8, 0, 8, 8, fromRows([
    '11111111',
    '12323231',
    '13434321',
    '12344431',
    '13444321',
    '12343431',
    '13232321',
    '11111111',
  ], { ...key('cream'), 1: ink('agaric', 1) })],
  [0, 8, 8, 2, fromRows(['32w3233w', '11v12112'], key('agaric', w))],
  [0, 10, 6, 2, fromRows(['34333w', '2w232v'], key('agaric', w))],
  [8, 8, 2, 4, fromRows(['12', '34', '45', '34'], key('cream'))],
  [10, 8, 3, 3, fromRows(['2w3', '343', 'W32'], key('agaric', w))],
  [10, 11, 3, 2, fromRows(['3w3', '121'], key('agaric', w))],
  [13, 8, 1, 2, fromRows(['3', '4'], key('cream'))],
]));
tile('brown_mushroom', on([
  [0, 0, 8, 8, fromRows([
    '22332322',
    '23343332',
    '33454433',
    '34455443',
    '23455443',
    '33444533',
    '23343342',
    '22333222',
  ], key('bolete'))],
  [8, 0, 8, 8, fromRows([
    '11111111',
    '12323231',
    '13232321',
    '12333231',
    '13233321',
    '12323231',
    '13232321',
    '11111111',
  ], { ...key('cream', { 2: ink('cream', 0), 3: ink('cream', 1) }), 1: ink('bolete', 1) })],
  [0, 8, 8, 2, fromRows(['34343343', '12112211'], key('bolete'))],
  [0, 10, 6, 1, fromRows(['343543'], key('bolete'))],
  [0, 11, 4, 1, fromRows(['4354'], key('bolete'))],
  [8, 8, 2, 4, fromRows(['12', '34', '43', '34'], key('bolete'))],
  [10, 8, 5, 5, fromRows(['23332', '34443', '34543', '33443', '23332'], key('bolete'))],
  [10, 13, 5, 1, fromRows(['23232'], key('bolete'))],
]));
tile('crimson_fungus', on([
  [0, 0, 8, 8, fromRows([
    '01121110',
    '12222d11',
    '12333221',
    '22333322',
    '1e333321',
    '12233221',
    '11222211',
    '01121d10',
  ], key('crimson', e))],
  [8, 0, 6, 6, fromRows(['233e32', '34Ee43', '334443', '3e4433', '23343e', '223332'], key('crimson', e))],
  [14, 0, 2, 5, fromRows(['01', '12', '32', '21', '13'], key('bruise'))],
  [0, 8, 8, 2, fromRows(['22d23221', '01101010'], key('crimson', e))],
  [0, 10, 6, 4, fromRows(['34E334', '3eed3e', '2de223', '122112'], key('crimson', e))],
  [6, 10, 2, 2, fromRows(['12', '01'], key('crimson'))],
  [8, 8, 8, 8, fromRows([
    '10101010',
    '01010101',
    '10111110',
    '01100101',
    '10100110',
    '01111101',
    '10101010',
    '01010101',
  ], key('crimson'))],
]));
tile('warped_fungus', on([
  [0, 0, 8, 8, fromRows([
    '12322321',
    '23e33432',
    '3eE34433',
    '33d34433',
    '23344432',
    '33444e33',
    '23333d32',
    '12322221',
  ], key('warped', e))],
  [8, 0, 6, 1, fromRows(['101101'], key('warped'))],
  [14, 0, 2, 5, fromRows(['01', '12', '21', '12', '01'], key('bruise'))],
  [0, 8, 8, 3, fromRows(['34334334', '223232e2', '1121112d'], key('warped', e))],
  [0, 11, 6, 1, fromRows(['434343'], key('warped', e))],
  [8, 8, 8, 8, fromRows([
    '11011011',
    '10101101',
    '01011010',
    '11100111',
    '01100110',
    '10111101',
    '11010110',
    '10110101',
  ], key('warped'))],
]));

/** One mushroom standing at `[x, z]`, `up` above the ground. `parts` are written as if it stood at 0, 0. */
const stand = ([x, z], turn, up, parts) =>
  parts.map(([[a, b, c], [d, f, g], windows]) => box([x + a, up + b, z + c], [x + d, up + f, z + g], windows, turn ? { turn: [[x, up, z], turn] } : {}));
const round = (r, from, to, windows) => [[-r, from, -r], [r, to, r], windows];

const LOOKS = {
  red_mushroom: {
    at: [7, 7],
    lean: { x: -4, z: 5 },
    big: [
      round(1, 0, 4, { side: [8, 8, 2, 4] }),
      round(4, 3, 5, { side: [0, 8, 8, 2], up: [0, 0, 8, 8], down: [8, 0, 8, 8] }),
      round(3, 5, 7, { side: [0, 10, 6, 2], up: [1, 1, 6, 6] }),
    ],
    small: [[12.5, 12], { z: -7 }, [round(0.5, 0, 2, { side: [13, 8, 1, 2] }), round(1.5, 1, 3, { side: [10, 11, 3, 2], up: [10, 8, 3, 3], down: [9, 1, 3, 3] })]],
  },
  brown_mushroom: {
    at: [7, 8.5],
    lean: { x: 5, z: 3 },
    big: [
      round(1, 0, 4, { side: [8, 8, 2, 4] }),
      round(4, 3, 5, { side: [0, 8, 8, 2], up: [0, 0, 8, 8], down: [8, 0, 8, 8] }),
      round(3, 5, 6, { side: [0, 10, 6, 1], up: [1, 1, 6, 6] }),
      round(2, 6, 7, { side: [0, 11, 4, 1], up: [2, 2, 4, 4] }),
    ],
    small: [[11.5, 4], { x: -4, z: -4 }, [round(0.5, 0, 2, { side: [8, 9, 1, 2] }), round(2, 1, 2, { side: [10, 13, 4, 1], up: [10, 8, 4, 4], down: [9, 1, 4, 4] }), round(1, 2, 3, { side: [11, 13, 2, 1], up: [11, 9, 2, 2] })]],
  },
  crimson_fungus: {
    at: [7.5, 7.5],
    lean: { x: 3, z: -4 },
    big: [
      round(1, 0, 5, { side: [14, 0, 2, 5] }),
      round(4, 5, 7, { side: [0, 8, 8, 2], up: [0, 0, 8, 8], down: [8, 8, 8, 8] }),
      round(3, 7, 11, { side: [0, 10, 6, 4], up: [8, 0, 6, 6] }),
      round(2, 11, 12, { side: [1, 10, 4, 1], up: [9, 1, 4, 4] }),
      // Drops of skin hang from the skirt.
      [[-4, 4, -2], [-3, 5, 0], { side: [6, 10, 1, 1], down: [6, 11, 1, 1] }],
      [[1, 3, 3], [2, 5, 4], { side: [6, 10, 1, 2], down: [6, 11, 1, 1] }],
      [[3, 4, -4], [4, 5, -2], { side: [7, 10, 1, 1], down: [6, 11, 1, 1] }],
    ],
    small: [[12.5, 12.5], { z: -6, x: 4 }, [round(0.5, 0, 2, { side: [14, 1, 1, 2] }), round(1.5, 2, 5, { side: [3, 11, 3, 3], up: [10, 1, 3, 3], down: [9, 9, 3, 3] })]],
  },
  warped_fungus: {
    at: [7, 8],
    big: [
      round(1, 0, 3, { side: [14, 2, 2, 3], up: [14, 0, 2, 2] }),
      // The stem has a kink, as if something had pushed it aside while it grew.
      [[0, 3, -1], [2, 6, 1], { side: [14, 0, 2, 3], down: [14, 0, 2, 2] }],
      [[-2, 5, -3], [4, 6, 3], { side: [8, 0, 6, 1], down: [9, 9, 6, 6] }],
      [[-3, 6, -4], [5, 9, 4], { side: [0, 8, 8, 3], up: [0, 0, 8, 8], down: [8, 8, 8, 8] }],
      [[-2, 9, -3], [4, 10, 3], { side: [0, 11, 6, 1], up: [1, 1, 6, 6] }],
    ],
    small: [[4, 13], { x: 6, z: 5 }, [round(0.5, 0, 3, { side: [14, 1, 1, 3] }), round(2, 3, 5, { side: [0, 8, 4, 2], up: [1, 1, 4, 4], down: [9, 9, 4, 4] })]],
  },
};

/** The models by the name of the block: how a mushroom grows, and how it stands in a flower pot, whose soil is 4 high. */
export const SOLID = Object.fromEntries(
  Object.entries(LOOKS).flatMap(([id, { at, lean, big, small }]) => [
    [id, shape(id, id, [...stand(at, lean, 0, big), ...stand(small[0], small[1], 0, small[2])])],
    ['potted_' + id, shape('potted_' + id, id, stand([8, 8], null, 4, big))],
  ]),
);
