// The Exterminator's outfit for the Brood Warrens of Deepwild: a beekeeper's hat with a net, canvas overalls with plates of
// chitin where bugs bite, and a tank of acid with a hose on the back.
import { hash, ink, ramps } from '../../../shared/mobs/rig.mjs';
import { COMMON } from '../../deepwild/design/brood-warrens/palette.mjs';
import { Tailor, icon, player } from './tailor.mjs';

export const PIECES = {
  hat: ['hat'],
  scarf: ['scarf'],
  sweater: ['suit', 'suit_l', 'suit_r'],
  pants: ['pants_l', 'pants_r'],
  boots: ['boot_l', 'boot_r'],
  mittens: ['glove_l', 'glove_r'],
  ornament: ['tank'],
};
export const SWAYS = { knot: 'Scarf', nozzle: 'Bell', bubble_0: 'Rise', bubble_1: 'Rise', bubble_2: 'Rise', bubble_3: 'Rise' };
/** Bone, acid and flesh are those of the nest. */
export const INKS = ramps({
  bone: COMMON.bone,
  acid: COMMON.acid,
  flesh: COMMON.flesh,
  canvas: '6b5638 8a7148 a68c5c c0a672 d6be8b e8d6a8',
  straw: '6e4f1e 94702c b8913f d3af57 e6c974 f5e09a',
  rubber: '1d1826 2c2438 3d334c 524661 6a5c7a',
  leather: '3d2515 5a3820 7a4f2d 9a6a3e b98a55',
  brass: '6b3f10 a4691a d09a2e efc557 fbe69c',
  iron: '2b2b31 45454d 666670 8a8a94 b0b0ba',
  kerchief: '4d5a1b 687a23 869a2c a4b638 c0cf4f',
  net: '17141d 2a2533',
  red: '7a1f18 b03427 d8523a',
});

/* ------------------------------------------------------------- pictures */

const SIDE = { up: 1, down: -2, front: 0, back: 0, left: 0, right: 0 };
const flat = (side) => side === 'up' || side === 'down';
/** Heavy cloth: a loose weave, a few creases, and a seam along its foot. */
const canvas = (seed, tone = 3) => (u, v, w, h, side) => {
  const crease = hash(u >> 2, v >> 1, seed) > 0.78 ? -1 : 0;
  const weave = (u + v) % 2 && hash(u, v, seed) > 0.55 ? -1 : hash(v, u, seed + 1) > 0.86 ? 1 : 0;
  const hem = !flat(side) && h > 3 && v === h - 1 ? -1 : 0;
  return ink('canvas', tone + SIDE[side] + (crease || weave) + hem);
};
/** Plaited straw in rows. */
const straw = (seed, tone = 3) => (u, v, w, h, side) => ink('straw', tone + SIDE[side] + ((u + (v % 2) * 2) % 4 < 2 ? 0 : -1) + (hash(u, v, seed) > 0.85 ? 1 : 0));
const rubber = (seed, tone = 2) => (u, v, w, h, side) => ink('rubber', tone + SIDE[side] + (!flat(side) && u === 1 ? 1 : 0) + (hash(u >> 1, v >> 1, seed) < 0.2 ? -1 : 0) - (!flat(side) && v === h - 1 && h > 2 ? 1 : 0));
const leather = (seed, tone = 2) => (u, v, w, h, side) => ink('leather', tone + SIDE[side] + (hash(u, v, seed) > 0.8 ? 1 : hash(u, v, seed) < 0.15 ? -1 : 0));
const metal = (ramp, tone = 2) => (u, v, w, h, side) => ink(ramp, tone + SIDE[side] + (!flat(side) && v === 0 ? 1 : 0) - (!flat(side) && v === h - 1 && h > 1 ? 1 : 0) + (side === 'front' && u === 0 ? 1 : 0));
/** A plate of chitin with a bright upper edge. */
const chitin = (seed) => (u, v, w, h, side) => ink('bone', 4 + SIDE[side] + (v === 0 ? 1 : v === h - 1 ? -2 : 0) - (hash(u, v >> 1, seed) > 0.7 ? 1 : 0));
/** The knots of a fine net, and a hem that lies on the shoulders. */
const net = (u, v, w, h) => (v === h - 1 ? ink('kerchief', 1) : u === 0 || u === w - 1 ? ink('net', 1) : u % 4 === (v % 2) * 2 + 1 ? ink('net', v % 4 ? 1 : 0) : null);
/** Letters on a painter: a dot keeps what is under it. */
const patched = (under, rows, key, [x, y], on = 'front') => (u, v, w, h, side) => {
  const c = side === on ? rows[v - y]?.[u - x] : '.';
  return c && c !== '.' ? ink(...key[c]) : under(u, v, w, h, side);
};
const KEY = { r: ['red', 1], R: ['red', 2], w: ['bone', 5], k: ['rubber', 0], f: ['flesh', 2], F: ['flesh', 3], b: ['brass', 2], B: ['brass', 3], l: ['leather', 1], L: ['leather', 2], d: ['canvas', 1], a: ['acid', 3] };
/** Overalls: a flap with brass buttons down the middle, and a belt. */
const chest = patched(canvas(11), ['...d.....', '...d.....', '...db....', '...d.....', '...d.....', '...db....', '...d.....', '...d.....', '...db....', '...d.....', 'lllBBblll', 'LLLBBbLLL'], KEY, [0, 1]);
/** The badge of the trade: a bug with a red line through it. */
const badge = (seed) => patched(canvas(seed), ['wfwfR', 'FkfRw', 'wfRfF', 'FRkfw', 'Rfwfw'], KEY, [0, 2], 'right');
const knee = (seed) => patched(canvas(seed), ['....', '....', 'llll'], KEY, [0, 0]);

/* --------------------------------------------------------------- bones */

function outfit() {
  const rig = player();
  // The net hangs from the brim around the whole head.
  const hat = rig
    .bone('hat', 'head', [0, 24, 0])
    .box([-4.7, 30.6, -4.7], [4.7, 34.2, 4.7], { down: null, rest: straw(1) })
    .box([-3.6, 34.2, -3.6], [3.6, 35, 3.6], { down: null, rest: straw(2) })
    .box([-4.85, 30.6, -4.85], [4.85, 31.9, 4.85], { up: null, down: null, rest: leather(3) })
    .box([-7, 30, -7], [7, 30.7, 7], straw(4))
    .box([-1.5, 31, 4.8], [1.5, 34, 5.5], { back: null, rest: chitin(5) });
  for (const s of [-1, 1]) {
    const outside = s > 0 ? [net, null] : [null, net];
    // Both side faces share a texture window.
    hat.card(0, s * 6, [23.4, -6], [30, 6], net).card(2, s * 6, [-6, 23.4], [6, 30], ...outside);
  }

  const cloth = (seed, tone = 2) => (u, v, w, h, side) => ink('kerchief', tone + SIDE[side] + (hash(u >> 1, v, seed) > 0.7 ? 1 : hash(u >> 1, v, seed) < 0.2 ? -1 : 0) + ((u + v * 2) % 5 === 0 ? 1 : 0));
  rig
    .bone('scarf', 'body', [0, 24, 0])
    .box([-5, 22, -3.4], [5, 24.4, 3.5], { down: null, rest: cloth(21) })
    .box([-3.6, 20.4, 2.75], [3.6, 22.2, 3.6], { back: null, rest: cloth(22) })
    .box([-2, 19, 2.8], [2, 20.4, 3.55], { back: null, rest: cloth(23) });
  rig.bone('knot', 'scarf', [0, 23, -3.4]).box([-1.2, 22.2, -4.3], [1.2, 24, -3.3], cloth(24, 3)).box([-2.6, 18.6, -4], [-0.6, 22.6, -3.4], cloth(25)).box([0.5, 19.6, -4.05], [2.3, 22.6, -3.45], cloth(26));

  const suit = rig.bone('suit', 'body', [0, 24, 0]).box([-4.5, 11.4, -2.5], [4.5, 24.3, 2.55], { front: chest, rest: canvas(11) });
  // A pocket with a pair of pincers.
  suit.box([1, 13.2, 2.55], [3.8, 16, 3.1], { back: null, rest: patched(canvas(12, 2), ['ddd'], KEY, [0, 0]) }).box([1.8, 15.6, 2.7], [2.4, 17.4, 3], metal('iron', 3));
  for (const [n, s] of [['l', 1], ['r', -1]]) {
    const across = (a, b, y0, y1, z0, z1) => (s > 0 ? [[a, y0, z0], [b, y1, z1]] : [[-b, y0, z0], [-a, y1, z1]]);
    // Plates on the shoulders and the knees.
    rig.bone('suit_' + n, 'arm_' + n, [s * 5, 22, 0]).box(...across(3.5, 8.45, 14, 24.45, -2.45, 2.45), badge(13 + s)).box(...across(4.6, 9, 22.4, 25, -2.8, 2.8), chitin(15 + s)).box(...across(5.4, 9.2, 20.8, 22.4, -2.3, 2.3), chitin(16 + s));
    rig.bone('glove_' + n, 'arm_' + n, [s * 5, 22, 0]).box(...across(3.45, 8.55, 11.4, 15.6, -2.6, 2.6), rubber(31 + s)).box(...across(3.3, 8.75, 15.2, 16.6, -2.8, 2.8), (u, v, w, h, side) => ink('kerchief', 2 + SIDE[side] + (u % 3 === 0 ? 1 : 0)));
    rig
      .bone('pants_' + n, 'leg_' + n, [s * 2, 12, 0])
      .box(...across(0.03, 4.3, 3, 12, -2.3, 2.3), knee(41 + s))
      .box(...across(0.6, 3.8, 5.4, 8.6, 2.3, 3), { back: null, rest: chitin(43 + s) })
      .box(...across(0.02, 4.4, 6.4, 7.4, -2.4, 2.4), { up: null, down: null, front: null, rest: leather(45) });
    // Rubber boots with a yellow sole, splashed by what they have trodden on.
    const splash = (u, v, w, h, side) => (!flat(side) && v > 1 && hash(u, v, 47 + s) > 0.86 ? ink('acid', 2) : rubber(48 + s)(u, v, w, h, side));
    rig
      .bone('boot_' + n, 'leg_' + n, [s * 2, 12, 0])
      .box(...across(0.02, 4.45, 0.8, 5.4, -2.5, 2.5), splash)
      .box(...across(0.04, 4.4, 0.8, 2.8, 2.5, 3.9), rubber(50 + s, 3))
      .box(...across(0.01, 4.6, 5, 6, -2.65, 2.65), (u, v, w, h, side) => ink('kerchief', 2 + SIDE[side]))
      .box(...across(0.01, 4.6, 0, 0.9, -2.7, 4.1), (u, v, w, h, side) => ink('kerchief', 3 + SIDE[side] - (u % 2)));
  }

  // The tank stands in a frame of iron. Acid fills two thirds of the glass, and bubbles rise in it.
  const strap = leather(61);
  rig
    .bone('tank', 'body', [0, 20, -4])
    .box([-3.6, 12.8, -3.5], [3.6, 23.4, -2.7], metal('iron', 1))
    .box([-3.3, 12.6, -7.8], [3.3, 14.2, -3.2], metal('brass'))
    .box([-3.3, 22, -7.8], [3.3, 23.4, -3.2], metal('brass'))
    .box([-0.7, 23.4, -6.2], [0.7, 24.6, -4.8], metal('iron', 2))
    .box([-1.6, 24.6, -7], [1.6, 25.2, -4], (u, v, w, h, side) => ink('red', (side === 'up' ? 2 : 1) - (u === 1 && v === 1 && side === 'up' ? 2 : 0)))
    .box([-3.75, 11.8, 2.6], [-2.35, 24.4, 3], { back: null, rest: strap })
    .box([2.35, 11.8, 2.6], [3.75, 24.4, 3], { back: null, rest: strap })
    .box([-3.75, 24.3, -3], [-2.35, 24.8, 3], strap)
    .box([2.35, 24.3, -3], [3.75, 24.8, 3], strap)
    // The hose runs around the right hip.
    .box([-4.6, 12.8, -6.2], [-3.3, 13.8, -5.2], rubber(62))
    .box([-5.4, 10.6, -6.2], [-4.4, 13.8, -5.2], rubber(63))
    .box([-5.4, 10.6, -5.2], [-4.4, 11.6, 0.6], rubber(64))
    // The glass has only its edges and two streaks of light.
    .box([-2.9, 14.2, -7.4], [2.9, 22, -3.4], { up: null, down: null, front: null, rest: (u, v, w, h) => (u === 0 || u === w - 1 ? ink('iron', 4) : (u === 1 && v < 4) || (u === 2 && v < 2) ? ink('bone', 6) : null) });
  rig.bone('acid', 'tank', [0, 18, -5.4]).box([-2.4, 14.2, -6.9], [2.4, 20.4, -3.6], { front: null, down: null, rest: (u, v, w, h, side) => ink('acid', side === 'up' ? 4 : v === 0 ? 4 : 3 - (v > h - 3 ? 1 : 0) - (hash(u, v >> 1, 65) > 0.75 ? 1 : 0), 10) });
  for (const [i, [x, y, z, size]] of [[-1.4, 14.4, -7.1, 1], [0.9, 14.4, -7.1, 1.2], [2.55, 14.4, -5.2, 1], [-2.55, 14.4, -4.6, 1]].entries())
    rig.bone('bubble_' + i, 'tank', [x, y, z]).box([x - size / 2, y, z - size / 2], [x + size / 2, y + size, z + size / 2], () => ink('acid', 5, 12));
  rig
    .bone('nozzle', 'tank', [-5, 11.6, 1])
    .box([-5.6, 9.8, -0.2], [-4.2, 12, 2], metal('brass'))
    .box([-5.3, 6.4, 0.3], [-4.5, 9.8, 1.5], metal('iron', 3))
    .box([-5.5, 5.6, 0.1], [-4.3, 6.4, 1.7], metal('brass', 3));
  return rig;
}
export const rig = outfit();

/* --------------------------------------------------------------- icons */

const LETTERS = {
  k: ['net', 0], K: ['net', 1], a: ['acid', 1], A: ['acid', 3], w: ['acid', 5], b: ['bone', 2], B: ['bone', 4], h: ['bone', 6], c: ['canvas', 1], C: ['canvas', 3], H: ['canvas', 4],
  s: ['straw', 1], S: ['straw', 3], T: ['straw', 5], r: ['rubber', 1], R: ['rubber', 3], l: ['leather', 1], L: ['leather', 3], m: ['brass', 1], M: ['brass', 3], N: ['brass', 4],
  i: ['iron', 1], I: ['iron', 3], g: ['kerchief', 1], G: ['kerchief', 3], Y: ['kerchief', 4], e: ['red', 1], E: ['red', 2], f: ['flesh', 2],
};
const ICONS = {
  hat: ['................', '.....kkkkkk.....', '....kTSTSSsk....', '...kTSSBhSSsk...', '...kSTSBBSssk...', '...klLLbbLllk...', '.kkkkkkkkkkkkkk.', 'kTSTSSTSSTSSsssk', '.kkkkkkkkkkkkkk.', '..kK.K.K.K.K.k..', '..kK..K.K.K..k..', '..kK.K.K.K.K.k..', '..kK..K.K.K..k..', '..kGYGGYGGGggk..', '...kkkkkkkkkk...', '................'],
  scarf: ['................', '................', '...kkkkkkkkkk...', '..kYGGGGGGGGgk..', '.kGGkkkkkkkkGgk.', '.kGk........kgk.', '.kGGkk....kkGgk.', '.kYGGGkkkkGGGgk.', '..kGYGGGGGGYgk..', '..kgGGYGGGGGgk..', '...kgGGGYGGgk...', '....kgGGGGgk....', '.....kgGYgk.....', '......kggk......', '.......kk.......', '................'],
  sweater: ['................', '..kkkk....kkkk..', '.kBhBbkkkkBhBbk.', '.kbBBbHCCHbBBbk.', 'kHkbbkHMcCkbbkck', 'kCHkCCHCcCCCkCck', 'kCEfkCHMcCckfEck', 'kCfEkCCCcCckEfck', 'kCHCkLHMcCLkCCck', 'kGGgkLCCcCLkGGgk', '.kkkkLCMcCLkkkk.', '...kclLNMlLck...', '...kCHCCcCCck...', '...kCCcCcCcck...', '....kkkkkkkk....', '................'],
  pants: ['................', '...kkkkkkkkkk...', '...kllLNMllkk...', '...kHCCCcCCck...', '...kCHCCcCcck...', '...kCCckkCCck...', '...khBBkkhBBk...', '...kBBbkkBBbk...', '...kbbfkkbbfk...', '...klLlkklLlk...', '...kCHckkCHck...', '...kCCckkCCck...', '...kcCckkcCck...', '...kccckkccck...', '....kkk..kkk....', '................'],
  boots: ['................', '................', '..kkkkk..kkkkk..', '..kYGGk..kGGYk..', '..krRrk..krRrk..', '..kRrrk..krrRk..', '..krrak..krrrk..', '..kRrrk..karRk..', '..krrrk..krrrk..', '.kkRrrk..krrRkk.', 'kRRrrrk..krrrRRk', 'krrarrk..krrrrrk', 'kYGYGYk..kYGYGYk', '.kkkkkk..kkkkkk.', '................', '................'],
  mittens: ['................', '..kkkkk..kkkkk..', '..kYGGk..kGGYk..', '..kgggk..kgggk..', '..kRrrk..krrRk..', '..kRrrk..krrRk..', '..kRrrkkkkrrRk..', '.kkRrrk..krrRkk.', 'krkRrrk..krrRkrk', 'krrrrrk..krrrrrk', '.krrrrk..krrrrk.', '..krrrk..krrrk..', '..krkrk..krkrk..', '...k.k....k.k...', '................', '................'],
  ornament: ['......kEEk......', '.....keeeek.....', '......kIk.......', '...kkkkkkkkk....', '...kNMMMMMmk....', '...kIkkkkkIk....', '...kI.hkkkIk....', '...kIhAAAAIkkk..', '...kIAAwAaIk.kk.', '...kIAAAAaIk..k.', '...kIwAAaaIk..k.', '...kIAAAwaIk.kmk', '...kNMMMMMmk.kMk', '...kkkkkkkkkkkIk', '.........kkkkkIk', '..............k.'],
};
export const icons = Object.fromEntries(Object.entries(ICONS).map(([name, rows]) => [name, icon(name, rows, LETTERS, INKS)]));

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const tailor = new Tailor('exterminator', { rig, pieces: PIECES, sways: SWAYS });
  for (const slot of Object.keys(PIECES)) tailor.sew(slot, INKS, icons[slot]);
  tailor.finish();
}
