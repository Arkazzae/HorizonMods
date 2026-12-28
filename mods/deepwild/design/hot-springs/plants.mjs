// Three plants of Hot Springs as block models. One pixel is one sixteenth of a block.
import { fromRows, hash, ink, put } from '../../../../shared/mobs/rig.mjs';
import { tile } from './blocks.mjs';

const assets = new URL('../../../../dist/hot-springs/assets/deepwild/', import.meta.url);

/** A picture on a tile: where it is, and what is drawn there. */
const on = (parts) => (u, v) => {
  for (const [x, y, w, h, draw] of parts) if (u >= x && v >= y && u < x + w && v < y + h) return draw(u - x, v - y, w, h);
  return null;
};
/** A box with one window of the tile for its sides, its top and its bottom. `turn` is `[origin, { x, y, z }]`. */
const box = (from, to, { side, up, down }, { turn, glow } = {}) => ({
  from,
  to,
  ...(turn && { rotation: { origin: turn[0], ...{ x: 0, y: 0, z: 0 }, ...turn[1] } }),
  ...(glow && { light_emission: glow, shade: false }),
  faces: Object.fromEntries(
    Object.entries({ up, down, north: side, south: side, west: side, east: side })
      .filter(([, w]) => w)
      .map(([name, [x, y, w, h]]) => [name, { uv: [x, y, x + w, y + h], texture: '#all' }]),
  ),
});
/** An upright picture seen from both sides. */
const card = ([x, y, z], [u, v, w, h], turn, glow) => ({
  from: [x - w / 2, y, z],
  to: [x + w / 2, y + h, z],
  rotation: { origin: [x, y, z], x: 0, y: 0, z: 0, ...turn },
  shade: false,
  ...(glow && { light_emission: glow }),
  faces: { south: { uv: [u, v, u + w, v + h], texture: '#all' }, north: { uv: [u + w, v, u, v + h], texture: '#all' } },
});
const shape = (name, picture, elements) => {
  put(
    assets,
    `models/block/${name}.json`,
    JSON.stringify({ ambientocclusion: false, textures: { particle: 'deepwild:block/' + picture, all: 'deepwild:block/' + picture }, elements }, null, 2) + '\n',
  );
  return elements;
};
const plant = (name, draw, elements) => {
  tile(name, draw);
  return shape(name, name, elements);
};
const around = (n, make, from = 0) => Array.from({ length: n }, (_, i) => make(from + (360 / n) * i, i)).flat();

/* -------------------------------------------------- Whistling Horsetail */

// Hollow stalks with a ring at every joint. Pressure from a geyser whistles through them. They stand on each other like
// bamboo, so the tall stalks are straight and have the same place in every block. The short ones lean and end where they grow.
const stalk = (u, v) => {
  const at = v % 8;
  if (at === 0) return ink('rust', u ? 1 : 2);
  if (at === 1) return ink('crust', u ? 3 : 4);
  return ink('algae', (u ? 2 : 4) - (at === 7 ? 1 : 0) + (hash(u, v, 3) > 0.8 ? 1 : 0));
};
const WHORL = fromRows(['a......a', '.a.aa.a.', '..abba..'], { a: ink('algae', 5), b: ink('algae', 3) });
/** A stalk with its top in this block, or one that goes on if it is 16 high. */
const reed = (x, z, h, lean = 0, yaw = 0) =>
  box([x, 0, z], [x + 2, h, z + 2], { side: [0, 0, 2, h], ...(h < 16 && { up: [2, 0, 2, 2] }) }, lean ? { turn: [[x + 1, 0, z + 1], { x: lean, y: yaw }] } : {});
/** Thin leaves around a joint of a stalk. */
const whorl = (x, y, z) => [45, -45].map((yaw) => card([x + 1, y, z + 1], [4, 0, 8, 3], { y: yaw }));
const [A, B] = [[5, 5], [9, 8]];
/** The models by where they are used: alone, at the foot, in the middle and at the top of a tall one. */
export const HORSETAIL = {
  alone: {
    whistling_horsetail: [reed(...A, 15), reed(...B, 11), reed(4, 10, 6, 7, 200), ...whorl(A[0], 7, A[1]), ...whorl(B[0], 3, B[1])],
    whistling_horsetail_low: [reed(...A, 10), reed(...B, 6), reed(10, 3, 4, 9, 300), ...whorl(A[0], 2, A[1])],
    whistling_horsetail_sprout: [reed(...A, 4), reed(...B, 7, 4, 80), reed(4, 10, 3, 8, 200)],
  },
  foot: {
    whistling_horsetail_foot: [reed(...A, 16), reed(...B, 16), reed(4, 10, 11, 5, 200), reed(10, 3, 5, 9, 300), ...whorl(A[0], 8, A[1])],
    whistling_horsetail_foot_thin: [reed(...A, 16), reed(...B, 16), reed(10, 3, 9, 7, 300), ...whorl(B[0], 8, B[1])],
  },
  middle: {
    whistling_horsetail_middle: [reed(...A, 16), reed(...B, 16), ...whorl(A[0], 8, A[1]), ...whorl(B[0], 0, B[1])],
    whistling_horsetail_middle_bare: [reed(...A, 16), reed(...B, 16), ...whorl(B[0], 8, B[1])],
  },
  top: {
    whistling_horsetail_top: [reed(...A, 13), reed(...B, 5), ...whorl(A[0], 5, A[1])],
    whistling_horsetail_top_even: [reed(...A, 6), reed(...B, 10), ...whorl(B[0], 2, B[1])],
    whistling_horsetail_top_short: [reed(...A, 3), reed(...B, 7)],
  },
};
tile('whistling_horsetail', on([[0, 0, 2, 16, stalk], [2, 0, 2, 2, (u, v) => ink('vent', u === v ? 0 : 1)], [4, 0, 8, 3, WHORL]]));
for (const models of Object.values(HORSETAIL)) for (const [name, elements] of Object.entries(models)) shape(name, 'whistling_horsetail', elements);

/* ------------------------------------------------------------ Embercup */

// A cup of warm water in a rosette. It melts the snow around it.
const LEAF = fromRows(['..a..', '.aba.', '.bcb.', 'abcba', 'abcba', '.bcb.', '..c..', '..c..'], { a: ink('ochre', 4), b: ink('rust', 4), c: ink('rust', 2) });
const cup = (u, v, w) => {
  if (v === 0) return u % 2 ? null : ink('ochre', 5);
  return ink('rust', [0, 5, 4, 3, 2][v] - (u === 0 || u === w - 1 ? 1 : 0));
};
const ember = (u, v, w, h) => {
  const edge = Math.min(u, v, w - 1 - u, h - 1 - v);
  return edge ? ink('ochre', 5) : ink('vent', 2);
};
export const EMBERCUP = plant(
  'embercup',
  on([[0, 0, 5, 8, LEAF], [5, 0, 6, 5, cup], [5, 5, 4, 4, ember], [9, 5, 2, 3, () => ink('algae', 2)], [11, 0, 4, 1, () => ink('rust', 2)]]),
  [
    ...around(6, (yaw, i) => card([8 + Math.sin((yaw * Math.PI) / 180), 0.5, 8 + Math.cos((yaw * Math.PI) / 180)], [0, 0, 5, 8], { x: i % 2 ? 66 : 48, y: yaw })),
    box([7, 0, 7], [9, 3, 9], { side: [9, 5, 2, 3] }),
    box([6, 3, 6], [10, 4, 10], { side: [11, 0, 4, 1], down: [11, 0, 4, 1] }),
    box([5, 4, 5], [11, 9, 6], { side: [5, 0, 6, 5] }),
    box([5, 4, 10], [11, 9, 11], { side: [5, 0, 6, 5] }),
    box([5, 4, 6], [6, 9, 10], { side: [6, 0, 4, 5] }),
    box([10, 4, 6], [11, 9, 10], { side: [6, 0, 4, 5] }),
    box([6, 4, 6], [10, 7.5, 10], { up: [5, 5, 4, 4] }, { glow: 11 }),
  ],
);

/* -------------------------------------------------------- Snowmelt Lily */

// It floats where snow falls into warm water, and drinks what melts.
const pad = (u, v, w, h) => {
  const [x, y] = [u - (w - 1) / 2, v - (h - 1) / 2];
  const far = Math.hypot(x, y);
  if (far > w / 2 || (Math.abs(x) < 1 && y > 1)) return null;
  return far > w / 2 - 1.2 ? ink('algae', 1) : ink('algae', 2 + (hash(u, v, 5) > 0.6 ? 1 : 0) + (Math.abs(Math.abs(x) - Math.abs(y)) < 0.6 ? 1 : 0));
};
const PETAL = fromRows(['.a.', 'aba', 'bcb', 'ccc', 'ccc', '.d.'], { a: ink('azure', 4), b: ink('azure', 5), c: ink('sinter', 5), d: ink('ochre', 5) });
export const LILY = plant(
  'snowmelt_lily',
  on([[0, 0, 12, 12, pad], [12, 0, 3, 6, PETAL], [12, 6, 2, 2, () => ink('ochre', 5)]]),
  [
    box([2, 0, 2], [14, 0.4, 14], { up: [0, 0, 12, 12], down: [0, 0, 12, 12] }),
    ...around(6, (yaw) => card([8, 0.4, 8], [12, 0, 3, 6], { x: 58, y: yaw })),
    ...around(5, (yaw) => card([8, 0.6, 8], [12, 0, 3, 6], { x: 28, y: yaw }), 20),
    box([7, 0.5, 7], [9, 2.5, 9], { side: [12, 6, 2, 2], up: [12, 6, 2, 2] }, { glow: 7 }),
  ],
);
