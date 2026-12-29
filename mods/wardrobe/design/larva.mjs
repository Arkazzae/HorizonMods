// The Larva Costume: a striped onesie as fat as a larva of the Brood Warrens in Deepwild, a headband with feelers that never
// keep still, and a tail to sit on.
import { hash, ink, ramps } from '../../../shared/mobs/rig.mjs';
import { COMMON } from '../../deepwild/design/brood-warrens/palette.mjs';
import { Tailor, icon, player } from './tailor.mjs';

export const PIECES = {
  hat: ['band'],
  scarf: ['neck'],
  sweater: ['belly', 'belly_l', 'belly_r'],
  pants: ['legs_l', 'legs_r'],
  boots: ['foot_l', 'foot_r'],
  mittens: ['hand_l', 'hand_r'],
  ornament: ['tail'],
};
export const SWAYS = { feeler_l: 'Feeler', feeler_r: 'Feeler', tip_l: 'Feeler', tip_r: 'Feeler', tail: 'Feeler', rump: 'Feeler' };
/** Every colour is one of the nest. */
export const INKS = ramps({ skin: COMMON.skin, flesh: COMMON.flesh, bone: COMMON.bone, acid: COMMON.acid, dark: '211a2e' });

/* ------------------------------------------------------------- pictures */

const SIDE = { up: 0.6, down: -1.6, front: 0, back: 0, left: 0, right: 0 };
const flat = (side) => side === 'up' || side === 'down';
/** Plush that is stuffed: light where it swells, bruised where it is sewn, and short hairs here and there. */
const plush = (seed, tone = 4) => (u, v, w, h, side) => {
  const t = flat(side) ? 0 : v / Math.max(1, h - 1);
  const swell = flat(side) ? 0 : v === 0 ? -0.4 : v === h - 1 ? -1.8 : 0.5 - t * 1.1;
  return ink('skin', Math.round(tone + SIDE[side] + swell + (hash(u, v, seed) > 0.84 ? 0.7 : hash(u >> 1, v, seed) < 0.14 ? -0.7 : 0)));
};
/** The violet stripe between two rolls. */
const stripe = (seed, tone = 3) => (u, v, w, h, side) => ink('flesh', Math.round(tone + SIDE[side] + (v === 0 && h > 1 ? 0.6 : 0) + (hash(u, v, seed) > 0.75 ? 0.8 : hash(u, v, seed) < 0.2 ? -0.8 : 0)));
/** A pale belly on the front of a roll, with a seam down the middle. */
const pale = (seed) => (u, v, w, h, side) => {
  const x = Math.abs(u + 0.5 - w / 2);
  if (x > w * 0.32) return plush(seed)(u, v, w, h, side);
  return ink('skin', v === h - 1 ? 3 : x < 0.6 ? 4 : 5);
};
const claw = (u, v, w, h) => ink('bone', 2 + Math.round((3 * v) / Math.max(1, h - 1)));
const glow = () => ink('acid', 3, 9);

/* --------------------------------------------------------------- bones */

function outfit() {
  const rig = player();
  // The headband carries the forehead of a larva, with an eye on each side.
  rig
    .bone('band', 'head', [0, 24, 0])
    .box([-4.6, 29.6, -4.6], [4.6, 31, 4.6], { up: null, down: null, rest: stripe(1) })
    .box([-4.4, 30.8, -4.2], [4.4, 32.8, 4.4], { down: null, rest: plush(2) })
    .box([-3, 31, 4.3], [3, 34, 5.4], { back: null, rest: (u, v, w, h, side) => (side === 'front' && v === 1 && (u === 0 || u === w - 1) ? ink('acid', 4) : side === 'front' && v === 1 && (u === 1 || u === w - 2) ? ink('bone', 1) : ink('bone', 4 + (v === 0 ? 1 : v === h - 1 ? -1 : 0) + (side === 'up' ? 1 : 0))) });
  for (const [n, s] of [['l', 1], ['r', -1]]) {
    const x = s * 2.4;
    rig.bone('feeler_' + n, 'band', [x, 32.6, 2.6], [22, 0, -s * 20]).box([x - 0.5, 32.4, 2.1], [x + 0.5, 37, 3.1], stripe(4 + s, 2));
    rig.bone('tip_' + n, 'feeler_' + n, [x, 36.8, 2.6], [34, 0, -s * 14]).box([x - 0.45, 36.6, 2.15], [x + 0.45, 40, 3.05], stripe(6 + s, 3)).box([x - 1.1, 40, 1.5], [x + 1.1, 42.2, 3.7], (u, v, w, h, side) => ink('skin', 4 + (side === 'up' ? 1 : 0) - (v === h - 1 ? 1 : 0)));
  }

  // A violet roll around the neck, with a pair of soft pincers under the chin.
  const ruff = (seed) => (u, v, w, h, side) => ink('flesh', Math.round(3.4 + SIDE[side] + (flat(side) ? 0 : v === 0 ? 0.8 : v === h - 1 ? -1.4 : 0) + (hash(u, v, seed) > 0.8 ? 0.9 : hash(u >> 1, v, seed) < 0.2 ? -0.8 : 0)));
  const neck = rig.bone('neck', 'body', [0, 24, 0]).box([-5.3, 22, -3.8], [5.3, 24.8, 3.9], ruff(8));
  const pincer = (u, v, w, h, side) => ink('bone', 5 + Math.round(SIDE[side] / 2) - (v === h - 1 ? 1 : 0));
  for (const s of [-1, 1]) neck.box([s * 2.4 - 0.8, 22.2, 3.9], [s * 2.4 + 0.8, 24, 5.2], { back: null, rest: pincer }).box([s * 1.6 - 0.6, 20.6, 4.1], [s * 1.6 + 0.6, 22.2, 5.1], pincer);

  // Three rolls with stripes between them, and little legs down the front.
  const belly = rig
    .bone('belly', 'body', [0, 24, 0])
    .box([-4.7, 20.9, -2.8], [4.7, 24.4, 2.9], { down: null, front: pale(11), rest: plush(11) })
    .box([-4.55, 19.9, -2.6], [4.55, 20.9, 2.65], { up: null, down: null, rest: stripe(12) })
    .box([-5, 16.4, -3.2], [5, 19.9, 3.5], { front: pale(13), rest: plush(13) })
    .box([-4.6, 15.4, -2.7], [4.6, 16.4, 2.8], { up: null, down: null, rest: stripe(14) })
    .box([-4.9, 11.6, -3], [4.9, 15.4, 3.3], { front: pale(15), rest: plush(15) });
  for (const [y, z] of [[17, 3.5], [12.6, 3.3]])
    for (const s of [-1, 1]) belly.box([s * 3.4 - 0.6, y, z], [s * 3.4 + 0.6, y + 1.2, z + 1.3], { back: null, rest: () => ink('bone', 3) }).box([s * 3.4 - 0.4, y - 0.7, z + 0.5], [s * 3.4 + 0.4, y + 0.1, z + 1.2], claw);
  // The gut shines through the back.
  for (const [i, [y, z]] of [[21.8, -2.8], [17.4, -3.2], [12.8, -3]].entries()) rig.bone('gut_' + i, 'belly', [0, y, z]).box([-1, y, z - 0.35], [1, y + 1.8, z], glow);

  for (const [n, s] of [['l', 1], ['r', -1]]) {
    const across = (a, b, y0, y1, z0, z1) => (s > 0 ? [[a, y0, z0], [b, y1, z1]] : [[-b, y0, z0], [-a, y1, z1]]);
    rig
      .bone('belly_' + n, 'arm_' + n, [s * 5, 22, 0])
      .box(...across(3.4, 8.8, 20.4, 24.6, -2.8, 2.8), plush(21 + s))
      .box(...across(3.5, 8.5, 19.4, 20.4, -2.5, 2.5), { up: null, down: null, rest: stripe(23 + s) })
      .box(...across(3.4, 8.7, 15.8, 19.4, -2.7, 2.7), plush(25 + s))
      .box(...across(3.5, 8.5, 14.8, 15.8, -2.5, 2.5), { up: null, rest: stripe(27 + s) });
    const hand = rig.bone('hand_' + n, 'arm_' + n, [s * 5, 22, 0]).box(...across(3.35, 8.65, 11.4, 14.9, -2.65, 2.65), plush(31 + s, 3));
    for (const z of [-1.4, 1.4]) hand.box(...across(5.4, 6.6, 9.8, 11.4, z - 0.5, z + 0.5), claw);
    rig
      .bone('legs_' + n, 'leg_' + n, [s * 2, 12, 0])
      .box(...across(0.02, 4.7, 8.4, 12.2, -2.7, 2.7), plush(41 + s))
      .box(...across(0.03, 4.4, 7.4, 8.4, -2.4, 2.4), { up: null, down: null, rest: stripe(43 + s) })
      .box(...across(0.02, 4.6, 4, 7.4, -2.6, 2.6), plush(45 + s))
      .box(...across(0.03, 4.4, 3, 4, -2.4, 2.4), { up: null, rest: stripe(47 + s) });
    const foot = rig.bone('foot_' + n, 'leg_' + n, [s * 2, 12, 0]).box(...across(0.01, 4.8, 0, 4.6, -2.8, 2.8), plush(51 + s, 3)).box(...across(0.05, 4.7, 0, 2.4, 2.8, 4.4), plush(53 + s, 4));
    for (const x of [1.1, 2.4, 3.7]) foot.box(...across(x - 0.45, x + 0.45, 0, 1, 4.4, 5.6), (u, v, w, h, side) => ink('bone', side === 'front' ? 5 : 4));
  }

  // The hind end of the larva. It wags.
  rig
    .bone('tail', 'body', [0, 14, -2.6], [-14, 0, 0])
    .box([-4, 9.6, -6.4], [4, 15.6, -2.4], { front: null, rest: plush(61) })
    .box([-3.4, 9.9, -7.4], [3.4, 15.1, -6.4], { front: null, rest: stripe(62) });
  rig
    .bone('rump', 'tail', [0, 12.4, -7.2], [-16, 0, 0])
    .box([-2.9, 9.9, -10.8], [2.9, 14.6, -7.4], { front: null, rest: plush(63) })
    .box([-0.6, 12, -13.4], [0.6, 13.2, -10.8], (u, v, w, h, side) => ink('bone', side === 'back' ? 5 : 3 + (side === 'up' ? 1 : 0)));
  rig.bone('gut_tail', 'tail', [0, 15.6, -4.4]).box([-1, 15.6, -5.6], [1, 15.95, -3], glow);
  return rig;
}
export const rig = outfit();

/* --------------------------------------------------------------- icons */

const LETTERS = {
  k: ['dark', 0], v: ['flesh', 1], V: ['flesh', 3], W: ['flesh', 4], d: ['skin', 1], s: ['skin', 2], S: ['skin', 3], l: ['skin', 4], h: ['skin', 5], b: ['bone', 2], B: ['bone', 4], H: ['bone', 6], a: ['acid', 2], A: ['acid', 4],
};
const ICONS = {
  hat: ['..kkk......kkk..', '.khlSk....khlSk.', '.klSsk....klSsk.', '..kkVk....kVkk..', '....kVk..kVk....', '....kWk..kWk....', '.....kVkkVk.....', '....kkVkkVkk....', '..kkhkBHHBkhkk..', '.khlkABbbBAklSk.', '.klSkBBBBBBkSsk.', '.kVWkbBBBBbkWVk.', '.kvVVkkkkkkVVvk.', '..kvvVVVVVVvvk..', '...kkkkkkkkkk...', '................'],
  scarf: ['................', '................', '...kkkkkkkkkk...', '..kWWWVVVVWVvk..', '.kWVkkkkkkkkVvk.', 'kWVk........kVvk', 'kVVk........kVvk', 'kVvVkk....kkVVvk', 'kvVWWWkkkkWVVvvk', '.kvVkHBkkBHkVvk.', '.kvvkBBkkBBkvvk.', '..kkvkBkkBkvkk..', '....kkBBBBkk....', '.....kkbbkk.....', '......kkkk......', '................'],
  sweater: ['................', '..kkkkk..kkkkk..', '.khllllkkhlllSk.', '.klSkhhhhhhkSsk.', 'khSskBhhhhBkSssk', 'kVvkvVWVVWVvkVvk', 'khlkhhhhhhhhkhlk', 'klSkBhhhhhhBklSk', 'kSskSlhhhhlSkSsk', 'kVvkvVWVVWVvkVvk', 'kkkkhhhhhhhhkkkk', '...kBhhhhhhBk...', '...klhhhhhhlk...', '...kSslllSSsk...', '....kkkkkkkk....', '................'],
  pants: ['................', '...kkkkkkkkkk...', '..khlllllllSsk..', '..klSllllSlSsk..', '..kSSsskksSSsk..', '..kvVVvkkvVVvk..', '..khllSkkhllSk..', '..kllSskkllSsk..', '..kSSssk.kSssk..', '..kvVVvk.kVVvk..', '...khlSk.khlSk..', '...klSsk.klSsk..', '...kSsdk.kSsdk..', '....kkk...kkk...', '................', '................'],
  boots: ['................', '................', '..kkkkk..kkkkk..', '..kvVVk..kVVvk..', '..khlSk..kSlhk..', '..kllSk..kSllk..', '..klSsk..ksSlk..', '.kkSSsk..ksSSkk.', 'khllSsk..ksSllhk', 'klSSssk..kssSSlk', 'kSssddk..kddssSk', 'HkBkBkk..kkBkBkH', 'k.k.k......k.k.k', '................', '................', '................'],
  mittens: ['................', '..kkkkk..kkkkk..', '..kvVVk..kVVvk..', '..khlSk..kSlhk..', '..kllSk..kSllk..', '..klSSk..kSSlk..', '.kkllSk..kSllkk.', 'khklSsk..ksSlkhk', 'klSSssk..kssSSlk', '.kSsssk..ksssSk.', '..kkkkk..kkkkk..', '..kBkBk..kBkBk..', '..kHkHk..kHkHk..', '...k.k....k.k...', '................', '................'],
  ornament: ['................', '................', '.......kkkkk....', '......khlAAlkk..', '....kkVlhAAhllk.', '...kWVvkllhlhlk.', '..khlkVvklSllSk.', '.khlSskVvkSSSsk.', '.klSSssvvkSSssk.', '.kSSsssdkkssddk.', '.kkSssddk.kkkk..', 'kHBksddk........', 'HBbkkkk.........', 'Bbk.............', 'kk..............', '................'],
};
export const icons = Object.fromEntries(Object.entries(ICONS).map(([name, rows]) => [name, icon(name, rows, LETTERS, INKS)]));

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const tailor = new Tailor('larva', { rig, pieces: PIECES, sways: SWAYS });
  for (const slot of Object.keys(PIECES)) tailor.sew(slot, INKS, icons[slot]);
  tailor.finish();
}
