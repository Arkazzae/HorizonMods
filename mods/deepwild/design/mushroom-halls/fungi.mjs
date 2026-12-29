// The fungi of Mushroom Halls that the game doesn't have: three for the ground, two for walls, threads for the ceiling,
// and the blocks of the giant ones. Shelf mushrooms are the game's own; solid.mjs
// draws its red and brown mushrooms and both Nether fungi.
import { fromRows, hash, ink, patch, ramps } from '../../../../shared/mobs/rig.mjs';
import { around, box, card, kit, on } from '../kit.mjs';
import { COMMON } from './palette.mjs';

export const assets = new URL('../../../../dist/mushroom-halls/assets/deepwild/', import.meta.url);
export const { PIXELS, tile, shape } = kit(assets, ramps(COMMON));

const RAD = Math.PI / 180;
const steps = (ramp) => Object.fromEntries([...'0123456'].map((d) => [d, ink(ramp, +d)]));
export const key = (ramp, more = {}) => ({ ...steps(ramp), ...more });
/** Small drawings stamped on a tile that repeats. `base` is what lies between them. */
const stamped = (base, stamps) => (u, v) => {
  for (const [rows, x, y, colours] of stamps) {
    const c = fromRows(rows, colours)((u - x + 16) % 16, (v - y + 16) % 16);
    if (c) return c;
  }
  return base(u, v);
};

/* ------------------------------------------------------- giant ones */

const SCALE = { a: ink('scale', 0), b: ink('scale', 1), c: ink('scale', 2), h: ink('cream', 5) };
const CURLS = [['.hh.', 'bccb', '.aa.'], ['hhh.', '.bcb', '..a.'], ['.h.', 'bcb', '.a.']];
const paper = (u, v) => ink('cream', 4 - (patch(u, v, 3) < 0 ? 1 : 0));
tile('inkcap_block', stamped(paper, [[CURLS[0], 1, 1, SCALE], [CURLS[1], 9, 0, SCALE], [CURLS[2], 6, 5, SCALE], [CURLS[0], 12, 6, SCALE], [CURLS[1], 1, 9, SCALE], [CURLS[2], 9, 10, SCALE], [CURLS[2], 14, 12, SCALE], [CURLS[2], 5, 13, SCALE]]));
// The edge of the bell melts into ink. Each number is where the ink starts in a column.
const MELT = [6, 5, 7, 9, 8, 6, 4, 5, 7, 8, 10, 9, 7, 6, 5, 7];
tile('inkcap_hem', (u, v) => {
  const below = v - MELT[u];
  if (below < -4) return v < 2 && (u === 3 || u === 4 || u === 11) ? SCALE.b : paper(u, v);
  if (below < -2) return ink('cream', below < -3 ? 2 : 1);
  if (below < 0) return ink('ink', below < -1 ? 4 : 3);
  return ink('ink', below < 2 ? 2 : (u === 2 || u === 9 || u === 13) && below < 6 ? 3 : (u + v) % 7 === 0 ? 1 : 0);
});
const DRIPS = [3, 1, 0, 6, 7, 2, 0, 0, 4, 1, 0, 9, 8, 3, 0, 1];
tile('ink_drips', (u, v) => (v < DRIPS[u] ? ink('ink', v === DRIPS[u] - 1 ? 2 : u === 3 || u === 11 ? 1 : 0) : null));
// The gills below a hat run away from the stem: a bright edge, its side and the dark between two of them.
const GILLS = [
  '4210310421104210',
  '4210310421104210',
  '3210310421103210',
  '3210310321103210',
  '4210310321204210',
  '4210410321204210',
  '4210410321204200',
  '3210410421203200',
  '3210310421203210',
  '3200310421104210',
  '4200310421104210',
  '4210310321104210',
  '4210310321103210',
  '4210410321103210',
  '3210410421103210',
  '3210410421104210',
];
const gills = (ramp, shades) => fromRows(GILLS, Object.fromEntries([...shades].map((shade, i) => [i, ink(ramp, +shade)])));
tile('inkcap_gills', gills('gill', '01234'));
tile('red_mushroom_gills', gills('lamella', '01234'));
tile('brown_mushroom_gills', gills('bolete', '22344'));
// At the edge they are ink already, with drops about to fall.
const DROP = [['4', '3'], ['.4', '43']];
tile('inkcap_gills_wet', stamped(gills('ink', '00123'), [[DROP[0], 3, 4, key('ink')], [DROP[1], 9, 10, key('ink')], [DROP[0], 14, 13, key('ink')]]));

// The folds of a chanterelle run down its side and join on the way.
const FOLDS = [
  '4424434424434424',
  '4424434424434424',
  '5424432444324434',
  '4424432444324435',
  '3442432443324434',
  '3442442443324344',
  '3443224453244344',
  '3543243443243344',
  '3444243432443324',
  '3344243432443244',
  '1344243342443244',
  '3344133342433144',
  '4343243344133244',
  '4343243344233424',
  '4423324344323424',
  '4424324344243424',
];
tile('chanterelle_side', fromRows(FOLDS, key('kurka')));
const DIMPLE = ['.33.', '3223', '.33.'];
tile('chanterelle_top', stamped((u, v) => ink('kurka', 4 + (patch(u, v, 12) > 0 && hash(u >> 1, v, 4) > 0.4 ? 1 : 0) - (patch(u, v, 15) < 0 ? 1 : 0)), [[DIMPLE, 2, 3, key('kurka')], [DIMPLE, 11, 9, key('kurka')], [['.3', '3.'], 7, 13, key('kurka')]]));

// Pale drops on turquoise skin, like dew.
const DROPS = [['.44.', '4554', '4554', '.33.'], ['.4.', '454', '.3.'], ['45', '34'], ['4']];
tile('glowcap_block', stamped((u, v) => ink('cap', 2 + (patch(u, v, 21) > 0 ? 1 : patch(u, v, 22) < 0 ? -1 : 0)), [[DROPS[0], 2, 2, key('cap')], [DROPS[1], 10, 5, key('cap')], [DROPS[2], 6, 11, key('cap')], [DROPS[1], 13, 13, key('cap')], [DROPS[3], 8, 1, key('cap')], [DROPS[3], 1, 9, key('cap')], [DROPS[2], 13, 0, key('cap')]]));
tile('glowcap_gills', gills('cap', '23445'));

/* --------------------------------------------------- on the ground */

tile('chanterelle', on([
  [0, 0, 6, 6, fromRows(['.4554.', '444444', '433345', '443234', '444344', '.4444.'], key('kurka'))],
  [0, 6, 6, 2, fromRows(['555455', '343434'], key('kurka'))],
  [0, 8, 4, 2, fromRows(['3434', '2323'], key('kurka'))],
  [4, 8, 2, 4, fromRows(['32', '43', '43', '54'], key('kurka'))],
  [6, 0, 4, 4, fromRows(['4554', '4334', '4334', '4444'], key('kurka'))],
  [6, 4, 4, 2, fromRows(['5545', '3434'], key('kurka'))],
  [10, 0, 2, 2, fromRows(['54', '44'], key('kurka'))],
  [10, 2, 6, 6, fromRows(['323232', '232323', '321132', '231123', '323232', '232323'], key('kurka'))],
]));
const HORN = { side: [0, 6, 6, 2], up: [0, 0, 6, 6], down: [10, 2, 6, 6] };
const horn = (x, z, turn) => {
  const o = [[x, 0, z], turn];
  return [
    box([x - 1, 0, z - 1], [x + 1, 4, z + 1], { side: [4, 8, 2, 4] }, { turn: o }),
    box([x - 2, 3, z - 2], [x + 2, 5, z + 2], { side: [0, 8, 4, 2], down: [10, 2, 4, 4] }, { turn: o }),
    box([x - 3, 5, z - 3], [x + 3, 7, z + 3], HORN, { turn: o }),
    // The rim is never even: it curls up in two places.
    box([x - 3, 7, z - 2], [x - 2, 8, z + 1], { side: [0, 6, 3, 1], up: [1, 0, 1, 3] }, { turn: o }),
    box([x, 7, z + 2], [x + 3, 8, z + 3], { side: [0, 6, 3, 1], up: [1, 0, 3, 1] }, { turn: o }),
  ];
};
const bud = (x, z, h, turn) => [
  box([x - 1, 0, z - 1], [x + 1, h, z + 1], { side: [4, 8, 2, h] }, { turn: [[x, 0, z], turn] }),
  box([x - 2, h, z - 2], [x + 2, h + 2, z + 2], { side: [6, 4, 4, 2], up: [6, 0, 4, 4], down: [10, 2, 4, 4] }, { turn: [[x, 0, z], turn] }),
];

// Young, grown and melting: three ages of the same mushroom.
tile('inkcap', on([
  [0, 0, 4, 7, fromRows(['4554', '4b54', '45b4', 'b444', '4343', '3e3e', 'dedd'], key('cream', { b: ink('scale', 1), e: ink('ink', 4), d: ink('ink', 1) }))],
  [4, 0, 4, 4, fromRows(['4b54', '5cc4', '4c5b', '4544'], key('cream', { b: ink('scale', 1), c: ink('scale', 2) }))],
  [8, 0, 3, 5, fromRows(['454', '5b4', '44b', 'b54', '343'], key('cream', { b: ink('scale', 2) }))],
  [11, 0, 3, 3, fromRows(['454', '5b5', '454'], key('cream', { b: ink('scale', 2) }))],
  [14, 0, 2, 9, fromRows(['32', '43', '43', '53', '43', '43', '42', '43', '53'], key('cream'))],
  [0, 7, 6, 6, fromRows(['.2112.', '223212', '123321', '213432', '122221', '.1212.'], key('ink'))],
  [6, 7, 6, 3, fromRows(['121212', '0.01.0', '...0..'], key('ink'))],
  [6, 10, 4, 4, fromRows(['0101', '1010', '0101', '1010'], key('ink'))],
  [10, 10, 6, 3, fromRows(['010010', '0.0..0', '...0..'], key('ink'))],
]));
const INKCAP = [
  box([4, 0, 5], [6, 9, 7], { side: [14, 0, 2, 9] }, { turn: [[5, 0, 6], { z: 4, x: -3 }] }),
  box([3, 5, 4], [7, 12, 8], { side: [0, 0, 4, 7], down: [6, 10, 4, 4] }, { turn: [[5, 0, 6], { z: 4, x: -3 }] }),
  box([4, 12, 5], [6, 13, 7], { side: [5, 1, 2, 1], up: [5, 1, 2, 2] }, { turn: [[5, 0, 6], { z: 4, x: -3 }] }),
  box([10, 0, 10], [11, 2, 11], { side: [14, 0, 1, 2] }),
  box([9, 1, 9], [12, 6, 12], { side: [8, 0, 3, 5], up: [11, 0, 3, 3], down: [11, 0, 3, 3] }, { turn: [[10, 0, 10], { z: -6 }] }),
  box([11, 0, 3], [12, 8, 4], { side: [14, 0, 1, 8] }, { turn: [[11, 0, 3], { z: -8 }] }),
  box([8.5, 8, 0.5], [14.5, 9, 6.5], { side: [6, 7, 6, 1], up: [0, 7, 6, 6], down: [6, 10, 4, 4] }, { turn: [[11, 0, 3], { z: -8 }] }),
  ...[[0, 6.4], [0, 0.6]].map(([, z]) => ({ from: [8.5, 5, z], to: [14.5, 8, z], rotation: { origin: [11, 0, 3], x: 0, y: 0, z: -8 }, faces: { south: { uv: [10, 10, 16, 13], texture: '#all' }, north: { uv: [16, 10, 10, 13], texture: '#all' } } })),
];

// Coral fungus: thick arms that lean out and fork, each with a pale tip.
tile('coral_fungus', on([
  [0, 0, 6, 6, fromRows(['122221', '223332', '233432', '234332', '223322', '121221'], key('coral'))],
  [0, 6, 6, 2, fromRows(['232322', '101110'], key('coral'))],
  [6, 0, 2, 6, fromRows(['33', '23', '32', '22', '21', '12'], key('coral'))],
  [8, 0, 2, 6, fromRows(['34', '33', '23', '32', '12', '11'], key('coral'))],
  [10, 0, 1, 5, fromRows(['4', '4', '3', '3', '2'], key('coral'))],
  [11, 0, 1, 5, fromRows(['4', '3', '3', '2', '2'], key('coral'))],
  [6, 6, 2, 2, fromRows(['34', '43'], key('coral'))],
  [8, 6, 1, 1, () => ink('coral', 4)],
]));
/** An arm that leans towards `yaw`, with its two twigs. */
const arm = (yaw, lean, far, high, wide) => {
  const [x, , z] = [8 + Math.sin(yaw * RAD) * far, 0, 8 + Math.cos(yaw * RAD) * far];
  const turn = [[x, 1, z], { x: lean, y: yaw }];
  const skin = [6 + (wide ? 2 : 0), 0, 2, high];
  const twig = (dx, dz, up, tall, i) => box([x + dx, 1 + up, z + dz], [x + dx + 1, 1 + up + tall, z + dz + 1], { side: [10 + i, 0, 1, tall], up: [8, 6, 1, 1] }, { turn });
  return [
    box([x - 1, 1, z - 1], [x + 1, 1 + high, z + 1], { side: skin, up: [6, 6, 2, 2] }, { turn }),
    twig(-2, -0.5, high - 2, 4, 0),
    twig(1, 0, high - 1, 5, 1),
    twig(-0.5, 1, high - 3, 3, 0),
  ];
};

/* -------------------------------------------------------- on walls */

// Lion's mane: tiers of soft white spines. Everything on a wall has it at z 16, like the game's shelf mushroom.
const SPINES = [6, 8, 7, 5, 8, 6, 8, 7];
const spines = (u, v) => (v < SPINES[u] ? ink('mane', v === SPINES[u] - 1 ? 2 : u % 3 === 1 ? 3 : v < 2 ? 4 : u % 2 ? 4 : 5) : null);
tile('lions_mane', on([
  [0, 0, 8, 8, spines],
  [8, 0, 8, 8, (u, v) => ink('mane', 4 + (patch(u, v, 41) > 0 ? 1 : patch(u, v, 41) < 0 ? -1 : 0))],
  [0, 8, 6, 5, (u, v) => { const long = [4, 5, 3, 5, 4, 3][u]; return v < long ? ink('mane', v === long - 1 ? 2 : u % 2 ? 3 : 4) : null; }],
  [6, 8, 8, 2, fromRows(['55455545', '44344434'], key('mane'))],
]));
const curtain = (x0, x1, z, y, [u, v, w, h]) => ({ from: [x0, y - h, z], to: [x1, y, z], shade_direction_override: 'up', faces: { north: { uv: [u, v, u + w, v + h], texture: '#all' }, south: { uv: [u + w, v, u, v + h], texture: '#all' } } });
const flap = (x, z0, y, [u, v, w, h]) => ({ from: [x, y - h, z0], to: [x, y, z0 + w], shade_direction_override: 'up', faces: { west: { uv: [u, v, u + w, v + h], texture: '#all' }, east: { uv: [u + w, v, u, v + h], texture: '#all' } } });
const tier = (x0, x1, y, z, thick, pic) => [
  box([x0, y, z], [x1, y + thick, 16], { side: [6, 8, x1 - x0, thick], up: [8, 0, x1 - x0, 16 - z], down: [8, 0, x1 - x0, 16 - z] }),
  curtain(x0, x1, z, y, pic),
  curtain(x0, x1, z + 2, y, pic),
  flap(x0, z, y, [pic[0], pic[1], Math.min(pic[2], 16 - z), pic[3]]),
  flap(x1, z, y, [pic[0], pic[1], Math.min(pic[2], 16 - z), pic[3]]),
];

// Oyster mushrooms: cold blue fans that grow over one another.
tile('oyster', on([
  [0, 0, 8, 7, fromRows(['.334433.', '33433343', '23333332', '34332334', '44333344', '54444445', '.555555.'], key('oyster'))],
  [0, 7, 8, 2, fromRows(['55455545', '43343433'], key('oyster'))],
  [8, 0, 8, 7, (u, v) => ink('cream', (u + (v > 3 ? 1 : 0)) % 2 ? 3 : 4)],
  [8, 7, 7, 2, fromRows(['3443433', '2332322'], key('oyster'))],
  [0, 9, 4, 3, fromRows(['3434', '2323', '1212'], key('cream'))],
]));
const fan = (x, y, z, w, h, tip) => [
  box([x, y, z], [x + w, y + h, 16], { side: [0, 7, w, h], up: [0, 0, w, Math.min(7, 16 - z)], down: [8, 0, w, Math.min(7, 16 - z)] }, { turn: [[x + w / 2, y, 16], { x: tip }] }),
  box([x + w / 2 - 2, y - 2, 12], [x + w / 2 + 2, y, 16], { side: [0, 9, 4, 2], down: [0, 9, 4, 3] }),
];

/* ------------------------------------------------- from the ceiling */

const THREADS = [9, 0, 13, 4, 0, 16, 7, 0, 11, 15, 0, 6, 12, 0, 8, 3];
tile('hanging_hyphae', (u, v) => {
  return v < THREADS[u] ? ink('hypha', v === THREADS[u] - 1 ? 3 : 2 - (v > 9 ? 0 : 1) + (hash(u, v >> 1, 51) > 0.7 ? 1 : 0)) : null;
});
const upright = (yaw, name = 'all') => ({ ...card([8, 0, 8], [0, 0, 16, 16], { y: yaw }, 0, name) });

export const FUNGI = {
  chanterelle: shape('chanterelle', 'chanterelle', [...horn(6, 6, { x: -7, z: 6 }), ...bud(11, 10, 3, { z: -9, x: 5 }), ...bud(5, 12, 1, { x: 8 })]),
  inkcap: shape('inkcap', 'inkcap', INKCAP),
  coral_fungus: shape('coral_fungus', 'coral_fungus', [
    box([5, 0, 5], [11, 2, 11], { side: [0, 6, 6, 2], up: [0, 0, 6, 6] }),
    ...arm(20, 4, 0.5, 6, true),
    ...arm(75, 26, 2, 4),
    ...arm(150, 22, 2, 5, true),
    ...arm(222, 28, 2, 4),
    ...arm(300, 24, 2, 5),
  ]),
  lions_mane: shape('lions_mane', 'lions_mane', [...tier(5, 11, 12, 11, 2, [0, 8, 6, 5]), ...tier(4, 12, 8, 9, 2, [0, 0, 8, 8]), ...tier(5, 11, 3, 12, 1, [0, 8, 6, 5])]),
  oyster: shape('oyster', 'oyster', [...fan(1, 11, 9, 8, 2, 9), ...fan(8, 7, 9, 7, 2, 6), ...fan(2, 4, 10, 6, 2, 8), ...fan(10, 2, 12, 4, 1, 4)]),
  hanging_hyphae: shape('hanging_hyphae', 'hanging_hyphae', [upright(45), upright(135)]),
};
