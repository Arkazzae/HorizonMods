// The Sandman (Piaskun): a heap of sand in a dark tunnel, with two eyes. It gets up, throws sand and doesn't go into the
// light. What lightning does to sand it also does to him: he turns into glass and stays as he stood.
import { fromRows, hash, ink, ramps, Rig } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { cast, dist, during, filmed, loot, mod, over, some, wave } from './film.mjs';

const GLASS = 'a3bab2 b8ccc4 cbdcd5 dcebe4 ecf6f1 ffffff';
const skins = {
  default: ramps({ sand: 'b99f6b c9b27c d5c496 dacfa3 e3dbb0 edebcb', band: 'b0935c c4a873 cfb886', dark: '1c1510 2e2318 463626', eye: 'c9741f ffb63d ffe9a8', shard: '9fb0a8 c9d6cc e8efe6 ffffff', stone: '7b6a55 978570 b3a28a' }),
  red: ramps({ sand: '8f4614 a9551b b8621f c56d28 d2793a e08b4c', band: '6f3411 86410f 9c4e19', dark: '1c0f0a 2f1a10 47281a', eye: 'c9741f ffb63d ffe9a8', shard: '9fb0a8 c9d6cc e8efe6 ffffff', stone: '5f3a28 7a4e38 966a50' }),
  glass: { ...ramps({ sand: GLASS, band: '94ada5 a9c0b8 bed1ca', dark: '56726d 6b8882 829d97', eye: '829d97 9db5ae b8ccc4', shard: 'c8c2ad efecde fbfaf4 ffffff', stone: 'aea892 c8c2ad dedac8' }), dull: true },
};

/* ------------------------------------------------------------- pictures */

const LIT = { up: 1, down: -2, left: 0, right: 0, front: 0, back: -1 };
/** Sand, with the grains of the game's: mostly one tone, some a step off. Darker towards the ground. */
const sand = (seed, base = 3) => (u, v, w, h, side) => {
  const n = hash(u, v, seed);
  const low = side === 'up' || side === 'down' ? 0 : v > h * 0.72 ? -1 : 0;
  return ink('sand', base + LIT[side] + low + (n > 0.78 ? 1 : n < 0.03 ? -2 : n < 0.2 ? -1 : 0));
};
/** The same with drawn layers over it: `x` and `X` are the dark lines that wind left, a stone is `s`. */
const layered = (seed, rows, base = 3) => {
  const over = fromRows(rows, { x: ink('band', 1), X: ink('band', 0), o: ink('band', 2), l: ink('sand', 5), s: ink('stone', 1), S: ink('stone', 2), t: ink('stone', 0) });
  const plain = sand(seed, base);
  return (u, v, ...more) => over(u, v) ?? plain(u, v, ...more);
};
const HEAP = layered(1, ['................', '..oxxo.....oxx..', 'xxo..oxxxxxo..xx', '................']);
const CHEST = layered(2, ['..............', '..ll......ll..', '.oxxo....oxxo.', 'xo..oxxxxo..ox', '......ll......', '..........sS..', '.oxxo.....ts..', 'xo..oxxo....ox', '......oxxxxo..', '..............'], 3);
const BACK = layered(3, ['..............', '.....ll.......', 'oxxo....oxxxo.', '...oxxxxo...ox', '..............', '..sS..........', '..ts...oxxo...', 'xo...oxo..oxxx', '.oxxxo........', '..............'], 3);
const WAIST = layered(4, ['............', 'xo...oxxo...', '.oxxxo..oxxx', '............', '...oxxo.....', 'xxxo..oxxxxo'], 2);
const FACE = fromRows(['3322222233', '3211111123', '2100000012', '2100000012', '20yY00Yy02', '2000000002', '2100000012', '2110000112', '3211111123'], {
  0: ink('dark', 0), 1: ink('dark', 1), 2: ink('dark', 2), 3: ink('sand', 1), y: ink('eye', 1, 14), Y: ink('eye', 2, 14),
});
const arm = (seed) => layered(seed, ['....', '.ox.', 'xo.o', '....', '....', 'ox.o', '..xo', '....', '....', 'xo.o', '.ox.', '....'], 3);
const glass = (u, v, w, h, side) => ink('shard', side === 'up' ? 3 : (side === 'left' ? 2 : 1) + (v < 2 ? 1 : 0));
/** Sand that runs off an edge. */
const run = (lengths, seed) => (u, v) => (v < lengths[u % lengths.length] ? ink('sand', 3 - (v > lengths[u % lengths.length] - 2 ? 1 : 0) - (hash(u, v, seed) > 0.7 ? 1 : 0)) : null);

/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
rig.bone('heap', 'root', [0, 0, 0]).box([-8, 0, -7], [8, 3, 7], HEAP).box([-7, 3, -6], [6, 5, 5], layered(5, ['.............', '..oxxo...oxxo'], 3));
rig.bone('waist', 'root', [0, 4, 0]).box([-6, 4, -4.5], [6, 10, 4.5], WAIST);
rig.bone('chest', 'waist', [0, 9, 0], [8, 0, 0]).box([-7, 9, -5], [7, 18, 5], { front: CHEST, back: BACK, rest: sand(6, 3) }).box([-5, 17, -6], [5, 20, 2], sand(7, 3));
rig.bone('drip', 'chest', [0, 9, 0]).card(2, 5.05, [-7, 5], [7, 9], run([1, 3, 2, 4, 2, 1, 3, 1, 2, 4, 3, 1, 2, 1], 8)).card(2, -5.05, [-7, 5], [7, 9], run([2, 1, 3, 2, 4, 3, 1, 2, 1, 3, 4, 2, 1, 2], 9)).card(0, 7.05, [5, -5], [9, 5], run([1, 3, 2, 1, 4, 2, 3, 1, 2, 1], 10)).card(0, -7.05, [5, -5], [9, 5], run([2, 1, 4, 2, 1, 3, 2, 4, 1, 2], 11));
// The face lies deep in a hood of sand, and the hood slumps to the back like the crest of a dune.
rig
  .bone('head', 'chest', [0, 18, 2])
  .box([-5, 17, -2], [5, 26, 6], { front: FACE, rest: sand(12, 3) })
  .box([-6, 25, -3], [6, 28, 8], layered(13, ['............', 'oxxo..oxxxxo', '....oo......'], 3))
  .box([4, 16.5, 5], [6, 25, 8], sand(14, 3))
  .box([-6, 16.5, 5], [-4, 25, 8], sand(15, 3))
  .box([-4, 28, -4], [4, 30, 4], sand(16, 3))
  .box([-3, 30, -5], [2, 31, 0], sand(17, 3));
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(7, 11);
  const [c, d] = span(6.5, 11.5);
  rig.bone('arm_' + name, 'chest', [s * 8, 17, 0], [-10, 0, s * 6]).box([a, 7, -2], [b, 19, 2], arm(20 + s));
  rig.bone('hand_' + name, 'arm_' + name, [s * 9, 7, 0]).box([c, 1.5, -2.5], [d, 8, 2.5], sand(23 + s, 3)).card(2, 0, [c, -2.5], [d, 1.5], run([2, 4, 3, 1, 2], 25));
}
// Glass from the storms of long ago sticks in its back.
for (const [i, [x, y, tilt, side, tall]] of [[-3, 17, -38, 14, 7], [2, 18, -30, -10, 9], [4.5, 14, -44, -24, 5]].entries())
  rig.bone('shard_' + i, 'chest', [x, y, -4], [tilt, 0, side]).box([x - 1, y, -5], [x + 1, y + tall, -3], glass);

/* --------------------------------------------------------------- clips */

/** `up` 0 is a heap with eyes in it, 1 is the whole Sandman. */
function posed({ up = 1, sway = 0, nod = 0, look = 0, arms = 0, swing = 0, throwing = 0, twist = 0, slide = 0, blink = 0 }) {
  const low = 1 - up;
  const turn = {
    waist: [slide * 6, twist * 10, sway * 2],
    chest: [-nod * 0.4 - throwing * 14, twist * 16, sway * 3],
    head: [nod - low * 4 + throwing * 10, look * 30, sway * -3],
    drip: [0, 0, 0],
    arm_l: [-arms * 60 + swing * 24 - low * 40, 0, low * 30], arm_r: [-arms * 60 - swing * 24 - throwing * 130 - low * 40, 0, -low * 30],
    hand_l: [-arms * 16, 0, 0], hand_r: [-arms * 16 - throwing * 20, 0, 0],
  };
  const grow = 0.06 + up * 0.94;
  return {
    turn,
    size: { heap: [1 + low * 0.12, 1 + low * 0.35 + sway * 0.02, 1 + low * 0.12], waist: [1, 1, 1], arm_l: [grow, grow, grow], arm_r: [grow, grow, grow], drip: [1, grow, 1], ...Object.fromEntries([0, 1, 2].map((i) => ['shard_' + i, [1, 1, 1]])) },
    move: { root: [0, 0, 0], waist: [0, -low * 7, 0], chest: [0, -low * 6.5, 0], head: [0, -low * 5.5 - blink * 1.5, low * 1.5] },
  };
}
const film = filmed(posed);
const CLIPS = {
  // Only a heap. Now and then it blinks.
  lurk: film(5, true, (t) => ({ up: 0, sway: 0.3 * wave(t, 5), look: 0.7 * (during(t, 1, 2.2) - during(t, 3, 4.2)) })),
  rise: film(2.4, false, (t) => { const u = over(t, 0.3, 1.5); return { up: u, sway: 2 * wave(t, 0.3) * during(t, 0.2, 1.5), arms: 0.9 * during(t, 1.1, 2.3, 0.3), nod: 14 * during(t, 0.4, 1.3) - 16 * during(t, 1.4, 2.2) }; }),
  // Back into the ground, once there is nobody left or it got too bright.
  sink: film(1.6, false, (t) => { const u = 1 - over(t, 0.2, 1.3); return { up: u, sway: 1.6 * wave(t, 0.3) * during(t, 0.1, 1.3), arms: 0.5 * during(t, 0, 0.7, 0.2), nod: 12 * during(t, 0.1, 1.2) }; }),
  idle: film(4, true, (t) => ({ sway: wave(t, 4), swing: 0.15 * wave(t, 4), nod: 3 * wave(t, 2), look: 0.5 * (during(t, 0.8, 1.8) - during(t, 2.4, 3.4)), arms: 0.1 })),
  walk: film(1.2, true, (t) => ({ sway: 1.4 * wave(t, 1.2), swing: 0.5 * wave(t, 1.2), arms: 0.55 + 0.05 * wave(t, 0.6), slide: 1, twist: 0.4 * wave(t, 1.2, 0.25), nod: 4 + 2 * wave(t, 0.6) })),
  // It reaches back into the wall of the tunnel and throws.
  throw: film(1.6, false, (t) => ({ throwing: during(t, 0.1, 0.8, 0.35) - 0.5 * during(t, 0.72, 1.2, 0.12), twist: -1.2 * during(t, 0.1, 0.75, 0.3) + during(t, 0.72, 1.2, 0.12), arms: 0.2, nod: 10 * during(t, 0.75, 1.3, 0.12) })),
  // Both arms come down on whoever is too close.
  slap: film(0.8, false, (t) => ({ arms: 1.9 * during(t, 0, 0.4, 0.2) + 0.3 * during(t, 0.36, 0.75, 0.1), nod: -12 * during(t, 0, 0.36, 0.14) + 16 * during(t, 0.34, 0.75, 0.1), slide: during(t, 0.3, 0.75, 0.1) })),
};
cast([mod, dist], CLIPS, { id: 'sandman', rig, skins, source: 'design/storm-caves/sandman.mjs' });
spawnEgg('sandman', ['#b99f6b', '#dacfa3', '#edebcb', '#e0912c']);
const sometimes = (chance, ...entries) => ({ rolls: 1, condition: { type: 'minecraft:random_chance', chance }, entries });
loot('entities/sandman', 'minecraft:entity', [some('minecraft:sand', 0, 2)], sometimes(0.35, some('deepwild:fulgurite_shard', 1, 2)));
loot('entities/sandman_red', 'minecraft:entity', [some('minecraft:red_sand', 0, 2)], sometimes(0.35, some('deepwild:fulgurite_shard', 1, 2)));
// What is left of the one that lightning turned into glass.
loot('gameplay/glass_sandman', 'minecraft:chest', [some('deepwild:fulgurite_shard', 4, 7)]);
