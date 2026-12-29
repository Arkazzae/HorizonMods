// The ground of the Brood Warrens. What lives here is drawn like the game's own organic blocks: small round shapes with a
// lit edge at the top left and a shadow under them, put down by hand. Every tile repeats without a seam.
import { fromRows, hash, ink, put, ramps } from '../../../../shared/mobs/rig.mjs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { kit, swell } from '../kit.mjs';
import { COMMON } from './palette.mjs';

const assets = new URL('../../../../dist/brood-warrens/assets/deepwild/', import.meta.url);
export const INK = ramps(COMMON);
export const { PIXELS, tile, shape } = kit(assets, INK);

export const steps = (ramp, glow = 0) => Object.fromEntries([...'0123456'].map((d) => [d, ink(ramp, +d, glow)]));
/** Small drawings stamped on a tile that repeats, the first one on top. `base` is what lies between them. */
export const stamped = (base, stamps) => (u, v) => {
  for (const [rows, x, y, colours] of stamps) {
    const c = fromRows(rows, colours)((u - x + 32) % 16, (v - y + 32) % 16);
    if (c) return c;
  }
  return base(u, v);
};

/** The distance on a tile that repeats. */
const wrap = (a, b) => Math.min(Math.abs(a - b), 16 - Math.abs(a - b));

/* ------------------------------------------------------- moving tiles */

/** Every loop has this many steps of {@link TICKS} ticks, so all of the nest keeps one time. */
export const FRAMES = 16;
const TICKS = 4;
/** The pictures of a moving tile for each step of the loop, for the preview. */
export const LOOPS = {};
/** Writes the pictures of a tile below each other. `order` says which one is shown in each step. */
function strip(name, pictures, order, frametime = TICKS) {
  const all = pictures.map((draw) => {
    const px = Buffer.alloc(1024);
    for (let v = 0; v < 16; v++)
      for (let u = 0; u < 16; u++) {
        const c = draw(u, v);
        if (c) px.writeUInt32BE(INK[c.ramp][Math.min(INK[c.ramp].length - 1, Math.max(0, c.step))] * 256 + (c.alpha ?? 255), (v * 16 + u) * 4);
      }
    return px;
  });
  PIXELS[name] = all[0];
  LOOPS[name] = Array.from({ length: FRAMES }, (_, k) => all[order[k % order.length]]);
  put(assets, `textures/block/${name}.png`, encodePng(16, 16 * all.length, Buffer.concat(all)));
  put(assets, `textures/block/${name}.png.mcmeta`, JSON.stringify({ animation: { frametime, interpolate: true, frames: order } }) + '\n');
}
// The whole nest has one heart: two beats, then a rest.
const HEART = [0, 0, 0, 2, 1, 2, 1, 0];
/** A tile that beats. `draw` gets how hard: 0 at rest, 1 or 2. */
export const beating = (name, draw) => strip(name, [0, 1, 2].map(draw), HEART);

/* --------------------------------------------------------------- flesh */

const F = steps('flesh');
// Sinews that lie next to each other in soft waves. Like the game's own ground they take only a few tones that are close to
// each other, and nothing has an outline.
const SINEW = [
  '2233332222222222', '3334333222222333', '3343332222233333', '2333222122333332', '2222212223333222', '1222222333332221', '2222333333222122', '2233343332222223',
  '3334433322222233', '3333332221223333', '2332222122233433', '2221112223334332', '1122222333333222', '2223333333322222', '2333433332221222', '2333322222112222',
];
// The same skin with a brood under it: round bumps of three sizes.
const BUMPS = [
  '2222333322221122', '2233443332212233', '2344544332122344', '2345554321123454', '2344544321123443', '1233443211122332', '1122332112332211', '2111221123443211',
  '3322112234454321', '4433212334554432', '4543322334544332', '3443221233443321', '2332211123332211', '1221122211221122', '2112233321112233', '1122344332112233',
];
/** On a beat the high parts swell: they grow by a pixel and catch more light. */
const swelling = (rows) => {
  const at = (u, v) => +rows[(v + 16) % 16][(u + 16) % 16];
  return (hard) => (u, v) => {
    const here = at(u, v);
    const near = Math.max(at(u + 1, v), at(u - 1, v), at(u, v + 1), at(u, v - 1));
    return ink('flesh', here + (hard && near > 3 ? 1 : 0) + (hard > 1 && here > 3 ? 1 : 0));
  };
};
beating('brood_flesh', swelling(SINEW));
beating('brood_bumps', swelling(BUMPS));
// What holds a weight is pulled long: cords that run down, cross over and part again.
const CORDS = [
  '2343212343213432', '2344212343213432', '2334212343212442', '1234321234321343', '1234321235321343', '2235321234321233', '2234321224321343', '3223432123432134',
  '3223442123432134', '2123432123442123', '2234331234321343', '2234321234321343', '2134321235321353', '2234221234321343', '2343212343212432', '2343212353213432',
];
beating('brood_sinew', swelling(CORDS));
// Acid shines through the skin in short veins. They fade out inside the block, so a wall of them makes no net.
const VEIN = [
  '.........1......', '........12......', '........23......', '.......231......', '.....1132.......', '..1.1231........', '.123431.........', '1.2.24..1..1....',
  '.....13212321...', '......2..121....', '.......1........', '..1.....1.......', '..21....2.......', '...231123.......', '....121.1.......', '................',
];
beating('brood_flesh_vein', (hard) => (u, v) => {
  const c = VEIN[v][u];
  return c === '.' ? swelling(SINEW)(hard)(u, v) : ink('acid', Math.min(4, +c - 1 + (hard > 1 ? 1 : 0)), +c + hard);
});

// Gizzard stones: the brood eats its way through the rock, and what it can't digest stays behind in the walls.
const GIZZARD = [
  '................', '...1222.........', '..123332........', '.12bb3321.......', '.13bcb321..222..', '.12abb21..23332.', '..1aa21..123gg31', '...111...12ggh21',
  '..........12h21.', '..122......111..', '.12332..........', '.1233211..1221..', '..1221...123332.', '...11...12bb321.', '........13ab21..', '.........1111...',
];
const SET = { ...steps('stone'), a: ink('gem', 0), b: ink('gem', 1), c: ink('gem', 2), g: ink('gold', 1), h: ink('gold', 0) };
beating('gizzard_stone', (hard) => (u, v) => {
  const stone = (a, b) => fromRows(GIZZARD, SET)((a + 16) % 16, (b + 16) % 16);
  if (stone(u, v)) return stone(u, v);
  // The skin closes around a stone: dark under it, and a lip over it.
  if (stone(u, v - 1) || stone(u - 1, v)) return ink('flesh', 0);
  return stone(u, v + 1) ? ink('flesh', 4) : swelling(SINEW)(hard)(u, v);
});

/* ---------------------------------------------------------------- hard */

const B = steps('bone');
// Plates that overlap like the ones on a beetle. Each is lit at the top and lies in the shadow of the one above it.
const CHITIN = [
  '4444454443344444', '4455444433334444', '4444444333333444', '3444443333333344', '3344433332233333', '3333333322223333', '2333332222222333', '2222222233222222',
  '3334444444444433', '3344455444444333', '3334444444443333', '3333444444433333', '2333334443333332', '2233333333333322', '2223333333333222', '3322222222222233',
];
tile('chitin', fromRows(CHITIN, B));
// A rib: long ridges, worn smooth, with a dark joint now and then.
const RIB = [
  '2344433223443322', '2345433223454322', '2345443223454332', '2344443233454332', '2334443233444332', '2334543233445322', '2344543223445322', '2345543223444322',
  '2345443323444322', '2344443323454332', '2334443223454332', '2334433223444322', '2333332222333322', '2223322112233221', '1122221111222211', '2334433223443322',
];
tile('chitin_rib', fromRows(RIB, B));
tile('chitin_rib_top', (u, v) => {
  const far = Math.max(Math.abs(u - 7.5), Math.abs(v - 7.5));
  return ink('bone', far > 7 ? 3 : far > 6 ? 4 : far > 4.6 ? 3 : hash(u, v, 9) > 0.45 ? 2 : 3);
});
const BRICKS = [
  '4555555343455554', '3444434244444443', '3443444234444343', '2222222122222221',
  '5554345555553455', '4443244444434444', '3443234443443444', '2222122222222222',
  '4555555345555543', '3444344244443443', '3434444234444443', '2222222122222221',
  '5555345554553455', '4434244444443444', '4443234434443443', '2222122222222222',
];
tile('chitin_bricks', fromRows(BRICKS, B));

/* ---------------------------------------------------------------- soft */

// Slime: a wet skin over the floor with a few long glints. It thins out in holes, so the ground shows at the edge of a patch.
const SLIME = [
  '3333333332222333', '3333444333322333', '3344565433332223', '3445665433333222', '3455554333333322', '2344443333443333', '2233333334554333', '2223333333443332',
  '3222333333333322', '3322233443333222', '3332234554332223', '4333334454333333', '4433333344333344', '4333222333333444', '3333222233334554', '3333322222333443',
];
const slime = fromRows(SLIME, F);
tile('slime', slime);
const HOLES = [[3, 4, 2.4], [11, 2, 1.8], [13, 10, 2.6], [6, 12, 2.1], [8, 7, 1.2], [1, 9, 1.1]];
tile('slime_edge', (u, v) => {
  const far = Math.min(...HOLES.map(([x, y, r]) => Math.hypot(wrap(u, x), wrap(v, y)) - r));
  return far < 0 ? null : far < 1 ? ink('flesh', hash(u, v, 23) > 0.5 ? 4 : 3) : slime(u, v);
});

// A membrane across a passage: a thin skin with veins like the ones in an ear, and light spots where it is thinnest.
const CAPILLARIES = [
  '3..........2....', '33.........2....', '.32.......22....', '..32.....22.....', '...3222..2......', '....2..2........', '....2...........', '................',
  '...........2....', '..........22..23', '2.........2..233', '32.......222233.', '.332....22..33..', '...32..22...3...', '....3.......32..', '....33.......3..',
];
const veil = (u, v) => ({ ...ink('skin', 2 + Math.round(swell(u, v, 31, 3) * 1.5)), alpha: 110 + Math.round(swell(u, v, 32, 3) * 90) });
tile('membrane', (u, v) => {
  const c = CAPILLARIES[v][u];
  return c === '.' ? veil(u, v) : { ...ink('skin', c === '3' ? 0 : 1), alpha: c === '3' ? 225 : 190 };
});

/* ---------------------------------------------------------------- acid */

// It lets the ground show through like water does. It is one clear colour; waves are only a little thicker.
const acid = (step, alpha = 215) => ({ ...ink('acid', step), alpha });
const FOAM = Object.fromEntries([...'012345'].map((d) => [d, acid(+d)]));
const BUBBLE = [['5'], ['.4.', '454', '.4.'], ['.55.', '5..5', '5..4', '.44.'], ['5..5', '....', '....', '4..4']];
// Where a bubble comes up and in which frame it starts.
const BUBBLES = [[5, 9, 4]];
// Acid is a liquid like water: soft waves cross each other on it, and bubbles come up. Each wave is
// [across, down, steps in time, when it starts]; whole numbers, so the tile and the loop have no seam.
const WAVES = [[1, 1, 1, 0], [-1, 2, 1, 0.35], [0, -2, -1, 0.6], [2, 1, 1, 0.15]];
const still = (k) => (u, v) => {
  for (const [x, y, start] of BUBBLES) {
    const age = Math.floor(((k - start + FRAMES) % FRAMES) / 2);
    const side = age > 1 ? 1 : 0;
    const c = age < 4 && fromRows(BUBBLE[age], FOAM)((u - x + side + 16) % 16, (v - y + side + 16) % 16);
    if (c) return c;
  }
  const high = WAVES.reduce((sum, [a, b, c, d]) => sum + Math.sin(((a * u + b * v) / 16 + (c * k) / FRAMES + d) * 2 * Math.PI), 0);
  return high > 3 ? acid(4, 160) : acid(3, high > 1.3 ? 145 : high > -1.2 ? 125 : 110);
};
/** Runs down one tile while the frames go round. */
const STREAKS = [[1, 2, 7], [3, 10, 5], [5, 5, 9], [8, 0, 6], [9, 9, 6], [12, 4, 8], [14, 12, 6]];
const flow = (k) => (u, v) => {
  const w = (v - k + 16) % 16;
  let best = 0;
  for (const [x, y, long] of STREAKS) {
    const down = (w - y + 16) % 16;
    const off = wrap(u, x);
    if (down < long && (off === 0 || (off === 1 && down > 0 && down < long - 1))) best = Math.max(best, off ? 1 : 2);
  }
  return best > 1 ? acid(4, 170) : acid(3, best ? 165 : 145);
};
const each = Array.from({ length: FRAMES }, (_, k) => k);
strip('acid_still', each.map(still), each);
strip('acid_flow', each.map(flow), each, 2);
