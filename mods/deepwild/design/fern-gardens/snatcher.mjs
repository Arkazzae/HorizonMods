// The Vine Snatcher: both models, their textures and clips, and the jaws its prey sees from inside.
// Few big boxes, flat cards for teeth and leaves, and colours of the lush caves: moss, spore blossom, glow berries.
// Shut, its head is a pointed flower bud on a stalk. The neck, the head and the vines are laid along curves by
// mod/src/snatcher/rig.rs. Clips only move what hangs on the head: jaws, petals and lure.
//
//   node mods/deepwild/design/fern-gardens/snatcher.mjs
import { THIN, Rig, clamp, clip, fromRows, hash, ink, patch, put, ramps, save } from '../../../../shared/mobs/rig.mjs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
/** Light levels of the glands in the mouth and of the berries. */
const FAINT = 9;
const BRIGHT = 15;

/* ------------------------------------------------------------- palettes */

// From shadow to light.
const SKINS = {
  default: {
    green: '2c3f20 3a5226 4a672b 5c7d31 70943a 88ab45',
    petal: '5a1f45 7d3761 9c4378 b8508f d368a9 ea8cc3',
    flesh: '1d0a14 35101f 521729 721f33 95303f b84a52',
    vine: '26381d 344b22 456128 58792e 6e9137',
  },
  honey: {
    green: '40300f 574214 70571a 8a6e21 a5862b c0a03a',
    petal: '6b2c10 8c3f12 ad5416 cb6c1c e38a2c f4ad4c',
    flesh: '200b06 3b1409 5a200c 7c3110 a04817 c26a28',
    vine: '38290e 4d3a12 655018 7f6720 9b8029',
  },
  rose: {
    green: '23333a 2f444c 3e5860 506d74 668489 809c9f',
    petal: '43235e 5b327d 75449c 9059b8 ab75d1 c79ae6',
    flesh: '120a20 211236 341c50 4b286b 663a87 8553a3',
    vine: '1f2d34 2b3e46 3a525a 4c6870 62808a',
  },
};
const COMMON = {
  tooth: '8d7b52 bfae7c e4d9b0 f6f0d4 ffffff',
  bone: '7e7c6c a3a18e c4c2ae dcdac8',
  hole: '0b0408 160a10',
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
/** The outside of a lobe. Its lip shows the flesh; `upper` says on which edge. */
const lobe = (upper, seed) => (u, v, w, h, side) => {
  if (isWall(side) && side !== 'back' && v === (upper ? h - 1 : 0)) return ink('flesh', 4 + (hash(u, seed) > 0.7 ? 1 : 0));
  // Ribs run from the stalk to the lip.
  const rib = side !== 'left' && side !== 'right' && (u === 3 || u === w - 4);
  return ink('green', 2 + SHADE[side] + patch(u, v, seed) + (rib ? -1 : 0));
};
/** The inside of a lobe: a lighter gum, dark flesh, and a throat at the back. */
const inside = (seed) => (u, v, w, h) => {
  const edge = Math.min(u, w - 1 - u, h - 1 - v);
  if (edge === 0) return ink('flesh', 4 + (hash(u + v, seed) > 0.6 ? 1 : 0));
  const throat = Math.hypot(u + 0.5 - w / 2, (v + 0.5) * 1.1);
  if (throat < 4) return ink('hole', throat < 3 ? 0 : 1);
  // Glands that shine faintly in the dark.
  if ((u === 4 || u === w - 5) && (v === 6 || v === 9)) return ink('petal', 4, FAINT);
  if ((u === 2 || u === w - 3) && v === 8) return ink('petal', 3, FAINT);
  return ink('flesh', (edge === 1 ? 3 : 2) + (throat < 6 ? -1 : 0) + (patch(u, v, seed) > 0 ? 1 : 0));
};
/** Teeth on a card. Each number is how far a column reaches from the gum; `down` for the upper jaw. */
const teeth = (heights, down) => (u, v, w, h) => {
  const from = down ? v : h - 1 - v;
  const long = heights[u];
  if (from >= long) return null;
  return ink('tooth', from === 0 ? 0 : long - from === 1 ? 3 : (heights[u - 1] ?? 0) > long ? 1 : 2);
};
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
const HOOK = ['..tttt..', '..tttt..', '..tttt..', '...tt...', '...tt...', '...t....', '........', '........'];
const HOOK_KEY = { t: ink('tooth', 1) };
const across = (rows) => [...rows[0]].map((_, u) => rows.map((r) => r[u]).join(''));
const skull = (u, v, w, h, side) => {
  const mark = side === 'front' && ['......', '......', '.##.##', '.##.##', '...#..', '.#.#.#'][v][u] === '#';
  if (mark) return ink('hole', v === 5 ? 1 : 0);
  return ink('bone', 2 + (side === 'up' ? 1 : 0) + (patch(u, v, 41) < 0 ? -1 : 0) - (v === h - 1 && side !== 'up' ? 1 : 0));
};
const berry = (u, v, w, h, side) =>
  ink('berry', side === 'up' ? 0 : [3, 2, 2, 1][v] + (u > 0 && hash(u, v, 5) > 0.75 ? 1 : 0), side === 'up' ? 0 : BRIGHT);

const HINGE = 40;
/** The front of the collar behind the head. */
const BACK = -2.5;
const NECK = 4;
const JOINTS = 9;

function jaws(rig) {
  rig
    .bone('jaw_up', 'maw', [0, HINGE, 0])
    .box([-7, HINGE, -1], [7, HINGE + 5, 13], { down: inside(5), rest: lobe(true, 6) })
    .box([-5, HINGE + 5, 1], [5, HINGE + 7, 11], { down: null, rest: plain('green', 3, 7) });
  rig
    .bone('jaw_low', 'maw', [0, HINGE, 0])
    .box([-7, HINGE - 4, -1], [7, HINGE, 13], { up: inside(8), rest: lobe(false, 9) })
    .box([-5, HINGE - 6, 1], [5, HINGE - 4, 10], { up: null, rest: plain('green', 2, 11) });
  // Teeth are cards that lean out from the lip. Each jaw leaves gaps for the other's.
  const front = { up: [4, 7, 3, 0, 2, 4, 0, 0, 4, 2, 0, 3, 7, 4], low: [0, 0, 0, 5, 1, 0, 3, 3, 0, 1, 5, 0, 0, 0] };
  const flank = { up: [0, 0, 2, 0, 3, 1, 0, 4, 2, 0, 5, 2, 0, 0], low: [0, 0, 0, 2, 0, 0, 3, 0, 0, 4, 0, 0, 5, 2] };
  const inner = [0, 3, 0, 2, 4, 0, 0, 4, 2, 0, 3, 0];
  for (const [jaw, down] of [['up', true], ['low', false]]) {
    const y = down ? [HINGE - 7, HINGE] : [HINGE, HINGE + 7];
    const s = down ? -1 : 1;
    rig.bone(jaw + '_front', 'jaw_' + jaw, [0, HINGE, 13], [s * 16, 0, 0]).card(2, 12.9, [-7, y[0]], [7, y[1]], teeth(front[jaw], down));
    for (const side of [-1, 1])
      rig
        .bone(jaw + (side < 0 ? '_right' : '_left'), 'jaw_' + jaw, [side * 7, HINGE, 6], [0, 0, side * -s * 14])
        .card(0, side * 6.9, [y[0], -1], [y[1], 13], teeth(flank[jaw], down));
    rig.bone(jaw + '_inner', 'jaw_' + jaw, [0, HINGE, 7], [s * -14, 0, 0]).card(2, down ? 7.5 : 6, [-6, y[0]], [6, y[1]], teeth(inner, down));
  }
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

// `form`: 'hanging' or 'rooted'.
function plant(form) {
  const rig = new Rig();
  // The hanging form turns its base over. Both are drawn as if they stood.
  rig
    .bone('base', null, [0, 0, 0])
    .box([-6, 0, -6], [6, 6, 6], { down: null, rest: plain('green', 2, 1) })
    .box([-4, 6, -4], [4, 9, 4], { down: null, rest: plain('green', 3, 2) });
  for (let i = 0; i < 4; i++) {
    rig.bone('pad' + i, 'base', [0, 2, 0], [[-9, -16, -7, -13][i], i * 90 + 45, 0]).card(1, 2, [-7, 6], [7, 18], pad(10 + (i % 2)));
    rig.bone('root' + i, 'base', [0, 0, 0], [0, i * 90, 0]).box([-2, 0, 6], [2, 3, 12], { back: null, down: null, rest: plain('root', 1, 20) });
  }
  // What is left of the last visitor.
  if (form === 'rooted') rig.bone('skull', 'base', [11, 0, 9], [-8, 38, 10]).box([8, -1, 6], [14, 5, 12], { down: null, rest: skull });

  // Neck and vines: every piece lies along +z from its joint, and the mod lays them on a curve.
  const thorn = { t: ink('tooth', 1) };
  for (let i = 0; i < NECK; i++)
    rig
      .bone('neck' + i, null, [0, 0, 0])
      .box([-2, -2, -1], [2, 2, 12], { front: null, back: null, rest: stem('green', 30 + i) })
      .card(0, 0, [2, 0], [4, 11], fromRows(['.t....t....', '.tt...tt...'], thorn));

  // The head is built shut, with the hinge at its back.
  rig.bone('maw', null, [0, HINGE, 0]).box([-4, HINGE - 4, -4], [4, HINGE + 4, -1], { front: null, rest: plain('green', 2, 3) });
  jaws(rig);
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
      if (j === JOINTS - 1) seg.card(1, 0, [-4, 8], [4, 16], fromRows(HOOK, HOOK_KEY)).card(0, 0, [-4, 8], [4, 16], fromRows(across(HOOK), HOOK_KEY));
      else if (j > 0) seg.card(j % 2, 0, [-4, 0], [4, 8], fromRows(LEAVES[(i + (j >> 1)) % 2], LEAF_KEY));
    }
  return rig;
}

/* --------------------------------------------------------------- clips */

// A pose of the head: gape of the jaws, spread of the petals and how far the lure is pulled back, each 0 to 1.
// Teeth stay inside the lips until they are wanted.
const TEETH = ['up', 'low'].flatMap((jaw) => ['front', 'left', 'right', 'inner'].map((row) => jaw + '_' + row));
/** How far the lure bends down over the shut bud. */
const DROOP = 5;
function posed({ gape = 0, bloom = 0, lure = 0, teeth: out = 1, sway = 0, roll = 0 }, { cup, tilt }) {
  const turn = {
    jaw_up: [-46 * gape, 0, roll],
    jaw_low: [40 * gape, 0, roll],
    lure: [-lure * 152, 0, sway * 0.5],
    twig: [DROOP * (1 - lure), 0, 0],
    // They hang straight down, however the bud is tilted.
    berries: [(tilt - DROOP) * (1 - lure) + lure * 95 + sway, 0, sway],
  };
  const size = { ...Object.fromEntries(TEETH.map((name) => [name, [1, out, 1]])) };
  // The jaws swell as they come out. At full size they don't fit into the cone.
  const swollen = 0.68 + 0.32 * clamp(eased(bloom, 0.05, 0.5));
  size.jaw_up = size.jaw_low = [swollen, swollen, swollen];
  // The flower twists open, from a cross into an X.
  turn.collar = [0, 0, 45 * eased(bloom, 0.1, 1)];
  for (let i = 0; i < 4; i++) {
    // The tips let go first and curl back, then the middle gives way and at last the foot. Every other petal is late.
    const late = (i % 2) * 0.08;
    const breath = sway * (i % 2 ? 0.6 : -0.6) * bloom;
    const [foot, bend, tip] = [
      [90 + LEAN[0], cup, 0.2, 0.92],
      [LEAN[1] - LEAN[0], -12 - cup * 0.6, 0.1, 0.8],
      [LEAN[2] - LEAN[1], -34 - cup * 0.3, 0, 0.66],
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
const doze = [true, [0, 4, 0, -4, 0].map((sway, i) => [i * 1.5, { sway, teeth: 0 }])];
const CLIPS = {
  idle: doze,
  hide: doze,
  reveal: [
    false,
    [
      [0, { teeth: 0 }],
      [0.3, { bloom: 0.1, lure: 0.3, teeth: 0 }],
      [0.6, { gape: 0.1, bloom: 1.12, lure: 1, teeth: 0.3 }],
      [0.85, { gape: 0.8, bloom: 0.96, lure: 1 }],
      [1.4, { gape: 0.55, bloom: 1, lure: 1, sway: 3 }],
      [2.2, { gape: 0.68, bloom: 0.96, lure: 1, sway: -3 }],
      [3, { gape: 0.55, bloom: 1, lure: 1 }],
    ],
  ],
  // The vines land halfway through.
  grab: [
    false,
    [
      [0, { gape: 0.6, bloom: 1, lure: 1 }],
      [0.3, { gape: 0.05, bloom: 0.7, lure: 1 }],
      [0.55, { gape: 0.75, bloom: 1.1, lure: 1 }],
      [0.7, { gape: 1, bloom: 1.12, lure: 1 }],
      [1.4, { gape: 0.9, bloom: 1, lure: 1 }],
    ],
  ],
  reel: [
    true,
    [
      [0, { gape: 0.95, bloom: 1.05, lure: 1 }],
      [0.3, { gape: 1.05, bloom: 1.1, lure: 1, roll: 2 }],
      [0.6, { gape: 0.95, bloom: 1.05, lure: 1 }],
      [0.9, { gape: 1.05, bloom: 1.1, lure: 1, roll: -2 }],
      [1.2, { gape: 0.95, bloom: 1.05, lure: 1 }],
    ],
  ],
  // One bite in 0.7 seconds. It starts on the snap.
  chew: [
    true,
    [
      [0, { gape: 0.28, bloom: 0.6, lure: 1 }],
      [0.12, { gape: 0.32, bloom: 0.66, lure: 1, roll: 4 }],
      [0.35, { gape: 0.62, bloom: 0.95, lure: 1, roll: -3 }],
      [0.52, { gape: 0.8, bloom: 1.02, lure: 1 }],
      [0.62, { gape: 0.6, bloom: 0.86, lure: 1 }],
      [0.7, { gape: 0.28, bloom: 0.6, lure: 1 }],
    ],
  ],
  spit: [
    false,
    [
      [0, { gape: 0.3, bloom: 0.8, lure: 1 }],
      [0.15, { gape: 1.05, bloom: 1.12, lure: 1 }],
      [0.6, { gape: 0.5, bloom: 0.9, lure: 0.9 }],
      [1.4, { gape: 0.05, bloom: 0.25, lure: 0.4, teeth: 0.3 }],
      [2, { teeth: 0 }],
    ],
  ],
  grow: [false, [[0, { teeth: 0 }], [3.25, { teeth: 0 }]]],
  die: [
    false,
    [
      [0, { gape: 0.6, bloom: 1, lure: 1 }],
      [0.25, { gape: 1.05, bloom: 1.1, lure: 0.9, roll: 5 }],
      [1, { gape: 0.35, bloom: 0.35, lure: 0.2, roll: 14 }],
    ],
  ],
};

/** Poses in between, since the parts of a petal don't move in step. */
const KEYS = 0.1;
function between(frames) {
  return frames.flatMap(([t, p], i) => {
    if (i === 0) return [[t, p]];
    const [before, q] = frames[i - 1];
    // What a pose leaves out rests at 0, but teeth at 1.
    const rest = (name) => (name === 'teeth' ? 1 : 0);
    const names = [...new Set([...Object.keys(p), ...Object.keys(q)])];
    const moves = names.some((name) => name === 'bloom');
    const n = moves ? Math.ceil((t - before) / KEYS - 0.01) : 1;
    return Array.from({ length: n }, (_, k) => {
      const f = (k + 1) / n;
      const mix = (name) => (q[name] ?? rest(name)) * (1 - f) + (p[name] ?? rest(name)) * f;
      return [+(before + (t - before) * f).toFixed(3), Object.fromEntries(names.map((name) => [name, mix(name)]))];
    });
  });
}
function write(id, form, moves, stance) {
  const rig = plant(form);
  const clips = Object.fromEntries(
    Object.entries(moves).map(([name, [loop, frames]]) => [name, clip(rig, loop, between(frames).map(([t, p]) => [t, posed(p, stance)]))]),
  );
  save({ id, rig, skins, clips, assets, code: new URL('src/models/', mod), source: 'design/fern-gardens/snatcher.mjs' });
}

/* ------------------------------------------------- the jaws from inside */

/** One jaw as its prey sees it, 128 by 72 pixels: gum along one edge and big flat teeth. */
function maw(ramp, upper) {
  const [w, h] = [128, 72];
  const data = Buffer.alloc(w * h * 4);
  const set = (x, y, name, step) => {
    if (x < 0 || y < 0 || x >= w || y >= h) return;
    const steps = ramp[name];
    const at = ((upper ? y : h - 1 - y) * w + x) * 4;
    data.writeUIntBE(steps[clamp(step, 0, steps.length - 1)], at, 3);
    data[at + 3] = 255;
  };
  // The lip is cut in steps and hangs lower at the corners of the mouth.
  const lip = (x) => 24 + 2 * Math.round(9 * (Math.abs(x - 63.5) / 64) ** 2.6);
  for (let x = 0; x < w; x++)
    for (let y = 0; y < lip(x); y++) {
      const left = lip(x) - y;
      const step = left <= 2 ? 5 : left <= 5 ? 4 : left <= 11 ? 3 : left <= 18 ? 2 : 1;
      const spot = hash(x >> 2, y >> 1, upper ? 3 : 4);
      set(x, y, 'flesh', step + (spot > 0.86 ? 1 : spot < 0.14 ? -1 : 0));
    }
  // Where a tooth starts, how wide and how long it is.
  const row = upper
    ? [[2, 8, 16], [18, 9, 22], [37, 14, 40], [57, 6, 20], [65, 6, 20], [77, 14, 40], [101, 9, 22], [118, 8, 16]]
    : [[11, 7, 16], [29, 8, 24], [51, 8, 28], [69, 8, 28], [91, 8, 24], [110, 7, 16]];
  for (const [at, wide, long] of row)
    for (let y = -3; y < long; y++) {
      const [from, to] = [at, at + wide].map((x, i) => x + (i ? -1 : 1) * Math.floor(((y + 3) / (long + 3)) * (wide / 2)));
      for (let x = from; x < to; x++) {
        const step = y < 1 ? 0 : x === from ? 3 : x >= to - 2 ? 1 : y > long * 0.72 ? 3 : 2;
        set(x, lip(at + (wide >> 1)) + y, 'tooth', step - (y < long * 0.2 ? 1 : 0));
      }
    }
  return encodePng(w, h, data);
}

// `cup` is how many degrees the feet of the open petals lean forward; the jaws need room. `tilt` is how steeply the
// shut bud points up.
write('vine_snatcher_ground', 'rooted', CLIPS, { cup: 14, tilt: 62 });
write('vine_snatcher', 'hanging', CLIPS, { cup: 14, tilt: -62 });
for (const [name, ramp] of Object.entries(skins))
  for (const jaw of ['upper', 'lower']) put(assets, `textures/gui/sprites/maw/${jaw}_${name}.png`, maw(ramp, jaw === 'upper'));

/* ---------------------------------------------------------------- loot */

const some = (name, min, max, more) => ({
  type: 'minecraft:item',
  name: 'minecraft:' + name,
  modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }],
  ...more,
});
const pools = [
  [some('vine', 1, 3)],
  [{ type: 'minecraft:item', name: 'deepwild:snatcher_fruit' }],
  [some('bone', 1, 3)],
  [some('glow_berries', 0, 2)],
  // What the last visitor had in the pockets.
  [some('emerald', 1, 2, { weight: 3 }), some('gold_nugget', 3, 8, { weight: 4 }), some('amethyst_shard', 1, 3, { weight: 3 }), { type: 'minecraft:empty', weight: 4 }],
];
const loot = { type: 'minecraft:entity', pools: pools.map((entries) => ({ rolls: 1, entries })) };
put(new URL('data/deepwild/', mod), 'loot_table/entities/vine_snatcher.json', JSON.stringify(loot, null, 2) + '\n');
