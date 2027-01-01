// The Glow Bud: its model, textures, clips, loot and spawn egg.
// Few big boxes, flat cards for the leaves, and colours of the lush caves: moss, spore blossom, glow berries.
// Shut, its head is a pointed flower bud on a stalk. The neck, the head and the vines are laid along curves by
// mod/src/bud/stalk.rs. Clips only move what hangs on the head: petals, pearl and lure.
//
//   node mods/deepwild/design/fern-gardens/glow-bud.mjs
import { THIN, Rig, clamp, clip, fromRows, hash, ink, patch, put, ramps, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
/** Light levels of the pearl and of the berries. */
const FAINT = 9;
const BRIGHT = 15;

/* ------------------------------------------------------------- palettes */

// From shadow to light.
const SKINS = {
  default: {
    green: '2c3f20 3a5226 4a672b 5c7d31 70943a 88ab45',
    petal: '5a1f45 7d3761 9c4378 b8508f d368a9 ea8cc3',
    vine: '26381d 344b22 456128 58792e 6e9137',
  },
  honey: {
    green: '40300f 574214 70571a 8a6e21 a5862b c0a03a',
    petal: '6b2c10 8c3f12 ad5416 cb6c1c e38a2c f4ad4c',
    vine: '38290e 4d3a12 655018 7f6720 9b8029',
  },
  rose: {
    green: '23333a 2f444c 3e5860 506d74 668489 809c9f',
    petal: '43235e 5b327d 75449c 9059b8 ab75d1 c79ae6',
    vine: '1f2d34 2b3e46 3a525a 4c6870 62808a',
  },
};
const COMMON = {
  tooth: '8d7b52 bfae7c e4d9b0 f6f0d4 ffffff',
  berry: 'a4521a d9822b f5b041 fbd977',
  root: '3f2c1c 523a25 664a30 7a5a3c',
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps({ ...skin, ...COMMON })]));

/* ------------------------------------------------------------- pictures */

// A picture gets the pixel, the size of the face and the side it lies on.
const SHADE = { up: 1, down: -1, left: 0, right: 0, front: 0, back: 0 };
const isWall = (side) => side !== 'up' && side !== 'down';

const plain = (ramp, middle, seed) => (u, v, w, h, side) =>
  ink(ramp, middle + SHADE[side] + patch(u, v, seed) + (isWall(side) && v === 0 ? 1 : 0) - (isWall(side) && v === h - 1 ? 1 : 0));
// A petal has three parts in a row: the foot, the middle and the tip. In the shut bud each leans this many degrees
// further inwards, and four petals make a cone with a square section.
const PART = 8;
const LEAN = [7, 22, 30];
const COLLAR = 8;
const sin = (degrees) => Math.sin((degrees * Math.PI) / 180);
/** How far the cone is from its middle after so many pixels along a petal, which is also half of the petal's width. */
const cone = (along) => LEAN.reduce((half, lean, k) => half - clamp(along - k * PART, 0, PART) * sin(lean), COLLAR);
/** The same in whole pixels for one row. A row that is too narrow would leave a hole in the shut bud. */
const half = (row) => Math.max(1, Math.ceil(cone(row) - 0.2));
/** One part of a petal. The deeper whorl is a step darker. */
const petal = (outer, part, seed, dim = 0) => (u, v, w) => {
  const row = part * PART + PART - 1 - v;
  const off = u < w / 2 ? w / 2 - 1 - u : u - w / 2;
  if (off >= half(row)) return null;
  const edge = off >= half(row + 1) || off === half(row) - 1;
  // Counted from the point of the tip.
  const y = 3 * PART - 1 - row;
  const vein = off === 0 || (y + 7 - off) % 6 === 0;
  if (outer) {
    // Green at the foot, and the colour of the flower shows at the point of the bud. A rib stays green for longer.
    const green = y + (hash(u, y >> 1, seed + 3) - 0.5) * 5 > (off < 1 ? 5 : 9);
    const step = patch(u, y, seed) + (vein ? -1 : 0) + (edge ? 1 : 0);
    return green ? ink('green', 2 + step) : ink('petal', (y < 4 ? 4 : 3) + step);
  }
  // Like a spore blossom: bright at the rim, dark at the heart, with blots like raw meat.
  const blot = hash(u >> 1, y >> 1, seed + 7) > 0.8;
  return ink('petal', (y < 5 ? 4 : y < 10 ? 3 : y < 16 ? 2 : 1) - dim + (edge ? 1 : 0) - (vein ? 1 : 0) - (blot && !edge ? 2 : 0));
};
/** What the petals grow from. Its front goes on where they end. */
const collar = (u, v, w, h, side) => {
  const gap = Math.min(u, v, w - 1 - u, h - 1 - v);
  const vein = u === v || u === w - 1 - v;
  if (side === 'front') return ink('petal', vein || gap > 3 ? 0 : 1);
  return ink('green', (side === 'back' ? 2 : 1) + patch(u, v, 51) + (vein ? -1 : 0));
};
/** A broad leaf that lies on the ground, the stalk at the top. */
const PAD = [5, 3, 2, 1, 0, 0, 0, 0, 0, 1, 2, 4];
const pad = (seed) => (u, v, w) => {
  const gap = Math.min(u, w - 1 - u);
  if (gap < PAD[v]) return null;
  const middle = gap >= w / 2 - 1;
  return ink('green', 3 + (middle ? 1 : (v + gap) % 4 === 0 ? -1 : 0) + (gap === PAD[v] ? -1 : 0) + (patch(u, v, seed) > 0 ? 1 : 0));
};
/** Stems have long streaks. */
const stem = (ramp, seed) => (u, v, w, h, side) => {
  const n = hash(u, v >> 1, seed);
  return ink(ramp, 2 + SHADE[side] + (n > 0.74 ? 1 : n < 0.2 ? -1 : 0));
};
const LEAVES = [
  ['..a.....', '.abb....', '..bb....', '.....c..', '....cbb.', '....bba.', '.....b..', '........'],
  ['.....a..', '....bba.', '....bb..', '..c.....', '.bbc....', '.abb....', '..b.....', '........'],
];
const LEAF_KEY = { a: ink('green', 5), b: ink('green', 3), c: ink('green', 2) };
const berry = (u, v, w, h, side) =>
  ink('berry', side === 'up' ? 0 : [3, 2, 2, 1][v] + (u > 0 && hash(u, v, 5) > 0.75 ? 1 : 0), side === 'up' ? 0 : BRIGHT);

const HINGE = 40;
/** The front of the collar behind the head. */
const BACK = -2.5;
const NECK = 4;
const JOINTS = 9;

/** What it hides. */
function pearl(rig) {
  const gold = (u, v, w, h, side) => ink('berry', (side === 'front' ? 1 : 0) + (hash(u, v, 91) > 0.6 ? 1 : 0));
  rig
    .bone('heart', 'maw', [0, HINGE, -1])
    .box([-5, HINGE - 5, BACK], [5, HINGE + 5, 1], { back: null, rest: plain('petal', 1, 90) })
    .box([-3, HINGE - 3, 1], [3, HINGE + 3, 4], { back: null, rest: gold });
  const stamen = fromRows(['..o..', '..o..', '..s..', '..s..', '..s..', '..s..'], { o: ink('berry', 3, BRIGHT), s: ink('petal', 4) });
  // Cards lie along z here, so the picture is turned: its tip points away from the hinge.
  for (let i = 0; i < 4; i++)
    rig
      .bone('stamen' + i, 'heart', [0, HINGE, 2], [0, 0, i * 90 + 45])
      .card(0, 0, [HINGE + 2, 2], [HINGE + 7, 8], (u, v) => stamen(v, 5 - u));
  rig.bone('pearl', 'heart', [0, HINGE, 4]).box([-2, HINGE - 2, 4], [2, HINGE + 2, 8], (u, v, w, h, side) =>
    ink('tooth', side === 'front' && u === 1 && v === 1 ? 4 : 3 - (u === 3 || v === 3 ? 1 : 0), FAINT));
}

/** A petal of flat parts, each hanging on the one before. */
function leaf(rig, names, parent, from, z, parts, dim) {
  names.forEach((name, k) => {
    const y = from + k * PART;
    const wide = half(parts[k] * PART);
    const [one, other] = [false, true].map((outer) => petal(outer, parts[k], 50 + dim, dim));
    // Longer by the thickness of a card, or light would come through the folds of the shut bud.
    rig.bone(name, k ? names[k - 1] : parent, [0, y, z]).card(2, z, [-wide, y - THIN], [wide, y + PART + THIN], one, other);
  });
}

function plant() {
  const rig = new Rig();
  rig
    .bone('base', null, [0, 0, 0])
    .box([-6, 0, -6], [6, 6, 6], { down: null, rest: plain('green', 2, 1) })
    .box([-4, 6, -4], [4, 9, 4], { down: null, rest: plain('green', 3, 2) });
  for (let i = 0; i < 4; i++) {
    rig.bone('pad' + i, 'base', [0, 2, 0], [[-9, -16, -7, -13][i], i * 90 + 45, 0]).card(1, 2, [-7, 6], [7, 18], pad(10 + (i % 2)));
    rig.bone('root' + i, 'base', [0, 0, 0], [0, i * 90, 0]).box([-2, 0, 6], [2, 3, 12], { back: null, down: null, rest: plain('root', 1, 20) });
  }
  // Neck and vines: every piece lies along +z from its joint, and the mod lays them on a curve.
  const thorn = { t: ink('tooth', 1) };
  for (let i = 0; i < NECK; i++)
    rig
      .bone('neck' + i, null, [0, 0, 0])
      .box([-2, -2, -1], [2, 2, 12], { front: null, back: null, rest: stem('green', 30 + i) })
      .card(0, 0, [2, 0], [4, 11], fromRows(['.t....t....', '.tt...tt...'], thorn));

  // The head is built shut, with the hinge of the petals at its back.
  rig.bone('maw', null, [0, HINGE, 0]).box([-4, HINGE - 4, -4], [4, HINGE + 4, -1], { front: null, rest: plain('green', 2, 3) });
  pearl(rig);
  // Four petals close over the head in a cone. They grow from the edges of a collar, and the whole flower twists
  // with it.
  rig.bone('collar', 'maw', [0, HINGE, BACK]).box([-COLLAR, HINGE - COLLAR, BACK - 1], [COLLAR, HINGE + COLLAR, BACK], collar);
  for (let i = 0; i < 4; i++) {
    rig.bone('whorl' + i, 'collar', [0, HINGE, BACK], [0, 0, i * 90]);
    leaf(rig, ['petal' + i, 'bend' + i, 'tip' + i], 'whorl' + i, HINGE + COLLAR, BACK, [0, 1, 2], 0);
    // Shorter ones grow from behind the collar and fill the gaps of the open flower. Shut, there is no room for them.
    rig.bone('under' + i, 'collar', [0, HINGE, BACK], [0, 0, i * 90 + 45]);
    leaf(rig, ['sepal' + i, 'point' + i], 'under' + i, HINGE + 7, BACK - 1.1, [1, 2], 1);
  }
  // The lure: glow berries on a stalk that bends over the point of the bud.
  const stalk = stem('vine', 70);
  rig
    .bone('lure', 'maw', [0, HINGE + 5, -3])
    .box([-0.5, HINGE + 4, -3.5], [0.5, HINGE + 12, -2.5], stalk)
    .box([-0.5, HINGE + 11, -2.5], [0.5, HINGE + 12, 10.5], { back: null, front: null, rest: stalk });
  rig.bone('twig', 'lure', [0, HINGE + 11.5, 10.5]).box([-0.5, HINGE + 11, 10], [0.5, HINGE + 12, 23], { back: null, rest: stalk });
  rig
    .bone('berries', 'twig', [0, HINGE + 11.5, 22.5])
    .box([-0.5, HINGE + 7, 22], [0.5, HINGE + 11, 23], { up: null, down: null, rest: stalk })
    .box([-2, HINGE + 3, 20.5], [2, HINGE + 7, 24.5], berry)
    .card(2, 22.5, [-4, HINGE + 5], [4, HINGE + 13], fromRows(LEAVES[0], LEAF_KEY));

  for (let i = 0; i < 4; i++)
    for (let j = 0; j < JOINTS; j++) {
      const seg = rig.bone('vine' + i + '_' + j, null, [0, 0, 0]);
      const r = j < 3 ? 1.5 : 1;
      seg.box([-r, -r, -0.5], [r, r, 8.5], { back: null, front: null, rest: stem('vine', 80 + ((i + j) % 3)) });
      if (j > 0) seg.card(j % 2, 0, [-4, 0], [4, 8], fromRows(LEAVES[(i + (j >> 1)) % 2], LEAF_KEY));
    }
  return rig;
}

/* --------------------------------------------------------------- clips */

// A pose of the head: spread of the petals, how far the lure is pulled back and size of the pearl, each 0 to 1.
/** How many degrees the feet of the open petals lean forward. */
const CUP = 38;
/** How steeply the shut bud points up. */
const TILT = 62;
/** How far the lure bends down over the shut bud. */
const DROOP = 5;
function posed({ bloom = 0, lure = 0, sway = 0, pearl = 1 }) {
  const turn = {
    lure: [-lure * 152, 0, sway * 0.5],
    twig: [DROOP * (1 - lure), 0, 0],
    // They hang straight down, however the bud is tilted.
    berries: [(TILT - DROOP) * (1 - lure) + lure * 95 + sway, 0, sway],
  };
  const size = { pearl: [pearl, pearl, pearl] };
  // The flower twists open, from a cross into an X.
  turn.collar = [0, 0, 45 * eased(bloom, 0.1, 1)];
  for (let i = 0; i < 4; i++) {
    // The tips let go first and curl back, then the middle gives way and at last the foot. Every other petal is late.
    const late = (i % 2) * 0.08;
    const breath = sway * (i % 2 ? 0.6 : -0.6) * bloom;
    const [foot, bend, tip] = [
      [90 + LEAN[0], CUP, 0.2, 0.92],
      [LEAN[1] - LEAN[0], -12 - CUP * 0.6, 0.1, 0.8],
      [LEAN[2] - LEAN[1], -34 - CUP * 0.3, 0, 0.66],
    ].map(([shut, open, from, to]) => shut + (open - shut) * eased(bloom, from + late, to + late));
    turn['petal' + i] = [foot + breath, 0, 0];
    turn['bend' + i] = [bend, 0, 0];
    turn['tip' + i] = [tip + breath, 0, 0];
    const grown = clamp(eased(bloom, 0.25, 0.85));
    size['sepal' + i] = [grown, grown, grown];
    turn['sepal' + i] = [foot * 0.7 - 14 - breath, 0, 0];
    turn['point' + i] = [-26 * grown, 0, 0];
  }
  return { turn, size };
}
/** How far something is that goes on softly while the flower opens from `from` to `to`. All of it goes along past 1. */
function eased(bloom, from, to) {
  const t = clamp((bloom - from) / (to - from));
  return t * t * (3 - 2 * t) + Math.max(0, bloom - 1);
}
const doze = [true, [0, 4, 0, -4, 0].map((sway, i) => [i * 1.5, { sway }])];
// It unfolds without haste and gives its pearl away.
const CLIPS = {
  idle: doze,
  hide: doze,
  open: [
    false,
    [
      [0, {}],
      [0.35, { bloom: 0.14, lure: 0.4 }],
      [1.1, { bloom: 0.98, lure: 1, pearl: 1.15 }],
      [1.2, { bloom: 1.04, lure: 1, pearl: 0 }],
      [1.7, { bloom: 0.98, lure: 1, pearl: 0 }],
    ],
  ],
  grow: [false, [[0, {}], [3.25, {}]]],
  die: [false, [[0, { bloom: 0.2 }], [0.3, { bloom: 0.5, lure: 0.6, pearl: 0 }], [1, { bloom: 0.1, lure: 0.3, pearl: 0 }]]],
};

/** Poses in between, since the parts of a petal don't move in step. */
const KEYS = 0.1;
function between(frames) {
  return frames.flatMap(([t, p], i) => {
    if (i === 0) return [[t, p]];
    const [before, q] = frames[i - 1];
    // What a pose leaves out rests at 0, but the pearl at 1.
    const rest = (name) => (name === 'pearl' ? 1 : 0);
    const names = [...new Set([...Object.keys(p), ...Object.keys(q)])];
    const n = names.includes('bloom') ? Math.ceil((t - before) / KEYS - 0.01) : 1;
    return Array.from({ length: n }, (_, k) => {
      const f = (k + 1) / n;
      const mix = (name) => (q[name] ?? rest(name)) * (1 - f) + (p[name] ?? rest(name)) * f;
      return [+(before + (t - before) * f).toFixed(3), Object.fromEntries(names.map((name) => [name, mix(name)]))];
    });
  });
}

const rig = plant();
const clips = Object.fromEntries(
  Object.entries(CLIPS).map(([name, [loop, frames]]) => [name, clip(rig, loop, between(frames).map(([t, p]) => [t, posed(p)]))]),
);
save({ id: 'glow_bud', rig, skins, clips, assets, code: new URL('src/models/', mod), source: 'design/fern-gardens/glow-bud.mjs' });
spawnEgg('glow_bud', ['#0f180a', '#233817', '#2d481d', '#f5b041']);

/* ---------------------------------------------------------------- loot */

const some = (name, min, max, more) => ({
  type: 'minecraft:item',
  name: 'minecraft:' + name,
  modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }],
  ...more,
});
const one = (name, weight) => ({ type: 'minecraft:item', name: 'minecraft:' + name, weight });
const table = (path, type, ...pools) =>
  put(new URL('data/deepwild/', mod), `loot_table/${path}.json`, JSON.stringify({ type: 'minecraft:' + type, pools: pools.map((entries) => ({ rolls: 1, entries })) }, null, 2) + '\n');
// What is left of one that was hurt, what the first hand gets and what every later one gets.
table('entities/glow_bud', 'entity', [some('glow_berries', 0, 2)]);
table('gameplay/glow_bud', 'chest', [some('glow_berries', 2, 4)], [
  some('amethyst_shard', 3, 6, { weight: 28 }), some('emerald', 2, 4, { weight: 26 }), some('gold_ingot', 2, 3, { weight: 20 }),
  some('diamond', 1, 2, { weight: 14 }), one('echo_shard', 5), one('golden_apple', 7),
], [one('spore_blossom', 1), { type: 'minecraft:empty', weight: 3 }]);
table('gameplay/glow_bud_regrown', 'chest', [some('glow_berries', 2, 5)]);
