// What grows and hangs in the Brood Warrens: eggs, glands that light the way, cocoons with somebody in them, feelers that
// pull in when you come near, and fringes and sinews under the roof.
import { fromRows, hash, ink } from '../../../../shared/mobs/rig.mjs';
import { around, box, card, off, on } from '../kit.mjs';
import { beating, shape, steps, tile } from './blocks.mjs';

/** Every shade darker towards the bottom and at the two edges, so a box looks round. */
const round = (ramp, middle, seed) => (u, v, w, h) => {
  const edge = u === 0 || u === w - 1 ? 1 : 0;
  const lit = u === 1 + (w > 5 ? 1 : 0) && v > 0 && v < h - 2 ? 1 : 0;
  return ink(ramp, middle + lit - edge - (v > h * 0.7 ? 1 : 0) - (hash(u, v, seed) > 0.85 ? 1 : 0));
};
const plain = (ramp, step, seed) => (u, v) => ink(ramp, step + (hash(u, v, seed) > 0.75 ? 1 : 0));

/**
 * Skin of the nest that something grows out of. It wears the picture of the walls and beats with them. Under a roof its
 * sides are as dark as the roof, so that no rim shows.
 */
const root = ([a, b, c], [d, e, f], roof = true, texture = '#brood_flesh') => {
  const part = { from: [a, b, c], to: [d, e, f], ...(roof && { shade_direction_override: 'down' }), faces: {} };
  const face = (name, uv) => (part.faces[name] = { uv, texture });
  face('down', [a, 16 - f, d, 16 - c]);
  for (const name of ['north', 'south']) face(name, [a, 16 - e, d, 16 - b]);
  for (const name of ['west', 'east']) face(name, [c, 16 - e, f, 16 - b]);
  return part;
};

/* ---------------------------------------------------------------- eggs */

// A soft shell with spots that let the light of the acid through, like the spots on the eggs of the game.
const EGG = ['.33332..', '33443332', '34433ab2', '3433abb2', '33a33a22', '3abb3322', '3ab33322', '33333a21', '2333ab21', '.222221.'];
const eggSide = (hard) => {
  const spots = { a: ink('acid', 1 + hard, 4 + hard), b: ink('acid', 2 + hard, 6 + hard) };
  return (u, v) => fromRows(EGG, { ...steps('skin'), ...spots })(u, v) ?? ink('skin', v === 0 ? 3 : 1);
};
// Four lips that shut in a soft cross.
const LIPS = ['234432', '343343', '432234', '332233', '333333', '223322'];
beating('brood_egg', (hard) => on([
  [0, 0, 8, 10, eggSide(hard)],
  [8, 0, 6, 6, fromRows(LIPS, steps('skin'))],
  // The inside of an empty one.
  [8, 6, 6, 6, (u, v) => ink('flesh', u % 5 && v % 5 ? 0 : 2)],
  // A lip that stands open.
  [0, 10, 6, 4, fromRows(['..4...', '.432..', '43322.', '322211'], steps('skin'))],
  [8, 12, 8, 2, plain('skin', 2, 70)],
  [6, 10, 2, 4, plain('gum', 0, 71)],
]));
const ring = (x, z, r) => [x - r, z - r, x + r, z + r];
/** An egg of a size from 0 to 1 on the ground. */
const egg = (x, z, r, tall, yaw, open = false) => {
  const turn = [[x, 0, z], { y: yaw }];
  const [a, b, c, d] = ring(x, z, r);
  const [e, f, g, h] = ring(x, z, r - 1);
  const top = tall - 2;
  const waist = Math.min(Math.round(tall * 0.62), top - 1);
  const [i, j, k, l] = ring(x, z, r - 0.6);
  const glow = open ? {} : { glow: 5 };
  // A narrow foot, a round belly and a neck.
  const split = Math.round((10 * (top - waist)) / (top - 1));
  const parts = [
    box([e, 0, f], [g, 1, h], { side: [8, 12, 8, 1] }, { turn }),
    box([a, 1, b], [c, waist, d], { side: [0, split, 8, 10 - split], up: [8, 12, 8, 2], down: [8, 12, 8, 2] }, { turn, ...glow }),
    box([i, waist, j], [k, top, l], { side: [0, 0, 8, split], up: [8, 0, 6, 6] }, { turn, ...glow }),
  ];
  if (!open) return [...parts, box([e + 0.4, top, f + 0.4], [g - 0.4, tall - 1, h - 0.4], { side: [1, 0, 6, 1], up: [8, 0, 6, 6] }, { turn })];
  return [
    ...parts,
    box([e, top + 0.02, f], [g, top + 0.04, h], { up: [8, 6, 6, 6] }, { turn }),
    ...[0, 90, 180, 270].map((q) => {
      const at = ((q + yaw) * Math.PI) / 180;
      const lip = card([x + Math.sin(at) * (r - 0.6), top - 0.1, z + Math.cos(at) * (r - 0.6)], [0, 10, 6, 4], { x: 34 + (q % 180) / 9, y: q + yaw });
      const f = (r * 2 - 1.2) / 6;
      return { ...lip, from: [lip.from[0] + 3 - 3 * f, lip.from[1], lip.from[2]], to: [lip.to[0] - 3 + 3 * f, lip.from[1] + 4 * f, lip.to[2]] };
    }),
  ];
};
const CLUTCH = [[6, 6, 4, 13, 12], [11.5, 11, 3, 9, 50], [12, 4, 2.5, 7, -20], [4, 12.5, 2.5, 6, 30]];
const clutch = (n, open) => CLUTCH.slice(0, n).flatMap((e) => egg(...e, open));

/* --------------------------------------------------------------- glands */

const GLOW = ['.233332.', '23444432', '34555443', '34554443', '34544433', '23444332', '23433322', '.223322.'];
beating('acid_gland', (hard) => on([
  [0, 0, 8, 8, (u, v) => ink('acid', (+GLOW[v][u] || 1) + (hard > 1 ? 1 : 0) - (hard ? 0 : v > 4 ? 1 : 0))],
  [8, 0, 8, 8, (u, v) => ink('acid', (Math.hypot(u - 3.5, v - 3.5) < 2.2 + hard * 0.5 ? 4 : 2) + (hash(u, v, 75) > 0.6 ? 1 : 0))],
  [0, 8, 8, 4, round('flesh', 4, 76)],
  [8, 8, 8, 8, (u, v) => ink('flesh', (u + v) % 5 === 0 ? 2 : 3)],
  // The cord that it hangs on, and the straps of skin around it.
  [0, 12, 3, 4, round('flesh', 3, 77)],
  [4, 12, 1, 4, plain('skin', 2, 78)],
]));
const straps = around(4, (yaw) => {
  const [x, , z] = off(yaw, 4.05, 0);
  return { ...card([x, 5, z], [4, 12, 1, 4], { y: yaw }), to: [x + 0.5, 12, z] };
}, 0);
const GLAND = [
  root([5, 15, 5], [11, 16, 11]),
  root([5.7, 14, 5.7], [10.3, 15, 10.3]),
  box([6.5, 13, 6.5], [9.5, 14, 9.5], { side: [0, 12, 3, 1] }),
  box([4.5, 11, 4.5], [11.5, 13, 11.5], { side: [0, 8, 8, 2], up: [8, 8, 8, 8], down: [8, 8, 8, 8] }),
  box([4, 4, 4], [12, 11, 12], { side: [0, 0, 8, 7], down: [8, 0, 8, 8], up: [8, 0, 8, 8] }, { glow: 14 }),
  box([5, 3, 5], [11, 4, 11], { side: [1, 7, 6, 1], down: [9, 1, 6, 6] }, { glow: 14 }),
  ...straps,
];

/* -------------------------------------------------------------- cocoons */

// Silk goes round and round. In one place it is torn, and something looks out.
const WRAP = [
  '3344433223344433', '4433223344432233', '3322334443322334', '2233444332233444', '3344433223344433', '4432233444332233', '2233344433223344', '3344433223344432',
  '4433223344433223', '3322334443322334', '2233444332233444', '3344433223344332',
];
const silk = (u, v) => ink('silk', +WRAP[v % 12][u % 16]);
const TEAR = ['.11..', '1gg1.', '1gbg1', '1gbbg', '.1gb1', '..1g1', '...1.'];
tile('cocoon', (u, v) => {
  if (v < 12) return fromRows(TEAR, { 1: ink('silk', 0), g: ink('gum', 0), b: ink('bone', 4) })(u - 3, v - 3) ?? silk(u, v);
  if (u < 8) return u % 3 === 1 || (u + v) % 5 === 0 ? ink('silk', 3) : null;
  return ink('silk', (u + v) % 3 ? 2 : 1);
});
/** Only the front is torn. */
const torn = (part) => {
  for (const side of ['north', 'east', 'west']) part.faces[side].uv = part.faces[side].uv.map((n, i) => (i % 2 ? n : n + 8));
  return part;
};
const COCOON = [
  root([2.5, 15, 3.5], [13, 16, 12.5]),
  torn(box([4, 1, 4], [12, 13, 12], { side: [0, 0, 8, 12], up: [8, 12, 8, 4], down: [8, 12, 8, 4] })),
  torn(box([3.2, 3, 3.2], [12.8, 10, 12.8], { side: [0, 2, 8, 7], up: [8, 12, 8, 4], down: [8, 12, 8, 4] })),
  box([5, 0, 5], [11, 1, 11], { side: [8, 6, 6, 1], down: [8, 12, 6, 4] }),
  box([5.5, 13, 5.5], [10.5, 15, 10.5], { side: [8, 0, 5, 2], up: [8, 12, 5, 4] }),
  ...[20, 80, 140].map((y) => card([8, 13, 8], [0, 12, 8, 4], { y })),
];

/* ------------------------------------------------- feelers and fringes */

tile('feelers', on([
  [0, 0, 2, 12, (u, v) => ink('flesh', (v % 4 === 3 ? 2 : 4) - u + (v < 3 ? 1 : 0))],
  [2, 0, 3, 3, fromRows(['343', '432', '321'], steps('skin'))],
  // The end of a feeler is a wet eye spot.
  [5, 0, 3, 3, fromRows(['333', '3A2', '322'], { ...steps('skin'), A: ink('acid', 2) })],
  [8, 0, 3, 2, round('flesh', 3, 80)],
  [8, 2, 4, 4, (u, v) => ink('flesh', u > 0 && u < 3 && v > 0 && v < 3 ? 0 : 3)],
]));
const HOLES = [[8, 8, 0], [4, 5, 60], [11.5, 4.5, 200], [5, 12, 130], [12, 11.5, 300]];
const mounds = HOLES.map(([x, z]) => box([x - 1.5, 0, z - 1.5], [x + 1.5, 1.2, z + 1.5], { side: [8, 0, 3, 1], up: [8, 2, 4, 4] }));
const LONG = [12, 9, 10, 7, 8];
const FEELERS = {
  out: [
    ...mounds,
    ...HOLES.flatMap(([x, z, yaw], i) => {
      const half = Math.floor(LONG[i] / 2);
      const lean = 6 + i * 3;
      const [sin, cos] = [Math.sin((lean * Math.PI) / 180), Math.cos((lean * Math.PI) / 180)];
      const knee = [x + Math.sin((yaw * Math.PI) / 180) * sin * half, 1 + cos * half, z + Math.cos((yaw * Math.PI) / 180) * sin * half];
      const upper = [knee, { x: lean * 2.4, y: yaw }];
      const [a, b, c] = knee;
      return [
        box([x - 0.6, 0.6, z - 0.6], [x + 0.6, 1 + half, z + 0.6], { side: [0, 12 - half, 2, half] }, { turn: [[x, 1, z], { x: lean, y: yaw }] }),
        box([a - 0.5, b - 0.3, c - 0.5], [a + 0.5, b + half, c + 0.5], { side: [0, 12 - half * 2, 2, half] }, { turn: upper }),
        box([a - 1.1, b + half, c - 1.1], [a + 1.1, b + half + 2.2, c + 1.1], { side: [2, 0, 3, 3], up: [5, 0, 3, 3], down: [2, 0, 3, 3] }, { turn: upper, glow: 4 }),
      ];
    }),
  ],
  in: [...mounds, ...HOLES.map(([x, z]) => box([x - 0.8, 1.2, z - 0.8], [x + 0.8, 1.9, z + 0.8], { side: [2, 0, 3, 1], up: [5, 0, 3, 3] }))],
};
// Threads of skin that hang in tufts. They start in the tone of the roof, get lighter where they are stretched thin, and
// end in a drop.
const THREADS = [
  '2322332223233222', '3222232232322322', '32.223.232.32.23', '32.23..232..2.23', '32.33...32..2.33', '33..3...33..3.3.',
  '3...3....3..3.3.', '3...4....4..3.4.', '4...3....4....3.', '4...4....3....4.', 'b...4....4....a.', 'c...b....4....c.',
  '....c....4......', '.........b......', '.........c......', '................',
];
tile('brood_fringe', fromRows(THREADS, { ...steps('flesh'), b: ink('acid', 3), c: ink('acid', 4) }));
// Two or three tufts of different sizes, each out of a lump of the roof.
const tuft = (x, z, r, down, yaw) => [
  root([x - r, 15, z - r], [x + r, 16, z + r]),
  root([x - r + 1, 15 - down, z - r + 1], [x + r - 1, 15, z + r - 1]),
  ...[0, 1].map((i) => ({ ...card([x, 0.8 - down / 2, z], [i * 8, 0, 8, 16], { y: yaw + i * 80 }), shade_direction_override: 'west' })),
];
const FRINGES = [
  [...tuft(5, 5.5, 3.5, 1, 25), ...tuft(11, 10.5, 3, 0.6, 110)],
  [...tuft(9.5, 5, 3, 0.6, 70), ...tuft(5, 11, 3.5, 1, 160), ...tuft(12.5, 12, 2, 0.4, 20)],
  tuft(8, 8, 4, 1.2, 50),
];

/* -------------------------------------------------------------- sinews */

// What holds the lights over the mother: thinner from piece to piece, down to the cord of a gland.
const sinew = (top, bottom) => {
  const middle = (top + bottom) / 2;
  const slab = (wide, from, to, shift) => root([8 - wide + shift, from, 8 - wide - shift], [8 + wide + shift, to, 8 + wide - shift], false, '#all');
  return [slab(top, 11, 16, 0), slab(middle, 5, 11, 0.4), slab(bottom, 0, 5, 0)];
};

export const PROPS = {
  brood_eggs_1: shape('brood_eggs_1', 'brood_egg', clutch(1)),
  brood_eggs_2: shape('brood_eggs_2', 'brood_egg', clutch(2)),
  brood_eggs_4: shape('brood_eggs_4', 'brood_egg', clutch(4)),
  brood_eggs_empty: shape('brood_eggs_empty', 'brood_egg', clutch(3, true)),
  acid_gland: shape('acid_gland', 'acid_gland', GLAND),
  cocoon: shape('cocoon', 'cocoon', COCOON),
  feelers: shape('feelers', 'feelers', FEELERS.out),
  feelers_in: shape('feelers_in', 'feelers', FEELERS.in),
  ...Object.fromEntries(FRINGES.map((parts, i) => ['brood_fringe' + (i ? '_' + i : ''), shape('brood_fringe' + (i ? '_' + i : ''), 'brood_fringe', parts)])),
  brood_sinew_thick: shape('brood_sinew_thick', 'brood_sinew', sinew(6.5, 4.5)),
  brood_sinew: shape('brood_sinew', 'brood_sinew', sinew(4.5, 3)),
  brood_sinew_thin: shape('brood_sinew_thin', 'brood_sinew', sinew(3, 2.5)),
};
