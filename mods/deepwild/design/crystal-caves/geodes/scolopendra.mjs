// The Crystal Scolopendra: a head, one ring that is drawn many times, and a last ring with the long hind legs. What carries it
// lies at y = 0, its back is up and it walks towards +z. The page and the mod lay the rings along the way of the head.
import { Rig, clip, fromRows, hash, ink, patch, ramps, save } from '../../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../../eggs.mjs';
import { COLOURS } from './palette.mjs';
import { SPRITES } from './tiles.mjs';

const out = new URL('../../../mod/', import.meta.url);

const SHARED = {
  // Black like the basalt it lies on, with a cold shine.
  shell: '08080c 101016 191921 252530 363645 53536a 8f8fa8',
  // Legs as pale as what never sees the sun.
  bone: '4a3a44 77606c a08a94 c4b2b8 ded0d2 f4ecea',
  flesh: '1a060c 3a111c 5f2030 883648 b0586a d08c94',
  fang: '10070a 2a0f10 4e1a15 7a301d a4582e cf9a5c',
  tooth: '8a7468 c4b098 eee0c8',
  eye: '2a2436 8a84b0 ece8ff',
};
const SKINS = Object.fromEntries(['violet', 'rose', 'honey'].map((hue) => [hue, ramps({ ...SHARED, deep: COLOURS[hue + '_deep'], pale: COLOURS[hue + '_pale'], milk: COLOURS.milk })]));
const key = (ramp, letters = '0123456', glow = 0) => Object.fromEntries([...letters].map((d, i) => [d, ink(ramp, i, glow)]));
const rows = (text, ...keys) => fromRows(text.trim().split('\n').map((r) => r.trim()), Object.assign({}, ...keys));

/* ------------------------------------------------------------- pictures */

// A plate of the back from behind to the front. Two furrows run along it, and its hind edge lies over the next one.
const PLATE = rows(`
  24455555555442
  12344444444321
  11233222233211
  01342122122431
  01341112112431
  01241112111421
  01241111111420
  01231111112310
  00121111111210
  00011111111000`, key('shell'));
const rim = (u, v, w, h) => ink('shell', v === 0 ? 4 : 1 + (hash(u, v, 3) > 0.7 ? 1 : 0));
// The belly: soft, wet and ribbed.
const BELLY = rows(`
  2344334432
  1233223321
  1344224431
  1344224431
  1343223431
  1343223431
  1333223331
  1232112321
  0121001210`, key('flesh'));
const soft = (seed) => (u, v) => ink('flesh', 2 + patch(u, v, seed));
/** A joint of a leg from the body outwards: dark where it bends, pale in between. `side` is +1 for the left. */
const joint = (side, from, to, seed) => (u, v, w, h, face) => {
  const along = face === 'front' || face === 'back' || face === 'up' || face === 'down' ? (side > 0 ? u : w - 1 - u) : 0;
  const t = w > 1 ? along / (w - 1) : 0;
  const step = from + (to - from) * t + (face === 'up' ? 1 : face === 'down' ? -1 : 0) * 0.8;
  return along === 0 || along === w - 1 ? ink('bone', 0) : ink('bone', Math.round(step + patch(u, v, seed) * 0.6));
};
/** The claw takes the colour of the crystals it walks on. */
const claw = (side) => (u, v, w) => { const t = (side > 0 ? u : w - 1 - u) / Math.max(1, w - 1); return t < 0.35 ? ink('bone', 3) : ink('deep', t > 0.8 ? 5 : 2); };

// Seen from above, from its neck to its brow.
const SKULL = rows(`
  122333333221
  123444444321
  123432234321
  124431134421
  124421124421
  124521125421
  123521125321
  012421124210
  001233332100`, key('shell'));
// Its face: a cluster of eyes on each side that can hardly see. At rest the mouth and the claws are drawn in, and it is black.
const FACE = rows(`
  123344443321
  2ab234432ba2
  1ba123321ab1
  01b112211b10
  001011110100
  000100001000`, key('shell'), { a: ink('eye', 2, 7), b: ink('eye', 1, 5) });
const MAW = rows(`
  tfrrft
  ftmmtf
  rmmmmr
  tfmmft
  rtmmtr
  ftrrtf`, { f: ink('flesh', 2), r: ink('flesh', 4), m: ink('flesh', 0), t: ink('tooth', 2) });
const flap = (s) => rows(s > 0 ? `
  455
  t34
  345
  t23
  344
  t12` : `
  554
  43t
  543
  32t
  443
  21t`, key('flesh'), { t: ink('tooth', 2) });
const hook = (u, v, w, h, side) => ink('fang', (side === 'up' ? 4 : side === 'down' ? 1 : 3) - (v === h - 1 ? 1 : 0) + (hash(u, v, 9) > 0.8 ? 1 : 0));
const sting = (u, v, w, h, side) => ink('fang', side === 'up' ? 3 - Math.round((v / h) * 2) : 1 - (u > w / 2 ? 1 : 0));
const feeler = (n) => (u, v, w, h) => { const l = Math.max(w, h); const t = h > w ? v : u; return ink('bone', (t + n) % 3 === 0 ? 0 : t > l * 0.6 ? 3 : 2); };

/* --------------------------------------------------------------- parts */

const gems = { ...key('deep'), ...key('pale', 'ABCDEFG'), ...key('milk', 'abcdefg') };
/** A flat tuft of the caves on its back, on two crossed cards. */
function tuft(rig, name, parent, [x, y, z], picture, turn) {
  const art = fromRows(SPRITES[picture].trim().split('\n'), gems);
  for (const [i, yaw] of [45, -45].entries()) rig.bone(name + 'ab'[i], parent, [x, y, z], [turn[0], turn[1] + yaw, turn[2]]).card(2, z, [x - 8, y - 0.5], [x + 8, y + 15.5], art, (u, v, w, h, s, p) => art(w - 1 - u, v));
}
/** A leg with three joints. It reaches out of the body to `side` and stands on its claw. */
function leg(rig, name, side, y, [a, b, c], thick) {
  const box = (x0, x1, r) => [[Math.min(side * x0, side * x1), y - r, -r], [Math.max(side * x0, side * x1), y + r, r]];
  const names = ['_1', '_2', '_3'].map((n) => name + n);
  rig.bone(names[0], 'body', [side * 5, y, 0], [0, 0, side * 30]).box(...box(5, 5 + a, thick), joint(side, 1, 3, 11));
  rig.bone(names[1], names[0], [side * (5 + a), y, 0], [0, 0, side * -70]).box(...box(5 + a, 5 + a + b, thick * 0.8), joint(side, 3, 4, 12));
  rig.bone(names[2], names[1], [side * (5 + a + b), y, 0], [0, 0, side * -20]).box(...box(5 + a + b, 5 + a + b + c, 0.5), claw(side));
}
function ring(last) {
  const rig = new Rig();
  rig.bone('body', null, [0, 0, 0])
    .box([-5, 3, -4.5], [5, 6, 4.5], { up: null, down: BELLY, rest: soft(4) })
    .box([-7, 5.5, -5.5], [7, 7.5, 4.5], { up: PLATE, down: soft(5), rest: rim });
  // What shows in the joint before it when the body bends: soft skin, and under the plates a smaller one. It turns half as
  // far as the joint, around the middle of the plates.
  rig.bone('skin', 'body', [0, 5.25, 4.5])
    .box([-4.5, 3.3, 1.5], [4.5, 6, 7.5], { down: soft(6), rest: soft(9) })
    .box([-6.2, 5.7, 1.5], [6.2, 7.2, 7.5], { down: soft(5), rest: (u, v, w, h) => ink('shell', hash(u, v, 5) > 0.75 ? 1 : 0) });
  if (!last) {
    tuft(rig, 'gem_0', 'body', [0, 7, 0], 'cluster', [0, 10, 0]);
    tuft(rig, 'gem_1', 'body', [-3.5, 7, 1], 'bud', [0, 30, 14]);
    tuft(rig, 'gem_2', 'body', [3, 7, -1], 'druse', [0, 60, -10]);
  }
  for (const [name, side] of [['leg_l', 1], ['leg_r', -1]]) leg(rig, name, side, 4.5, last ? [11, 12, 9] : [8, 8, 4], last ? 1.25 : 1);
  return rig;
}
function head() {
  const rig = new Rig();
  rig.bone('body', null, [0, 0, 0])
    .box([-6, 2, 0], [6, 8, 9], { up: SKULL, front: FACE, down: soft(7), rest: rim });
  rig.bone('maw', 'body', [0, 5, 8.5]).box([-3, 2, 9], [3, 8, 9.3], { front: MAW, rest: null });
  tuft(rig, 'gem', 'body', [0, 7.5, 3], 'druse', [0, 20, 0]);
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const at = (x0, y0, z0, x1, y1, z1) => [[Math.min(s * x0, s * x1), y0, z0], [Math.max(s * x0, s * x1), y1, z1]];
    rig.bone('lip_' + name, 'body', [s * 3, 5, 9.3]).box(...at(0, 2, 9.3, 3, 8, 10.3), { front: flap(s), rest: soft(8) });
    rig.bone('palp_' + name, 'body', [s * 2.5, 2, 8], [20, s * 12, 0]).box(...at(2, 1, 8, 3, 2, 13), feeler(1));
    // The claws with the venom grow where other rings have legs.
    rig.bone('hook_' + name, 'body', [s * 5, 2, -2], [0, s * 16, 0]).box(...at(3.5, 0, -3, 8.5, 4, 4), hook);
    rig.bone('fang_' + name, 'hook_' + name, [s * 6.5, 2, 4], [0, s * -28, 0]).box(...at(5, 0.5, 3.5, 8, 3.5, 10), hook);
    rig.bone('tip_' + name, 'fang_' + name, [s * 6.5, 2, 10], [0, s * -34, 0]).box(...at(5.75, 1.25, 9.5, 7.25, 2.75, 15), sting);
    let parent = 'body';
    for (let i = 0; i < 4; i++) {
      const bone = `feel_${name}${i}`;
      const z = 8 + i * 9;
      rig.bone(bone, parent, [s * 3.5, 7, z], i ? [5, s * 4, 0] : [-16, s * 24, 0]).box(...at(3, 6.5, z, 4, 7.5, z + 9), feeler(i));
      parent = bone;
    }
  }
  return rig;
}

const still = (rig) => ({ still: clip(rig, true, [[0, { turn: { body: [0, 0, 0] } }], [1, { turn: { body: [0, 0, 0] } }]]) });
for (const [id, rig] of [['scolopendra_head', head()], ['scolopendra_ring', ring(false)], ['scolopendra_tail', ring(true)]])
  save({ id, rig, skins: SKINS, clips: still(rig), code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/crystal-caves/geodes/scolopendra.mjs' });
spawnEgg('crystal_scolopendra', ['#08080c', '#252530', '#53536a', '#a77be0']);
