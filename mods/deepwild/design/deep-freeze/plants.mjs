// The five plants of Deep Freeze that answer to somebody, in every stage. All but the fan are drawn as if they grew up
// from a floor; the blockstate of Echo Blossom lays it against a wall.
import { fileURLToPath } from 'node:url';
import { fromRows, hash, ink, ramps } from '../../../../shared/mobs/rig.mjs';
import { around, bend, box, card, kit, off, on } from '../kit.mjs';
import { COLOURS } from './palette.mjs';

const assets = new URL('../../mod/assets/deepwild/', import.meta.url);
export const { PIXELS, tile, shape } = kit(assets, ramps(COLOURS));
/** The digits are steps of one ramp. */
const steps = (ramp, rows) => fromRows(rows, Object.fromEntries([0, 1, 2, 3, 4, 5].map((n) => [n, ink(ramp, n)])));
const grain = (ramp, low, seed) => (u, v, w) => ink(ramp, low + (hash(u, v, seed) > 0.62 ? 1 : 0) - (u === w - 1 ? 1 : 0));

/** Elements by plant and stage. */
export const PLANTS = {};
const plant = (name, stages, make) => {
  PLANTS[name] = Object.fromEntries(stages.map((stage) => [stage, shape(`${name}_${stage}`, name, make(stage))]));
};
const STAGES = ['closed', 'rising', 'open', 'folding', 'spent'];
/** Rising and folding look alike. */
const pick = (stage, by) => by[stage] ?? by.moving;

// Frost on the ice under every root.
tile('rime', (u, v) => {
  const [x, y] = [u - 7.5, v - 7.5];
  const far = Math.hypot(x, y);
  // Six needles with short barbs, around a loose middle.
  const turn = Math.atan2(y, x) / (Math.PI / 3);
  const arm = Math.abs(turn - Math.round(turn)) * far;
  const reach = 5.2 + hash(Math.round(turn), 1, 7) * 2.6;
  if (far < 2.6) return ink('ice', hash(u, v, 8) > 0.5 ? 4 : 3);
  if (far > reach) return null;
  if (arm < 0.5) return ink('ice', far > reach - 1.3 ? 5 : 4);
  return arm < 1.5 && hash(u, v, 9) > 0.62 ? ink('ice', 4) : null;
});
const FLAT = [0, 0, 16, 16];
const rime = (roof = false) => box([0, roof ? 15.95 : 0.05, 0], [16, roof ? 15.95 : 0.05, 16], { [roof ? 'down' : 'up']: FLAT }, { tile: 'rime' });

/* -------------------------------------------------------- Echo Blossom */

// A bell that is shut tight until the ice rings. Open, it is a wide star with gold inside.
const PETAL = steps('teal', ['..5..', '.545.', '.434.', '54345', '43234', '43234', '32123', '32123', '.212.', '.111.']);
const SEPAL = steps('teal', ['.1.', '121', '121', '010', '.0.']);
const TONGUE = fromRows(['.a.', 'aba', 'bcb', 'bcb', '.d.'], { a: ink('gold', 5), b: ink('gold', 4), c: ink('gold', 3), d: ink('gold', 1) });
const STAMEN = fromRows(['aa', 'ab', '.c', '.c', '.c', '.d', '.d'], { a: ink('gold', 5), b: ink('gold', 3), c: ink('gold', 3), d: ink('gold', 1) });
tile('echo_blossom', on([
  [0, 0, 5, 10, PETAL],
  [5, 0, 3, 5, SEPAL],
  [8, 0, 3, 5, TONGUE],
  [11, 0, 2, 7, STAMEN],
  [5, 5, 4, 3, grain('teal', 0, 11)],
  [9, 5, 2, 2, (u, v) => ink('gold', u + v ? 4 : 5)],
  [5, 8, 4, 4, grain('teal', 1, 12)],
]));
// Its roots: frosted threads that run over the wall.
tile('echo_root', (u, v) => {
  const [x, y] = [u - 7.5, v - 7.5];
  const far = Math.hypot(x, y);
  const turn = (Math.atan2(y, x) + 0.35 * Math.sin(far * 0.9)) / ((2 * Math.PI) / 7);
  const arm = Math.abs(turn - Math.round(turn)) * far * 0.9;
  const reach = 5 + hash(Math.round(turn), 2, 13) * 4;
  if (far > reach || arm > 0.62) return null;
  return ink('teal', far > reach - 1.4 ? 5 : far > reach - 3 ? 3 : hash(u, v, 14) > 0.6 ? 2 : 1);
});
plant('echo_blossom', STAGES, (stage) => {
  const [low, high] = pick(stage, { closed: [14, -13], moving: [38, 26], open: [60, 84], spent: [72, 112] });
  const wide = pick(stage, { closed: 2.4, moving: 2.2, open: 2, spent: 2 });
  return [
    box([0, 0.05, 0], [16, 0.05, 16], { up: FLAT }, { tile: 'echo_root' }),
    box([6, 0, 6], [10, 3, 10], { side: [5, 5, 4, 3], up: [5, 8, 4, 4] }),
    ...around(4, (yaw) => card(off(yaw, 2, 1), [5, 0, 3, 5], { x: 66, y: yaw }), 45),
    // Two rings of three, one inside the other, so the petals of the bud overlap.
    ...around(6, (yaw, i) => bend(off(yaw, wide - (i % 2) * 0.5, 2.6 + (i % 2) * 0.2), [0, 0, 5], yaw, [6, 4], [low - (i % 2) * 6, high - (i % 2) * 4])),
    ...(stage === 'spent' ? [] : [box([7, 3, 7], [9, stage === 'closed' ? 6 : 5, 9], { side: [9, 5, 2, 2], up: [9, 5, 2, 2] }, { glow: 9 })]),
    ...(stage === 'open' ? around(5, (yaw) => card(off(yaw, 1.4, 3), [8, 0, 3, 5], { x: 40, y: yaw }, 6), 30) : []),
    ...(stage === 'open' || stage === 'rising' || stage === 'folding' ? around(4, (yaw) => card(off(yaw, 0.8, 3), [11, 0, 2, 7], { x: stage === 'open' ? 17 : 8, y: yaw }, 10), 10) : []),
  ];
});

/* ---------------------------------------------------------- Cryococoon */

// Something small sleeps in a pod of spun ice. The threads leave gaps, and the warmth inside shows through them.
const spun = (seed) => (u, v, w, h) => {
  const band = (u + 2 * v + (hash(v >> 1, 0, seed) > 0.5 ? 1 : 0)) % 5;
  const edge = u === 0 || u === w - 1 || v === 0 || v === h - 1;
  if (!edge && band === 0) return null;
  if (!edge && hash(u, v, seed) > 0.86) return null;
  return ink('ice', band === 1 ? 5 : band === 2 ? 4 : band === 4 ? 2 : 3);
};
// The sleeper: a dark curl in amber light.
const SLEEPER = fromRows(['bccb', 'cddc', 'dKKd', 'dKdd', 'dKKd', 'cdKc', 'bccb'], { b: ink('gold', 2), c: ink('gold', 3), d: ink('gold', 5), K: ink('gold', 0) });
const strand = (seed) => (u, v) => (hash(u, v >> 1, seed) > 0.75 ? ink('ice', 5) : ink('ice', v % 3 ? 4 : 3));
tile('cryococoon', on([
  [0, 0, 6, 8, spun(21)],
  [6, 0, 6, 6, spun(22)],
  [0, 8, 4, 7, SLEEPER],
  [4, 8, 4, 2, (u) => ink('ice', [2, 4, 3, 2][u])],
  [8, 8, 4, 4, grain('ice', 3, 23)],
  [12, 0, 1, 16, strand(24)],
  [13, 0, 2, 4, (u, v) => (u ? ink('ice', 3) : ink('ice', 5 - (v >> 1)))],
  [4, 10, 2, 3, (u, v) => ink('ice', 5 - v)],
]));
/** A pod whose thick part is `high` pixels, hanging `drop` pixels under the ice and pushed aside. */
const pod = ([x, z], drop, high, yaw, lean = 0) => {
  const top = 16 - drop;
  const turn = [[x, 16, z], { x: lean, y: yaw }];
  const mid = (w, from, to, faces, more) => box([x - w / 2, from, z - w / 2], [x + w / 2, to, z + w / 2], faces, { turn, ...more });
  return [
    mid(4, top - 2, top, { side: [4, 8, 4, 2], up: [8, 8, 4, 4] }),
    mid(6, top - 2 - high, top - 2, { side: [0, 0, 6, high], up: [6, 0, 6, 6], down: [6, 0, 6, 6] }),
    mid(4, top - 2 - high + 0.5, top - 2.5, { side: [0, 8, 4, Math.min(7, high - 1)], down: [0, 8, 4, 4] }, { glow: 13 }),
    mid(4, top - 4 - high, top - 2 - high, { side: [4, 8, 4, 2], down: [8, 8, 4, 4] }),
    mid(2, top - 6 - high, top - 4 - high, { side: [4, 10, 2, 2], down: [4, 10, 2, 2] }),
    // One thick thread up to the ice and two that hold the pod from the sides.
    mid(1, top, 16, { side: [12, 0, 1, drop] }),
    ...[90, 270].map((side) => card([x, top - 1, z], [12, 0, 1, drop + 3], { x: 34, y: yaw + side })),
  ];
};
plant('cryococoon', ['closed', 'pair', 'long'], (stage) => [
  rime(true),
  ...{
    closed: () => pod([8, 8], 3, 7, 20),
    pair: () => [...pod([5, 5.5], 3, 6, 12, 3), ...pod([11.5, 11.5], 1, 4, 60, -4)],
    long: () => pod([8, 8], 2, 8, 65),
  }[stage](),
]);

/* ------------------------------------------------------------- Ice Fan */

// A shelf that opens like a hand fan. Its blades are coral near the wall and freeze towards the rim.
const BLADE = fromRows(['.55.', '5445', 'abba', 'bccb', 'bccd', 'ccde', 'cdde', 'cdee', '.de.', '.ee.'], {
  5: ink('ice', 5), 4: ink('ice', 4), a: ink('coral', 5), b: ink('coral', 4), c: ink('coral', 3), d: ink('coral', 2), e: ink('coral', 1),
});
const UNDER = fromRows(['.33.', '3223', 'cbbc', 'baab', 'baab', 'baab', 'baab', 'baaa', '.aa.', '.aa.'], {
  3: ink('ice', 3), 2: ink('ice', 2), a: ink('coral', 0), b: ink('coral', 1), c: ink('coral', 2),
});
const DRIP = fromRows(['5454', '4.34', '3..3', '...4'], { 5: ink('ice', 5), 4: ink('ice', 4), 3: ink('ice', 3) });
tile('ice_fan', on([
  [0, 0, 4, 10, BLADE],
  [4, 0, 4, 10, UNDER],
  [8, 0, 4, 1, (u) => ink('ice', u === 1 ? 5 : 4)],
  [8, 1, 4, 4, DRIP],
  [8, 5, 6, 4, grain('coral', 0, 31)],
  [0, 10, 10, 1, (u) => ink('coral', [5, 5, 4, 4, 3, 3, 3, 2, 2, 1][u])],
  [0, 11, 10, 1, (u) => ink('coral', [4, 3, 3, 2, 2, 2, 1, 1, 1, 0][u])],
]));
/** One blade: it starts at the wall, turns by `yaw` and rises by `tilt`. */
const blade = (y, long, yaw, tilt, thick, drip) => {
  const turn = [[8, y, 0], { x: tilt, y: yaw }];
  const parts = [
    {
      from: [6, y - thick, 0],
      to: [10, y, long],
      rotation: { origin: turn[0], x: 0, y: 0, z: 0, ...turn[1] },
      faces: {
        up: { uv: [0, long, 4, 0], texture: '#all' },
        down: { uv: [4, 0, 8, long], texture: '#all' },
        south: { uv: [8, 0, 12, 1], texture: '#all' },
        east: { uv: [0, 10, long, 11], texture: '#all' },
        west: { uv: [long, 11, 0, 12], texture: '#all' },
      },
    },
  ];
  if (drip) {
    parts.push({
      from: [6, y - thick - 3, long - 0.4],
      to: [10, y - thick + 1, long - 0.4],
      rotation: { origin: turn[0], x: 0, y: 0, z: 0, ...turn[1] },
      shade_direction_override: 'up',
      faces: { south: { uv: [8, 1, 12, 5], texture: '#all' }, north: { uv: [12, 1, 8, 5], texture: '#all' } },
    });
  }
  return parts;
};
/** Blades spread over `spread` degrees. Every other one lies a little lower, like the folds of a fan. */
const fan = (n, y, lengths, spread, tilt, thick, drip) =>
  Array.from({ length: n }, (_, i) => {
    const side = i - (n - 1) / 2;
    return blade(y - (i % 2 ? 0.5 : 0) - Math.abs(side) * 0.06, lengths[Math.abs(Math.round(side))], side * (spread / (n - 1)), tilt, thick, drip && i % 2 === 0);
  }).flat();
plant('ice_fan', STAGES, (stage) => [
  { ...box([0, 0, 0.05], [16, 16, 0.05], {}), faces: { south: { uv: FLAT, texture: '#rime' } } },
  box([5, 0, 0], [11, 3, 3], { side: [8, 5, 6, 3], down: [8, 5, 6, 3] }),
  ...fan(7, 4, [10, 10, 9, 8], 150, 0, 1, true),
  box([6, 9, 0], [10, 11.4, 2], { side: [8, 5, 4, 3], up: [8, 5, 4, 2], down: [8, 5, 4, 2] }),
  ...fan(stage === 'spent' ? 3 : 5, 12, [8, 8, 7], pick(stage, { closed: 26, moving: 84, open: 144, spent: 30 }), pick(stage, { closed: -40, moving: -20, open: 0, spent: 40 }), 1, false),
]);

/* -------------------------------------------------------- Frost Mimosa */

// Feathery leaves that shut and drop when somebody walks by. The puffs with the seeds stand free then.
const FROND = fromRows(['...5...', '..454..', '4.353.4', '.42324.', '4.323.4', '.42324.', '3.222.3', '.32123.', '3.212.3', '.21112.', '...1...', '...0...'],
  Object.fromEntries([0, 1, 2, 3, 4, 5].map((n) => [n, ink('lilac', n)])));
const SHUT = fromRows(['.4.', '.3.', '43.', '.34', '32.', '.23', '32.', '.23', '21.', '.12', '.1.', '.0.'], Object.fromEntries([0, 1, 2, 3, 4].map((n) => [n, ink('lilac', n)])));
const PUFF = fromRows(['.5.5.', '54445', '.434.', '54345', '.5.5.'], { 5: ink('rose', 5), 4: ink('rose', 4), 3: ink('rose', 2) });
const SEEDS = (u, v) => ink('rose', [[4, 3], [3, 1]][v & 1][u & 1]);
const STALK = (u, v) => ink('deep', v < 2 ? 5 : 4 - (v >> 2));
tile('frost_mimosa', on([
  [0, 0, 7, 12, FROND],
  [7, 0, 3, 12, SHUT],
  [10, 0, 5, 5, PUFF],
  [10, 5, 3, 3, SEEDS],
  [13, 5, 1, 10, STALK],
  [0, 12, 4, 3, grain('deep', 1, 41)],
  [4, 12, 4, 4, grain('deep', 2, 42)],
  [10, 8, 3, 2, (u, v) => (v ? ink('deep', 3) : u === 1 ? null : ink('deep', 4))],
]));
const HEADS = [[8, 7, 11], [5.6, 9.4, 8], [10.4, 9.8, 7]];
plant('frost_mimosa', STAGES, (stage) => {
  const calm = stage === 'closed';
  const window = calm ? [0, 0, 7] : [7, 0, 3];
  const [low, high] = pick(stage, { closed: [34, 78], moving: [48, 92], open: [58, 128], spent: [60, 126] });
  const size = pick(stage, { closed: 0.45, moving: 0.75, open: 1, spent: 0.9 });
  return [
    rime(),
    box([6, 0, 6], [10, 2, 10], { side: [0, 12, 4, 2], up: [4, 12, 4, 4] }),
    ...around(6, (yaw, i) => bend(off(yaw, 1.4, 1), window, yaw, [6, 6], [low - (i % 2) * 12, high - (i % 2) * 16])),
    ...HEADS.flatMap(([x, z, h], i) => {
      const top = Math.max(3, Math.round(h * size));
      const stem = card([x, 1, z], [13, 5, 1, top - 1], { y: 45 + i * 50 });
      if (stage === 'spent') return [stem, box([x - 1.5, top, z - 1.5], [x + 1.5, top + 1.6, z + 1.5], { side: [10, 8, 3, 2], down: [10, 9, 3, 1] })];
      const w = calm ? 2 : 3;
      const ball = box([x - w / 2, top, z - w / 2], [x + w / 2, top + w, z + w / 2], { side: [10, 5, w, w], up: [10, 5, w, w], down: [10, 5, w, w] }, { turn: [[x, top, z], { y: i * 31 }], glow: calm ? 0 : 6 });
      return calm ? [stem, ball] : [stem, ball, ...[0, 60, 120].map((yaw) => card([x, top - 1, z], [10, 0, 5, 5], { y: yaw + i * 20 }, 6)), { ...box([x - 2.5, top + 1.5, z - 2.5], [x + 2.5, top + 1.5, z + 2.5], { up: [10, 0, 5, 5], down: [10, 0, 5, 5] }, { glow: 6 }) }];
    }),
  ];
});

/* -------------------------------------------------------- Winter Heart */

// Thick shards of ice around a light that never thaws.
const SHARD = steps('ice', ['..5..', '.55..', '.545.', '54345', '54345', '43235', '43234', '43234', '32124', '32123', '.2112', '.101.']);
const SLIVER = steps('glow', ['.4.', '.43', '432', '432', '321', '321', '210', '.10']);
const crystal = (u, v, w, h) => {
  const edge = Math.min(u, v, w - 1 - u, h - 1 - v);
  return ink('glow', edge ? 5 : (u + v) % 3 === 0 ? 4 : 3);
};
tile('winter_heart', on([
  [0, 0, 5, 12, SHARD],
  [5, 0, 3, 8, SLIVER],
  [8, 0, 4, 4, crystal],
  [8, 4, 4, 4, (u, v) => ink('ice', 1 + ((u + v) % 3 === 0 ? 1 : 0))],
  [12, 0, 2, 2, () => ink('glow', 5)],
  [5, 8, 6, 2, grain('ice', 0, 51)],
  [5, 10, 6, 6, grain('ice', 1, 52)],
]));
plant('winter_heart', STAGES, (stage) => {
  const outer = pick(stage, { closed: [16, -15], moving: [36, 14], open: [58, 38], spent: [66, 58] });
  const inner = pick(stage, { closed: [6, -10], moving: [18, 4], open: [34, 16] });
  const y = pick(stage, { closed: 5, moving: 6.5, open: 8.5, spent: 2.6 });
  const heart = (size, window, glow) =>
    box([8 - size / 2, y - size / 2, 8 - size / 2], [8 + size / 2, y + size / 2, 8 + size / 2], { side: window, up: window, down: window }, { turn: [[8, y, 8], { x: 45, y: 20, z: 35 }], glow });
  return [
    rime(),
    box([5, 0, 5], [11, 2, 11], { side: [5, 8, 6, 2], up: [5, 10, 6, 6] }),
    ...around(6, (yaw, i) => bend(off(yaw, 2.6, 1), [0, 0, 5], yaw, [7, 5], outer.map((t) => t - (i % 2) * 7))),
    ...(stage === 'spent' ? [] : around(5, (yaw) => bend(off(yaw, 1.6, 1.8), [5, 0, 3], yaw, [4, 4], inner, 5), 30)),
    stage === 'spent' ? heart(3, [8, 4, 4, 4]) : heart(4, [8, 0, 4, 4], 15),
    ...(stage === 'open' ? around(3, (yaw, i) => { const [x, h, z] = off(yaw, 3.4, 11 + i * 1.3); return box([x - 0.5, h, z - 0.5], [x + 0.5, h + 1, z + 0.5], { side: [12, 0, 1, 1], up: [12, 0, 1, 1], down: [12, 0, 1, 1] }, { glow: 15 }); }) : []),
  ];
});
if (process.argv[1] === fileURLToPath(import.meta.url)) for (const [name, stages] of Object.entries(PLANTS)) console.log(name, Object.entries(stages).map(([s, e]) => `${s} ${e.length}`).join(', '));
