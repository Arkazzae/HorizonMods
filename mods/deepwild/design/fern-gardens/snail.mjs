// The Moss Snail: a round shell that carries a garden, eyes on stalks, and a body that creeps in
// waves, grazes and hides. Every pixel is a sixteenth of a block.
import { Rig, clamp, clip, fromRows, hash, ink, patch, put, ramps, save } from '../../../../shared/mobs/rig.mjs';

const mod = new URL('../../mod/', import.meta.url);

/* ------------------------------------------------------------- palettes */

const COMMON = {
  moss: '2f431b 40591f 557327 6c8c30 87a53f a8c257',
  petal: '9c4378 d368a9 f3a9d4',
  eye: '14131a 2a2733 f4f7ea',
  hole: '120c0b 1d1412',
};
// The body and the shell go with what grows on it. `dull` mushrooms don't glow.
const SKINS = {
  default: {
    body: '40553a 547048 6b8c58 86a86c a5c386 c8dba6',
    hem: '9a8d58 b9ac70 d5c98c ebe2ac',
    shell: '4a2c20 653d29 855337 a56e47 c38c5c dcb07d',
    cap: '0f4a4d 176468 218587 37a9a2 6fcfc0 b9f3df',
    stem: '6f9c8c a3c9b0 d3ead0',
    blush: 'b98a5c',
  },
  red: {
    body: '5a4539 73594a 8f705d ab8a73 c5a78d dcc6ab',
    hem: 'a48768 c0a482 d9c29f eddcbd',
    shell: '54231f 713029 8f4436 ae5e47 c97f60 e0a583',
    cap: '6d0f14 8f1518 b4201f d1382d e85f47 fff3e0',
    stem: 'a8937a d3c1a4 efe4cb',
    blush: 'd0705c',
  },
  brown: {
    body: '39423f 4b5753 616f69 7b8a81 98a69a b8c3b3',
    hem: '87897b a5a795 c2c4b0 dcddca',
    shell: '34302a 4a443a 645c4d 817764 a0957e c0b69c',
    cap: '4d382a 664b38 82624a a07e60 bd9c7b d8bd9b',
    stem: 'a39880 c9bea3 e6dec8',
    blush: 'a98672',
  },
};
const skins = Object.fromEntries(
  Object.entries(SKINS).map(([name, skin]) => [name, Object.assign(ramps({ ...skin, ...COMMON }), { dull: name !== 'default' })]),
);
/** Light level of the caps. */
const GLOW = 9;

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -2, left: 0, right: 0, front: 0, back: -1 };
/** Wet skin: lighter on top, with rows of warts. */
const skin = (middle, seed) => (u, v, w, h, side, [x, y, z]) => {
  const wart = hash(Math.floor(x), Math.floor(y) * 3 + Math.floor(z), seed) > 0.86;
  return ink('body', middle + SHADE[side] + (patch(u, v, seed) < 0 ? -1 : 0) + (wart ? 1 : 0));
};
/** The pale edge of the foot, a little wavy. */
const hem = (u, v, w, h, side) => ink('hem', (side === 'up' ? 2 : 1) + (hash(u >> 1, v, 5) > 0.7 ? 1 : 0));

// The shell is a disc that stands on its edge. Its boxes share one picture, so the steps between them read as whorls.
// Rows go down and columns from the back to the front: 1 is the seam that winds to the middle, 5 catches the light.
const SPIRAL = [
  '..34444443..',
  '..45555554..',
  '344111111443',
  '451334443154',
  '441345554144',
  '341441134144',
  '341441514143',
  '331341114133',
  '331334441333',
  '223111113332',
  '..22333322..',
  '..12222221..',
];
const HUB = [9, -1];
const whorls = (u, v, w, h, side, [x, y, z]) => {
  if (side === 'left' || side === 'right') return ink('shell', +SPIRAL[Math.floor(HUB[0] + 6 - y)][Math.floor(z - HUB[1] + 6)]);
  // Growth rings run across the rim, and a ridge along its middle.
  const angle = Math.atan2(y - HUB[0], z - HUB[1]) + Math.PI;
  const ring = Math.floor(angle * 3.1) % 3 === 0;
  return ink('shell', 3 + (y > 12 ? 1 : y < 6 ? -1 : 0) + (Math.abs(x) < 1 ? 1 : 0) - (ring ? 1 : 0) - (Math.abs(x) > 4 ? 1 : 0));
};
/** Where the snail comes out: a pale lip around the dark. */
const lip = (u, v, w, h, side) => {
  if (side !== 'front') return ink('shell', 4 + (side === 'up' ? 1 : side === 'down' ? -2 : 0) - (patch(u, v, 9) < 0 ? 1 : 0));
  const gap = Math.min(u, w - 1 - u, v);
  return gap === 0 ? ink('shell', 5) : ink('hole', gap === 1 ? 1 : 0);
};

const moss = (seed) => (u, v, w, h, side) => {
  const flower = side === 'up' && hash(u, v, seed + 11) > 0.95;
  if (flower) return ink('petal', 1 + (hash(v, u, seed) > 0.5 ? 1 : 0));
  return ink('moss', 3 + SHADE[side] + patch(u, v, seed) - (side !== 'up' && v === h - 1 ? 1 : 0));
};
/** Moss that hangs down. Each number is how long a column is. */
const fringe = (long, seed) => (u, v) => {
  if (v >= long[u]) return null;
  return ink('moss', 3 - (v >> 1) + (patch(u, v, seed) > 0 ? 1 : 0) + (v === long[u] - 1 ? 1 : 0));
};
const FERN = fromRows(
  ['..a..a..', '.ab..ba.', '..ba.b..', 'a..bab.a', 'ba.bb.ab', '.bbcbbb.', '...cc...', '...cc...'],
  { a: ink('moss', 5), b: ink('moss', 4), c: ink('moss', 2) },
);
const BLOOM = fromRows(
  ['..p...', '.pqp..', '..p.p.', '..c.c.', '..cc..', '..c...'],
  { p: ink('petal', 1), q: ink('petal', 2), c: ink('moss', 4) },
);

/** A cap: spots on top, a bright rim, and gills below. */
const cap = (spots, seed) => (u, v, w, h, side) => {
  const glow = GLOW;
  if (side === 'down') return ink('cap', (u + v) % 2 ? 4 : 3, glow);
  if (side === 'up') {
    const spot = spots.some(([x, y]) => x === u && y === v);
    const corner = (u === 0 || u === w - 1) && (v === 0 || v === h - 1);
    return ink('cap', spot ? 5 : corner ? 1 : 3 + (patch(u, v, seed) < 0 ? -1 : 0), glow);
  }
  return ink('cap', v === h - 1 && h > 1 ? 2 : hash(u, v, seed + 1) > 0.82 ? 5 : 3, glow);
};
const stem = (u, v, w, h, side) => ink('stem', side === 'down' ? 0 : v === 0 ? 0 : 1 + (u === 0 ? 1 : 0));

// The face, from the front: a small smile, and cheeks.
const FACE = ['445544', '444444', '344443', 'bk33kb', '23kk32'];
const face = (u, v) => {
  const c = FACE[v][u];
  return c === 'k' ? ink('body', 0) : c === 'b' ? ink('blush', 0) : ink('body', +c);
};
/** An eyeball. The pupil looks forward and out, around the edge of the ball. */
const eyeball = (out) => (u, v, w, h, side) => {
  const near = side === 'front' ? (out > 0 ? u : 2 - u) : side === (out > 0 ? 'left' : 'right') ? 4 - u : -1;
  // `near` counts columns from the inner edge of the front around the corner.
  if (v > 0 && near >= 1 && near <= 2) return v === 1 && near === 1 ? ink('eye', 2) : ink('eye', v === 2 && near === 2 ? 1 : 0);
  return ink('body', side === 'up' ? 5 : side === 'down' ? 1 : v === 0 ? 5 : 4);
};

/* --------------------------------------------------------------- bones */

const CROP = ['cap_big', 'cap_mid', 'shelf'];
// Where the neck and the head turn, and the feet of the eyestalks for the left side. The clips need them too.
const NECK = [0, 2, 4];
const HEAD = [0, 5, 9];
const STALK = [1.5, 9, 10.5];
const LONG = 4;

function snail() {
  const rig = new Rig();
  rig.bone('body', null, [0, 0, 0]);
  rig
    .bone('foot', 'body', [0, 0, 0])
    .box([-4, 0, -7], [4, 1, 7], hem)
    .box([-3, 1, -7], [3, 3, 7], { down: null, rest: skin(2, 1) });
  rig
    .bone('tail', 'body', [0, 0, -6])
    .box([-3, 0, -10], [3, 1, -7], { front: null, rest: hem })
    .box([-2, 1, -10], [2, 2, -7], { front: null, down: null, rest: skin(2, 2) });
  rig.bone('tail_tip', 'tail', [0, 0, -10]).box([-2, 0, -13], [2, 1, -10], { front: null, rest: hem });

  // Nothing that is stretched has children, or they would be bent out of shape. The clips keep the parts together.
  rig.bone('neck', 'body', NECK).box([-2, 1, 3], [2, 6, 10], skin(2, 3));
  rig.bone('head', 'body', HEAD).box([-3, 4, 7], [3, 9, 12], { front: face, rest: skin(3, 4) });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const across = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [x, y, z] = [s * STALK[0], STALK[1], STALK[2]];
    const [a, b] = across(1, 2);
    rig.bone('stalk_' + name, 'head', [x, y, z]).box([a, y, z - 0.5], [b, y + LONG, z + 0.5], { up: null, down: null, rest: skin(4, 5) });
    const [c, d] = across(0, 3);
    rig.bone('eye_' + name, 'head', [x, y, z]).box([c, y, z - 1.5], [d, y + 3, z + 1.5], eyeball(s));
    const [e, f] = across(2, 3);
    rig.bone('feeler_' + name, 'head', [s * 2.5, 6, 12], [32, s * 14, 0]).box([e, 6, 11], [f, 7, 13], { back: null, rest: skin(3, 6) });
  }

  rig
    .bone('shell', 'body', [0, 3, 0], [-7, 0, 0])
    .box([-4, 3, -5], [4, 15, 3], whorls)
    .box([-4, 5, -7], [4, 13, 5], whorls)
    .box([-5, 5, -5], [5, 13, 3], whorls)
    .box([-6, 7, -3], [6, 11, 1], whorls)
    .box([-3, 3, 3], [3, 10, 7], { back: null, rest: lip });
  rig
    .bone('moss', 'shell', [0, 14, -1])
    .box([-5, 14, -6], [5, 16, 4], moss(20))
    .box([-4, 12, -8], [4, 14, -4], { front: null, rest: moss(21) })
    .card(0, 5.06, [10, -6], [14, 4], fringe([2, 3, 2, 1, 1, 2, 3, 1, 1, 2], 22))
    .card(0, -5.06, [10, -6], [14, 4], fringe([1, 2, 1, 1, 3, 2, 1, 2, 3, 1], 23))
    .card(2, 4.06, [-5, 10], [5, 14], fringe([4, 3, 2, 1, 2, 1, 1, 2, 4, 3], 24))
    .card(2, -8.06, [-4, 8], [4, 12], fringe([1, 3, 4, 2, 3, 4, 2, 1], 25));
  rig.bone('fern', 'moss', [-2, 16, -4], [-14, 0, 10]).card(2, -4, [-6, 16], [2, 24], FERN).card(0, -2, [16, -8], [24, 0], (u, v) => FERN(v, 7 - u));
  rig.bone('bloom', 'moss', [-3, 16, 1], [6, 30, 8]).card(2, 1, [-6, 16], [0, 22], BLOOM);

  // The crop. What is left after the harvest are its stumps in the moss.
  rig.bone('stumps', 'moss', [0, 16, 0]).box([1, 16, -2], [3, 17, 0], stem).box([-2, 16, 0], [-1, 17, 1], stem);
  rig
    .bone('cap_big', 'moss', [2, 16, -1], [-5, 0, -8])
    .box([1, 16, -2], [3, 19, 0], stem)
    .box([-1, 18, -4], [5, 20, 2], cap([[1, 1], [4, 2], [2, 4]], 30))
    .box([0, 20, -3], [4, 21, 1], { down: null, rest: cap([[1, 2], [2, 0]], 31) });
  rig
    .bone('cap_mid', 'moss', [-1.5, 16, 0.5], [8, 0, 12])
    .box([-2, 16, 0], [-1, 18, 1], stem)
    .box([-4, 17, -2], [0, 19, 2], cap([[1, 2], [3, 0]], 32));
  // Shelves that grow out of the shell.
  rig
    .bone('shelf', 'shell', [5, 8, -3], [0, 0, -6])
    .box([4, 7, -6], [8, 8, -2], cap([[2, 1]], 33))
    .box([-7, 9, -4], [-4, 10, -1], cap([[1, 1]], 34));
  return rig;
}

/* --------------------------------------------------------------- clips */

const STEP = 0.1;
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
/** 0 before `from`, 1 after `to`. */
const over = (t, from, to) => smooth((t - from) / (to - from));

const sin = (degrees) => Math.sin((degrees * Math.PI) / 180);
const cos = (degrees) => Math.cos((degrees * Math.PI) / 180);
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const add = (a, b) => a.map((v, i) => v + b[i]);
const minus = (a, b) => a.map((v, i) => v - b[i]);
/** Turns a vector around x, then z, by degrees, as a bone does. */
const turned = ([x, y, z], [a, , c]) => {
  const [p, q] = [y * cos(a) - z * sin(a), y * sin(a) + z * cos(a)];
  return [x * cos(c) - p * sin(c), x * sin(c) + p * cos(c), q];
};

// Inside the shell the head is small, and its eyestalks point out of the opening.
const SMALL = 0.6;
const INSIDE = [0, 1.1, 4.1];

/**
 * A pose from a few numbers. `out` is how far it is out of its shell and `eyes` how far the eyes are, 0 to 1;
 * `creep` is where the wave under its foot stands, in turns, or null when it rests.
 */
function posed({ out = 1, eyes = [1, 1], look = 0, nod = 0, bend = 0, creep = null, breath = 0, sway = 0, chew = 0, drop = 0, rock = 0, wobble = 0 }) {
  const w = (late) => (creep === null ? 0 : wave(creep, 1, late));
  const neck = mix([0, 0, 0], [bend - 14 + w(0) * -5, 0, 0], out);
  // The front reaches out, then the shell and the tail are pulled along.
  const reach = 1 + w(0) * 0.12;
  const free = add(NECK, turned(minus(HEAD, NECK).map((v) => v * reach), neck));
  const head = mix(INSIDE, free, out);
  const body = SMALL + (1 - SMALL) * out;
  const tucked = 0.35 + 0.65 * out;
  const foot = Math.max(0.05, over(out, 0.3, 1));
  const turn = {
    tail: [0, w(0.5) * 3 + sway * 2, 0],
    neck,
    head: [(nod + w(0.12) * 5 + chew * 4) * out, look * 16 * out, look * 3 * out],
    feeler_l: [w(0.2) * 12 + chew * 18 + sway * 5, 0, 0],
    feeler_r: [w(0.45) * 12 - chew * 18 - sway * 5, 0, 0],
    shell: [w(0.3) * 3 + rock, 0, w(0.05) * 1.2 + rock * 0.3],
    fern: [w(0.45) * 5 + sway * 2 + wobble * 8, 0, wobble * 6],
    bloom: [w(0.5) * 6 + wobble * 9, 0, sway * 3],
    cap_big: [w(0.4) * 2 + wobble * 5, 0, wobble * 4],
    cap_mid: [w(0.45) * 3 - wobble * 6, 0, sway],
    shelf: [0, 0, wobble * 3],
  };
  const move = {
    head: minus(head, HEAD),
    tail: [0, 0, w(0.55) * 0.9 + 5 * (1 - out)],
    shell: [0, Math.max(0, w(0.3)) * 0.5 - 3 * drop + breath * 0.2, w(0.3) * 0.5],
  };
  const size = {
    foot: [foot, foot, foot],
    tail: [foot, foot, foot * (1 + w(0.55) * 0.12)],
    neck: [tucked, tucked, tucked * reach],
    head: [body, body, body],
  };
  for (const [i, name, s] of [[0, 'l', 1], [1, 'r', -1]]) {
    const long = Math.max(0.05, eyes[i]);
    const stalk = mix([90, 0, 0], [8 - 10 * w(0.35) + sway * 3 * s - nod * 0.6, 0, s * (-13 - sway * 2) + look * -7], out);
    turn['stalk_' + name] = stalk;
    size['stalk_' + name] = [1, long, 1];
    // The ball stays upright on the end of its stalk, and looks where the head looks and a little further.
    turn['eye_' + name] = [-nod * 0.7 * out, look * 14, 0];
    move['eye_' + name] = add(turned([0, LONG * long, 0], stalk), [0, -1.5 * (1 - out), 0]);
  }
  return { turn, size, move };
}
const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
/** One eye goes in and comes out again. */
const blink = (t, at) => 1 - 0.75 * (over(t, at, at + 0.2) - over(t, at + 0.35, at + 0.7));

const CLIPS = {
  idle: film(6, true, (t) => ({
    eyes: [blink(t, 1.4), blink(t, 3.9)],
    look: 0.6 * (over(t, 1.9, 2.5) - over(t, 3.2, 3.8)) - 0.7 * (over(t, 4.5, 5) - over(t, 5.3, 5.9)),
    breath: wave(t, 3),
    sway: wave(t, 3),
  })),
  walk: film(1.6, true, (t) => ({ creep: t / 1.6, eyes: [1, 1] })),
  graze: film(2.4, true, (t) => ({ bend: 34, nod: 24, chew: wave(t, 0.4), eyes: [0.8, blink(t, 1.2) * 0.8], sway: wave(t, 2.4), breath: wave(t, 2.4) })),
  // The eyes go first, then everything at once, and the shell sits down.
  hide: film(0.8, false, (t) => ({
    eyes: [1 - over(t, 0, 0.15), 1 - over(t, 0.05, 0.2)],
    out: 1 - over(t, 0.1, 0.45),
    drop: over(t, 0.3, 0.5),
    rock: 6 * (over(t, 0.4, 0.5) - over(t, 0.5, 0.65)) - 3 * (over(t, 0.55, 0.65) - over(t, 0.65, 0.8)),
    wobble: Math.exp(-Math.max(0, t - 0.45) * 7) * wave(t, 0.3) * over(t, 0.4, 0.5) * (1 - over(t, 0.7, 0.8)),
  })),
  // One eye, then the other, a look around, and out it comes.
  peek: film(3.4, false, (t) => ({
    out: over(t, 2.4, 3.2),
    eyes: [over(t, 0.3, 0.8), over(t, 0.8, 1.2)],
    look: 0.9 * (over(t, 1.2, 1.5) - over(t, 1.7, 2.1)) - 0.9 * (over(t, 1.7, 2.1) - over(t, 2.4, 2.7)),
    drop: 1 - over(t, 2.4, 3),
    rock: -3 * (over(t, 2.4, 2.8) - over(t, 2.9, 3.3)),
  })),
  // Somebody picks its mushrooms.
  harvest: film(0.8, false, (t) => ({
    eyes: [1 - 0.7 * (over(t, 0, 0.15) - over(t, 0.45, 0.8)), 1 - 0.7 * (over(t, 0.05, 0.2) - over(t, 0.4, 0.75))],
    rock: 4 * wave(t, 0.27) * (1 - over(t, 0.2, 0.8)),
    wobble: wave(t, 0.2) * (1 - over(t, 0.3, 0.8)),
  })),
};

const rig = snail();
save({
  id: 'moss_snail',
  rig,
  skins,
  clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])),
  options: { crop: CROP },
  code: new URL('src/models/', mod),
  assets: new URL('assets/deepwild/', mod),
  source: 'design/fern-gardens/snail.mjs',
});

// The mushrooms on its back fall as well, and the mod knows which ones they are.
const some = (name, min, max) => ({
  type: 'minecraft:item',
  name: 'minecraft:' + name,
  modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }],
});
const pools = [some('slime_ball', 0, 2), some('moss_carpet', 1, 2)].map((entry) => ({ rolls: 1, entries: [entry] }));
put(new URL('data/deepwild/', mod), 'loot_table/entities/moss_snail.json', JSON.stringify({ type: 'minecraft:entity', pools }, null, 2) + '\n');
