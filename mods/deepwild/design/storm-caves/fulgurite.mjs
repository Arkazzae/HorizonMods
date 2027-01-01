// Fulgurite: sand that lightning melted into branching tubes of glass. The tubes reach from the desert down to the caves
// and carry daylight with them. `tile` and `shape` write into the folder of the preview.
import { fromRows, hash, ink, patch, ramps } from '../../../../shared/mobs/rig.mjs';
import { box, kit } from '../kit.mjs';
import { COMMON } from './palette.mjs';
import { GLASS, ROCKS, VEINS } from './veins.mjs';

const assets = new URL('../../../../dist/storm-caves/assets/deepwild/', import.meta.url);
export const { PIXELS, tile, shape } = kit(assets, ramps(COMMON));
export const key = (ramp, more = {}) => ({ ...Object.fromEntries([...'012345'].map((d) => [d, ink(ramp, +d)])), ...more });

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
/** The molten rim where a tube comes out, for every kind of rock. */
const RIMS = { sand: 'crust', white: 'crust', clay: 'scorch_clay', granite: 'scorch_clay', stone: 'scorch_stone', tuff: 'scorch_stone', slate: 'scorch_slate' };
const inside = { ...key('crust'), ...Object.fromEntries([...'abcde'].map((d, i) => [d, ink('glass', i)])) };
tile('fulgurite_mouth', fromRows(MOUTH, inside));
tile('fulgurite_seam', fromRows(SEAM, inside));
for (const [rock, ramp] of Object.entries(RIMS)) tile('vein_mouth_' + rock, fromRows(MOUTH, { ...Object.fromEntries([...'abcde'].map((c, i) => [c, ink('vein', i)])), ...key(ramp) }));
// The crack has the shades of its rock and is lit like the rock. The glass in it is a layer of its own, since only that beats.
const shades = (letters, ramp) => Object.fromEntries([...letters].map((c, i) => [c, ink(ramp, i)]));
for (const [form, pieces] of Object.entries(VEINS)) for (const [piece, list] of Object.entries(pieces)) list.forEach((rows, i) => {
  for (const rock of Object.keys(ROCKS)) tile(`crack_${form}_${piece}${i}_${rock}`, fromRows(rows, shades('123', 'crack_' + rock)));
  for (const kind of Object.keys(GLASS)) tile(`glass_${form}_${piece}${i}${kind}`, fromRows(rows, shades('abcd', 'vein' + kind)));
});
// Shards: long faces, each with one lit edge.
const SHARDS = ['bccdbabccbabcdcb', 'bcddbabcdbabccdb', 'bcddbabcdbabccdb', 'bccdbabcdbaabcdb', 'abcdbabccbaabcdb', 'abcdbaabcbaabcdb', 'abccbaabcbaabccb', 'aabcbaabcbaaabcb'];
tile('fulgurite_shards', fromRows([...SHARDS, ...SHARDS], shades('abcd', 'vein')));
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
// Where a vein ends in the open, shards have grown out of the rock. One model for each side they can look to.
for (const [name, [axis, out]] of Object.entries(WAYS)) {
  const others = [0, 1, 2].filter((i) => i !== axis);
  FLORA['fulgurite_bud_' + name] = shape('fulgurite_bud_' + name, 'fulgurite', [[8, 8, 3, 6], [5, 9.5, 2, 4], [10.5, 6, 2, 4.5], [9, 11, 2, 3], [6, 5.5, 2, 2.5]].map(([a, b, wide, long], i) => {
    const [from, to] = [[0, 0, 0], [0, 0, 0]];
    [from[axis], to[axis]] = out ? [15.5, 16 + long] : [-long, 0.5];
    for (const [k, c] of [[others[0], a], [others[1], b]]) [from[k], to[k]] = [c - wide / 2, c + wide / 2];
    return { from, to, faces: Object.fromEntries(Object.keys(WAYS).map((side) => { const [w, h] = WAYS[side][0] === axis ? [wide, wide] : axis === 1 ? [wide, long] : WAYS[side][0] === 1 && axis === 2 ? [wide, long] : axis === 0 ? [long, wide] : [long, wide]; return [side, { uv: [2 + i, 2, 2 + i + w, 2 + h], texture: '#fulgurite_shards' }]; })) };
  }));
}
