// Plants of the Hidden Oasis (its date palms are those of Food & Festivities), its wet sand, and fulgurite: sand that
// lightning melted into branching tubes of glass. The tubes reach from the desert to the caves and carry daylight down
// with them.
import { fromRows, hash, ink, patch, ramps } from '../../../../shared/mobs/rig.mjs';
import { around, box, card, kit, on } from '../kit.mjs';
import { COMMON } from './palette.mjs';

const assets = new URL('../../../../dist/hidden-oasis/assets/deepwild/', import.meta.url);
export const { PIXELS, tile, shape } = kit(assets, ramps(COMMON));

const key = (ramp, more = {}) => ({ ...Object.fromEntries([...'012345'].map((d) => [d, ink(ramp, +d)])), ...more });
/** Small drawings stamped on a tile that repeats. `base` is what lies between them. */
const stamped = (base, stamps) => (u, v) => {
  for (const [rows, x, y, colours] of stamps) {
    const c = fromRows(rows, colours)((u - x + 16) % 16, (v - y + 16) % 16);
    if (c) return c;
  }
  return base(u, v);
};
/* ------------------------------------------------------------- sand */

const grain = (ramp, step, seed) => (u, v) => {
  const n = hash(u, v, seed);
  return ink(ramp, step + (n > 0.93 ? 2 : n > 0.68 ? 1 : n < 0.08 ? -2 : n < 0.3 ? -1 : 0));
};
tile('wet_sand', grain('wet', 2, 3));
const SHOOT = [['4..', '34.', '.32', '.2.'], ['.5', '4.', '3.'], ['5.4', '.3.'], ['4', '3', '2']];
tile('sprouting_sand', stamped(grain('wet', 2, 4), [[SHOOT[0], 1, 1, key('reed')], [SHOOT[1], 7, 0, key('reed')], [SHOOT[2], 12, 3, key('reed')], [SHOOT[3], 5, 6, key('reed')], [SHOOT[0], 9, 7, key('frond')], [SHOOT[1], 14, 9, key('reed')], [SHOOT[2], 2, 11, key('frond')], [SHOOT[3], 12, 12, key('reed')], [SHOOT[1], 7, 12, key('frond')]]));
// Loose sand lies in little waves, a dark foot under every light crest.
const RIPPLE = ['4445554443334444', '3344444333233333', '2233332223444322', '3322223345554433', '4443333455444444', '5554444443333345', '4443333332222334', '3332222233333223'];
tile('loose_sand', (u, v) => ink('sand', +RIPPLE[v % 8][(u + (v > 7 ? 6 : 0)) % 16] - (hash(u, v, 8) > 0.85 ? 1 : 0)));
// Falling sand is a rope of grains, four pixels thick, with loose grains around it. The tile of the rope has one strip for
// each of its sides. Both tiles repeat from top to bottom, so in the game they are pictures that scroll.
tile('poured_sand', grain('sand', 3, 6));
tile('sandfall', (u, v) => {
  const edge = u % 4 === 0 || u % 4 === 3;
  if (edge && hash(u, v >> 1, 5) > 0.66) return null;
  const run = (v + Math.floor(hash(u, 0, 9) * 16)) % 16;
  const tone = hash(u, Math.floor(run / 5), 7);
  return ink('sand', (tone > 0.66 ? 3 : tone > 0.2 ? 2 : 1) + (run % 5 === 0 ? 1 : 0) - (edge ? 1 : 0));
});
tile('sandspray', (u, v) => {
  const far = Math.abs(u - 7.5) / 7.5;
  const run = (v + Math.floor(hash(u, 1, 12) * 16)) % 16;
  const long = hash(u, run >> 2, 13) > 0.5 ? 3 : 2;
  if (hash(u, run >> 2, 14) > 0.62 - far * 0.5 || run % 4 >= long) return null;
  return ink('sand', run % 4 === 0 ? 3 : hash(u, run, 15) > 0.5 ? 2 : 1);
});
const DAMP = ['................', '.....222........', '...22222233.....', '..222111222.....', '..221111122233..', '.22111111122222.', '.2211111111122..', '.22111111111122.', '..2211111111122.', '..2221111111122.', '...222111112222.', '..32222111222...', '.....2222222....', '......222..3....', '................', '................'];
tile('wet_spot', fromRows(DAMP, key('wet')));

/* -------------------------------------------------------- fulgurite */

// Rough sand outside. Where the crust broke, the glass shows in the shape of the lightning that made it.
const BOLT = [
  '....23......1...',
  '.1...34.........',
  '.....243....2...',
  '...1..344..32...',
  '......2443343...',
  '.....34432......',
  '....344.........',
  '...3442....1....',
  '..2344..........',
  '...3443.....2...',
  '.....3443..34...',
  '..1....34443....',
  '........443.....',
  '.......344....1.',
  '......344.......',
  '.....234........',
];
const crust = (u, v) => ink('crust', 2 + patch(u, v, 61) + (hash(u >> 2, v >> 2, 62) > 0.6 ? 1 : 0) - (hash(u, v, 63) > 0.9 ? 1 : 0));
tile('fulgurite', (u, v) => fromRows(BOLT, key('glass'))(u, v) ?? crust(u, v));
tile('fulgurite_glass', (u, v) => ink('glass', 3 + patch(u, v, 66) + ((u * 3 + v) % 11 === 0 ? 1 : 0) - ((u + v * 2) % 13 === 0 ? 1 : 0)));
const pipe = { side: [4, 0, 8, 8], up: [4, 4, 8, 8], down: [4, 4, 8, 8] };
const PART = {
  core: [box([4, 4, 4], [12, 12, 12], pipe)],
  up: [box([5, 12, 5], [11, 16, 11], { side: [5, 0, 6, 4], up: [5, 5, 6, 6] })],
  down: [box([5, 0, 5], [11, 4, 11], { side: [5, 8, 6, 4], down: [5, 5, 6, 6] })],
  east: [box([12, 5, 5], [16, 11, 11], { side: [2, 6, 6, 6], up: [2, 6, 4, 6], down: [2, 6, 4, 6] })],
  west: [box([0, 5, 5], [4, 11, 11], { side: [6, 2, 6, 6], up: [6, 2, 4, 6], down: [6, 2, 4, 6] })],
  south: [box([5, 5, 12], [11, 11, 16], { side: [4, 5, 6, 6], up: [4, 5, 6, 4], down: [4, 5, 6, 4] })],
  north: [box([5, 5, 0], [11, 11, 4], { side: [7, 7, 6, 6], up: [7, 7, 6, 4], down: [7, 7, 6, 4] })],
};
const spike = (at, size, [w, h], turn) => box([at[0] - w / 2, at[1], at[2] - w / 2], [at[0] + w / 2, at[1] + h, at[2] + w / 2], { side: [3, 2, w, h], up: [3, 3, w, w], down: [3, 3, w, w] }, { turn: [at, turn], tile: size });
export const FLORA = Object.fromEntries(Object.entries(PART).map(([name, parts]) => ['fulgurite_' + name, shape('fulgurite_' + name, 'fulgurite', parts)]));
// Twigs that end in the rock or in the air, and the open end where the light comes out.
FLORA.fulgurite_twig = shape('fulgurite_twig', 'fulgurite', [spike([12, 6, 8], 'all', [3, 7], { z: -62 }), spike([5, 9, 5], 'all', [2, 6], { z: 50, x: -30 })]);
FLORA.fulgurite_tip = shape('fulgurite_tip', 'fulgurite', [
  box([5, 9, 5], [11, 16, 11], { side: [5, 0, 6, 7], down: [5, 5, 6, 6] }),
  box([6, 3, 6], [10, 10, 10], { side: [4, 1, 4, 7], down: [4, 4, 4, 4] }, { tile: 'fulgurite_glass' }),
  box([7, -2, 7], [9, 3, 9], { side: [9, 1, 2, 5], down: [9, 9, 2, 2] }, { tile: 'fulgurite_glass' }),
  spike([10, 10, 8], 'all', [2, 5], { z: -130 }),
]);
FLORA.fulgurite_stub = shape('fulgurite_stub', 'fulgurite', [
  box([5, 0, 5], [11, 7, 11], { side: [5, 0, 6, 7], up: [5, 5, 6, 6] }),
  box([6, 7, 6], [10, 13, 10], { side: [4, 1, 4, 6], up: [4, 4, 4, 4] }, { turn: [[8, 7, 8], { z: 14 }] }),
  box([7, 12, 6], [9, 17, 8], { side: [9, 1, 2, 5], up: [9, 9, 2, 2] }, { turn: [[8, 12, 7], { z: -20 }], tile: 'fulgurite_glass' }),
  spike([11, 4, 8], 'all', [3, 8], { z: -48 }),
  spike([6, 5, 6], 'all', [2, 7], { z: 40, x: -20 }),
  spike([8, 3, 11], 'fulgurite_glass', [2, 6], { x: 52 }),
]);

// In the ground the glass lies inside a whole block of sand or rock, as ore does, so there is never a gap around it. These
// two pictures go on top of that block. Where the tube comes out, the rock around it is scorched and molten.
const MOUTH = [
  '........1.......',
  '....1..12.......',
  '......1232..1...',
  '..1.12344321....',
  '...1243333421...',
  '...2433223342.1.',
  '.12432bccb2342..',
  '..2342cddcb3431.',
  '.12343bddcc2432.',
  '..2434bccb23421.',
  '...2343223343...',
  '.1..243333421...',
  '....12344321..1.',
  '......1231......',
  '..1....21...1...',
  '.......1........',
];
// Where it only runs behind the face, a crack shows some of it. Every arm of the cross goes to one neighbour.
const SEAM = [
  '......1bc2......',
  '......2bb1......',
  '.......1cb1.....',
  '.......2bc2.....',
  '......1bcb1.....',
  '......2cb1......',
  '.....12bcb1.1...',
  '1211.1bcdcb1b221',
  'bcbb1bcddcbbccbc',
  '22b1b2bccb2b1b2b',
  '...1.12bb21.1...',
  '......1cb2......',
  '.....1bc1.......',
  '.....2cb2.......',
  '......1bc1......',
  '......1bcb1.....',
];
const inside = { ...key('crust'), ...Object.fromEntries([...'abcde'].map((d, i) => [d, ink('glass', i)])) };
tile('fulgurite_mouth', fromRows(MOUTH, inside));
tile('fulgurite_seam', fromRows(SEAM, inside));
const WAYS = { up: [1, 1], down: [1, 0], south: [2, 1], north: [2, 0], east: [0, 1], west: [0, 0] };
for (const [name, [axis, out]] of Object.entries(WAYS)) {
  const face = (from, to, picture, uv, only) => ({ from, to, faces: Object.fromEntries(only.map((side) => [side, { uv: uv(side), texture: '#' + picture, cullface: side }])) });
  const flat = [[0, 0, 0], [16, 16, 16]];
  flat[out][axis] = out ? 16.03 : -0.03;
  // A low collar of crust, and the tube comes out of its middle.
  const collar = [[4, 4, 4], [12, 12, 12]];
  [collar[0][axis], collar[1][axis]] = out ? [16, 17.5] : [-1.5, 0];
  const sides = Object.keys(WAYS).filter((side) => WAYS[side][0] !== axis);
  const long = (side) => (axis === 1 || WAYS[side][0] === 1 ? [4, 6, 12, 7.5] : [4, 6, 5.5, 14]);
  FLORA['fulgurite_mouth_' + name] = shape('fulgurite_mouth_' + name, 'fulgurite_mouth', [
    face(...flat, 'all', () => [0, 0, 16, 16], [name]),
    { from: collar[0], to: collar[1], faces: Object.fromEntries([...sides.map((side) => [side, { uv: long(side), texture: '#fulgurite', cullface: name }]), [name, { uv: [4, 4, 12, 12], texture: '#all', cullface: name }]]) },
  ]);
  // The arm on the four faces beside it, from the edge over the middle.
  const arm = [[5, 5, 5], [11, 11, 11]];
  arm[out][axis] = out * 16;
  const uv = (side) => {
    const [a, b] = arm;
    const flip = (i) => [16 - b[i], 16 - a[i]];
    const as = (i) => [a[i], b[i]];
    const [u, v] = { north: [flip(0), flip(1)], south: [as(0), flip(1)], east: [flip(2), flip(1)], west: [as(2), flip(1)], up: [as(0), as(2)], down: [as(0), flip(2)] }[side];
    return [u[0], v[0], u[1], v[1]];
  };
  FLORA['fulgurite_seam_' + name] = shape('fulgurite_seam_' + name, 'fulgurite_seam', sides.map((side) => {
    const [i, far] = WAYS[side];
    const [from, to] = arm.map((c) => [...c]);
    from[i] = to[i] = far ? 16.03 : -0.03;
    return face(from, to, 'all', uv, [side]);
  }));
}

/* ----------------------------------------------------- at the water */

tile('papyrus', on([
  [0, 0, 16, 12, fromRows([
    '...5..4..4..5...',
    '.5..4.54.5.4..5.',
    '..4.45.4454.4...',
    '5..44.4454.44..5',
    '.44.344543443.4.',
    '4..443444344.4..',
    '..4..3433343..4.',
    '.4..4.3333.4...4',
    '4..4...33...4...',
    '...3...32....4..',
    '.......32.......',
    '.......32.......',
  ], key('reed'))],
  [7, 12, 2, 4, (u) => ink('reed', u ? 1 : 3)],
]));
tile('papyrus_stalk', on([[7, 0, 2, 16, (u, v) => ink('reed', (u ? 1 : 3) - (v % 7 === 5 ? 1 : 0))], [3, 9, 4, 7, fromRows(['3...', '43..', '.43.', '..42', '...3', '...3', '...2'], key('reed'))]]));
// Where the sand lands it lies in a heap.
const heap = (from, to) => box(from, to, { side: [from[0], 16 - to[1], to[0] - from[0], to[1] - from[1]], up: [from[0], from[2], to[0] - from[0], to[2] - from[2]] });
FLORA.sand_heap = shape('sand_heap', 'poured_sand', [heap([0, 0, 2], [15, 1, 14]), heap([2, 0, 0], [13, 1, 16]), heap([1, 0, 3], [14, 2, 13]), heap([3, 0, 1], [12, 2, 14]), heap([3, 2, 4], [13, 3, 12]), heap([4, 3, 5], [11, 4, 11]), heap([6, 4, 6], [10, 5, 10])]);
const cross = (name) => shape(name, name, [45, 135].map((yaw) => card([8, 0, 8], [0, 0, 16, 16], { y: yaw })));
FLORA.papyrus_stalk = cross('papyrus_stalk');
FLORA.papyrus = cross('papyrus');

/* ----------------------------------------------------- on the dunes */

const PAD = ['..4554..', '.455554.', '44s5554.', '455544s4', '4s445443', '3445s433', '334444s3', '.3s4432.', '..3322..'];
tile('prickly_pear', on([
  [0, 0, 8, 9, fromRows(PAD, key('pear', { s: ink('spine', 1) }))],
  [8, 0, 8, 9, (u, v) => fromRows(PAD, key('pear', { s: ink('pear', 2) }))(7 - u, v)],
  [0, 9, 9, 2, (u, v) => ink('pear', 3 - v)],
  [9, 9, 2, 3, fromRows(['34', '23', '12'], key('fruit'))],
  [11, 9, 2, 2, fromRows(['24', '32'], key('fruit'))],
]));
const pad = (x, y, z, yaw, tilt) => {
  const turn = [[x, y, z], { y: yaw, z: tilt }];
  const from = [x - 4, y, z - 1];
  const to = [x + 4, y + 9, z + 1];
  return [
    { from, to, rotation: { origin: turn[0], x: 0, ...turn[1] }, faces: { south: { uv: [0, 0, 8, 9], texture: '#all' }, north: { uv: [8, 0, 16, 9], texture: '#all' } } },
    { from: [x - 3, y + 1, z - 0.9], to: [x + 3, y + 8.6, z + 0.9], rotation: { origin: turn[0], x: 0, ...turn[1] }, faces: { up: { uv: [0, 9, 6, 11], texture: '#all' }, east: { uv: [0, 9, 8, 11], rotation: 90, texture: '#all' }, west: { uv: [0, 9, 8, 11], rotation: 90, texture: '#all' } } },
  ];
};
const pear = (x, y, z, turn) => box([x - 1, y, z - 1], [x + 1, y + 3, z + 1], { side: [9, 9, 2, 3], up: [11, 9, 2, 2] }, { turn: [[x, y, z], turn] });
FLORA.prickly_pear = shape('prickly_pear', 'prickly_pear', [...pad(8, 0, 8, 0, 0), ...pad(5.5, 7, 8, 0, 22.5), ...pad(10.5, 7, 8, 0, -22.5), pear(2.4, 15.2, 8, { z: 22.5 }), pear(5, 15.4, 8, {}), pear(13.6, 15.2, 8, { z: -22.5 }), pear(8, 8.6, 8, {})]);

/* ---------------------------------------------------- only at night */

// The queen of the night: a thin cactus that nobody looks at, until it opens one white flower after dark.
tile('night_queen', on([
  [0, 0, 5, 9, fromRows(['..4..', '.444.', '.434.', '34443', '34343', '34443', '.333.', '.232.', '..2..'], key('petal'))],
  [5, 0, 3, 7, fromRows(['.2.', '122', '121', '012', '111', '101', '.1.'], key('husk'))],
  [8, 0, 3, 16, (u, v) => (u === 1 ? ink('pear', v % 5 === 2 ? 1 : 4) : v % 4 === 1 ? ink('spine', 0) : ink('pear', u ? 1 : 2))],
  [11, 0, 4, 4, fromRows(['1221', '2112', '2112', '1221'], key('heart'))],
  [0, 9, 4, 4, fromRows(['.22.', '2332', '3443', '.33.'], key('petal'))],
  [5, 7, 3, 3, fromRows(['012', '121', '210'], key('husk'))],
]));
const stem = (at, h, turn) => box([at[0] - 1.5, at[1], at[2] - 1.5], [at[0] + 1.5, at[1] + h, at[2] + 1.5], { side: [8, 0, 3, h], up: [8, 0, 3, 3] }, { turn: [at, turn] });
const STEMS = [stem([8, 0, 8], 9, { z: 12 }), stem([6.2, 8, 8], 8, { z: -16, x: 6 }), stem([9, 0, 6], 6, { z: -46, x: -20 }), stem([6, 0, 10], 5, { x: 52, z: 20 })];
const HEAD = [8.6, 15.4, 9];
FLORA.night_queen_shut = shape('night_queen_shut', 'night_queen', [...STEMS, box([7.1, 14, 7.5], [10.1, 21, 10.5], { side: [5, 0, 3, 7], up: [5, 7, 3, 3], down: [5, 7, 3, 3] }, { turn: [[8.6, 14, 9], { x: 34, z: -20 }] })]);
// Only its heart shines. Petals that shone too would be flat and white.
const petals = (n, picture, tilt, from) => around(n, (yaw) => card([HEAD[0] + Math.sin(yaw * Math.PI / 180), HEAD[1], HEAD[2] + Math.cos(yaw * Math.PI / 180)], picture, { y: yaw, x: tilt }), from);
FLORA.night_queen_open = shape('night_queen_open', 'night_queen', [
  ...STEMS,
  ...petals(8, [0, 0, 5, 9], 72, 0),
  ...petals(7, [0, 0, 5, 9], 46, 20),
  ...petals(5, [0, 9, 4, 4], 20, 8),
  box([7.1, 15, 7.5], [10.1, 18, 10.5], { side: [11, 0, 3, 3], up: [11, 0, 4, 4] }, { glow: 12 }),
]);
