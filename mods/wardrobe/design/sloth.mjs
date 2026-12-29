// The Sloth Outfit, sewn from the fur, the claws and the crystals of the Crystal Sloth. It is drawn like a mob: the body has
// the measures of a player in skin pixels, with the feet at y = 0 and the front towards +z.
import { writeFileSync } from 'node:fs';
import { Rig, clamp, fromRows, hash, ink } from '../../../shared/mobs/rig.mjs';
import { babyFace, cropped, face, fringe, horn, muzzle, pale, skins } from '../../deepwild/design/crystal-caves/fur.mjs';
import { encodePng, texturePng } from '../../furnitureanddecor/design/lib/png.mjs';

/** The bones of every piece. What hangs on them belongs to it as well. */
export const PIECES = {
  hat: ['hat'],
  scarf: ['scarf'],
  sweater: ['coat', 'coat_l', 'coat_r'],
  pants: ['pants_l', 'pants_r'],
  boots: ['boot_l', 'boot_r'],
  mittens: ['mitten_l', 'mitten_r'],
  ornament: ['baby'],
};
/** Pieces with crystals come in every colour. The first one is in the name of the garment itself. */
const COLOURED = ['hat', 'scarf', 'sweater'];
const SWAYS = { pendant: 'Bell', baby_head: 'Pom' };

/* ------------------------------------------------------------- pictures */

/** Shaggy fur, drawn as tufts that overlap like shingles: light where a tuft swells and dark under its tip. */
const TUFTS = ['33223322', '32213221', '22112211', '21022102', '23322332', '13321332', '12221222', '02210221'];
const hair = (seed, tone = 2) => (u, v, w, h, side) => {
  const slide = Math.floor(hash(seed, 1) * 8);
  const n = hash(u >> 1, v >> 1, seed);
  const row = side === 'up' || side === 'down' ? TUFTS[(v * 2 + slide) & 7] : TUFTS[(v + slide) & 7];
  const shade = { up: 1, down: -1, back: 0 }[side] ?? 0;
  return ink('fur', tone - 2 + +row[(u + slide) & 7] + shade + (n > 0.88 ? 1 : n < 0.1 ? -1 : 0));
};
/** A crystal that stands up: dark at its foot, bright at the tip. */
const shard = (tip) => (u, v, w, h, side) => {
  const tone = { front: 3, right: 2, left: 3, back: 3, up: 5, down: 1 }[side];
  return ink('gem', side === 'up' ? (tip ? 7 : 4) : tone + (u === 0 && w > 1 ? 1 : 0) + (tip ? 1 : 0) + (v < h * 0.4 ? 1 : 0), 10);
};
/** The coat has a pale belly with ragged edges and three crystals for buttons. */
const belly = (u, v, w) => {
  const mid = (w - 1) / 2;
  const edge = 2.6 + (hash(v, 3, 7) > 0.55 ? 1 : 0) - (v < 2 || v > 10 ? 1 : 0);
  if (Math.abs(u - mid) > edge) return hair(41)(u, v, w, 13, 'front');
  if ((v === 3 || v === 6 || v === 9) && Math.abs(u - mid) < 1) return ink('gem', u < mid ? 5 : 3, 8);
  return ink('mask', 2 - (hash(u, v >> 1, 9) < 0.25 ? 1 : 0) - (v > 10 ? 1 : 0) + (v < 2 ? 1 : 0));
};
const cuff = (seed, tone, line) => (u, v, w, h, side) => (side === 'up' || side === 'down' || v < h - line ? hair(seed, tone)(u, v, w, h, side) : ink('mask', 1 + (hash(u, v, seed) > 0.5 ? 1 : 0)));

/* --------------------------------------------------------------- bones */

function outfit() {
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  rig.bone('body', 'root', [0, 12, 0]);
  rig.bone('head', 'body', [0, 24, 0]);
  rig.bone('arm_l', 'body', [5, 22, 0]);
  rig.bone('arm_r', 'body', [-5, 22, 0]);
  rig.bone('leg_l', 'root', [2, 12, 0]);
  rig.bone('leg_r', 'root', [-2, 12, 0]);
  const spike = (name, parent, [x, y, z], w, l, turn) =>
    rig
      .bone(name, parent, [x, y, z], turn)
      .box([x - w / 2, y - 1, z - w / 2], [x + w / 2, y + l, z + w / 2], { down: null, rest: shard(false) })
      .box([x - w / 2 + 0.5, y + l, z - w / 2 + 0.5], [x + w / 2 - 0.5, y + l + 1.5, z + w / 2 - 0.5], { down: null, rest: shard(true) });

  // The hood is the head of a sloth. It sits on the crown, and the player looks out from under its chin.
  rig
    .bone('hat', 'head', [0, 24, 0])
    .box([-4.7, 23.5, -4.8], [4.7, 32.7, 3], { front: null, down: null, rest: hair(51) })
    .box([-4.9, 23, 2.4], [-3.5, 31, 4.7], hair(52, 3))
    .box([3.5, 23, 2.4], [4.9, 31, 4.7], hair(53, 3))
    .box([-4, 30.4, -2.4], [4, 37.4, 5.2], { front: face, down: () => ink('dark', 1), rest: cropped(54) })
    .box([-2, 31.4, 5.2], [2, 34.4, 6.6], { front: muzzle, back: null, rest: pale(1) })
    .box([-3, 37.4, -1.6], [3, 38.3, 3.4], { down: null, rest: hair(55, 3) });
  for (const [a, b] of [[2, 3], [-3, -2]]) rig.bone('hat_eye' + (a > 0 ? '_l' : '_r'), 'hat', [a, 35, 5.2]).box([a, 34.4, 5.2], [b, 35.4, 5.28], { front: () => ink('eye', 0), rest: null }).box([a + 0.5, 34.9, 5.2], [b, 35.4, 5.32], { front: () => ink('eye', 1), rest: null });
  spike('hat_gem_0', 'hat', [0.2, 37.4, -2.6], 2.6, 4, [-32, 0, 4]);
  spike('hat_gem_1', 'hat', [3, 35.6, -3.2], 2, 2.6, [-40, 0, -34]);
  spike('hat_gem_2', 'hat', [-2.9, 35.8, -3], 2, 3.2, [-36, 0, 32]);

  rig
    .bone('scarf', 'body', [0, 24, 0])
    .box([-5.3, 21.9, -3.5], [5.3, 24.5, 3.7], { down: null, rest: hair(61, 3) })
    .card(2, 3.75, [-5, 19.2], [5, 22], fringe([1, 3, 2, 3, 1, 2, 3, 2, 3, 1], 62))
    .card(2, -3.55, [-5, 19.2], [5, 22], fringe([2, 1, 3, 2, 3, 3, 1, 2, 1, 2], 63));
  rig
    .bone('pendant', 'scarf', [0, 21.6, 3.8])
    .box([-1.1, 18.8, 3.5], [1.1, 21.7, 5.1], { back: null, rest: (u, v, w, h, side) => ink('gem', v === h - 1 ? 6 : (side === 'front' ? 4 : 3) + (u === 0 ? 1 : 0), 10) })
    .box([-0.6, 17.8, 3.8], [0.6, 18.8, 4.8], () => ink('gem', 6, 10));

  rig
    .bone('coat', 'body', [0, 24, 0])
    .box([-4.55, 11.2, -2.55], [4.55, 24.2, 2.6], { front: belly, rest: hair(41) })
    .card(2, 2.65, [-4.5, 8.8], [4.5, 11.8], fringe([2, 3, 1, 2, 1, 2, 3, 2, 1], 42))
    .card(2, -2.6, [-4.5, 8.8], [4.5, 11.8], fringe([3, 2, 3, 1, 3, 2, 3, 1, 2], 43));
  for (const [i, [x, y, w, l, back, side]] of [[-0.6, 17.6, 3, 6.5, -38, 4], [-3, 18.4, 2.4, 4.4, -34, 24], [2.6, 15, 2.6, 5, -46, -18], [-2.6, 13.6, 2.4, 4, -52, 16], [0.4, 12.4, 2, 3, -62, -4]].entries()) spike('coat_gem_' + i, 'coat', [x, y, -2.6], w, l, [back, 0, side]);
  for (const [n, s] of [['l', 1], ['r', -1]]) {
    const wide = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const across = (a, b, y0, y1, z0, z1) => { const [p, q] = wide(a, b); return [[p, y0, z0], [q, y1, z1]]; };
    rig.bone('coat_' + n, 'arm_' + n, [s * 5, 22, 0]).box(...across(3.5, 8.5, 14.2, 24.45, -2.5, 2.5), cuff(44 + s, 2, 1));
    rig.bone('mitten_' + n, 'arm_' + n, [s * 5, 22, 0]).box(...across(3.4, 8.6, 11.3, 14.8, -2.6, 2.6), hair(46 + s, 1));
    rig.bone('pants_' + n, 'leg_' + n, [s * 2, 12, 0]).box(...across(0.03, 4.3, 3, 12.2, -2.3, 2.3), hair(48 + s, 1));
    const boot = rig.bone('boot_' + n, 'leg_' + n, [s * 2, 12, 0]).box(...across(0.02, 4.45, 0, 4.2, -2.5, 2.5), cuff(50 + s, 1, 0)).box(...across(0.05, 4.4, 0, 2.1, 2.5, 4), hair(57 + s, 2)).box(...across(0.01, 4.6, 3.6, 4.9, -2.65, 2.65), (u, v) => ink('mask', 1 + (hash(u, v, 58) > 0.5 ? 1 : 0)));
    // Three claws on every hand and foot, as long as it takes to hold on to a branch.
    for (const c of [-1.5, 0, 1.5]) {
      const hand = rig.bone(`claw_${n}_${c + 1.5}`, 'mitten_' + n, [s * 7.4, 11.6, c], [0, 0, s * -12]);
      hand.box(...across(6.9, 7.8, 8.6, 11.8, c - 0.45, c + 0.45), horn);
      const x = 2.2 + c * 0.9;
      boot.box(...across(x - 0.45, x + 0.45, 0, 1, 4, 5.8), horn);
    }
  }

  // The baby holds on to the shoulder from behind and lays its cheek on it.
  rig.bone('baby', 'body', [5, 20, -4]).box([2.2, 17, -6], [6.8, 23.4, -2.7], hair(71, 3));
  rig.bone('baby_head', 'baby', [6.6, 25, -2.6], [4, 24, -10]).box([4.7, 24.4, -4], [9.7, 28.4, -0.5], { front: babyFace, rest: cropped(73) });
  rig.bone('baby_arm_l', 'baby', [6.2, 23, -3]).box([7.4, 22.9, -4], [8.9, 24.7, 2.4], hair(75, 3)).box([7.4, 20.6, 2.4], [8.9, 24.7, 3.4], hair(76, 3));
  rig.bone('baby_arm_r', 'baby', [3.4, 23, -3]).box([4.95, 23.6, -4], [6.4, 25, 2.6], hair(77, 3)).box([4.95, 20.9, 2.6], [6.4, 25, 3.6], hair(78, 3));
  return rig;
}

/* --------------------------------------------------------------- icons */

// Letters from dark to light: fur is k d s b l h, the pale parts are m c C, claws are y Y and crystals v V w W.
const ICONS = {
  hat: ['.....w....V.....', '....VwV..VwV....', '...kVvVkkvVvk...', '..klhlbllbhlbk..', '.klcCCCCCCCCcbk.', '.kbdkcCCCCckdbk.', '.kddkkcCCckkddk.', '.kbddccddccddbk.', '.kbmcCkCCkCcmbk.', '.kbbkkkkkkkkbsk.', '.klbk......kbsk.', '.kbbk......kbsk.', '.klbk......kssk.', '.kbbsk....kbsdk.', '..kbbsk..kbsdk..', '...kkkk..kkkk...'],
  scarf: ['................', '...kkkkkkkkkk...', '..khlhllhlhllk..', '.khllkkkkkkllbk.', '.klbk......kblk.', '.klblk....kblbk.', '.kblbblkklbbbsk.', '..kbblblblbbsk..', '..kskbsbbsbskk..', '...k.ksVVsk.k...', '......kwVk......', '.....kwWVvk.....', '.....kVwVvk.....', '......kVvk......', '.......kk.......', '................'],
  sweater: ['....w......w....', '...kVk....kVk...', '..kVwkkkkkkwVk..', '.kklllCccClllkk.', '.klblkCccCkllbk.', 'klblbkcVCckbllbk', 'klbblkCccCkblbbk', 'kbblbkccCckblbsk', 'kbbkbkCVcckbbksk', 'kbskbkccCckbsksk', 'kccklkCcccklskck', '.kk.kbcVCcsk.kk.', '....kblccbsk....', '....kbblbbsk....', '....kskbskdk....', '.....k.kk.k.....'],
  pants: ['................', '...kkkkkkkkkk...', '...kmcmVwmcmk...', '...klblbblbbk...', '...kblbbbbbsk...', '...kblbkkbbsk...', '...klbbkkblsk...', '...kblbkkbbsk...', '...kbbskkbbsk...', '...klbskkbsbk...', '...kbbskkblsk...', '...kblskkbbsk...', '...kbsskkbsdk...', '...ksdkkkksdk...', '....kk....kk....', '................'],
  boots: ['................', '..kkkkk..kkkkk..', '..kCcmk..kmcCk..', '..kccmk..kmcck..', '..klbsk..ksblk..', '..kblsk..kslbk..', '..kbbsk..ksbbk..', '..klbsk..ksblk..', '.kkbbsk..ksbbkk.', 'klblbsk..ksblblk', 'kbbbbsk..ksbbbbk', 'YkYkbsk..ksbkYkY', 'YyYydkk..kkdyYyY', '.k.kkk....kkk.k.', '................', '................'],
  mittens: ['................', '..kkkk....kkkk..', '..kcCk....kCck..', '..kblk....klbk..', '..kblkk..kklbk..', '..kbblk..klbbk..', '.kkbbbk..kbbbkk.', '.klkblk..klbklk.', '.kbbbbk..kbbbbk.', '.ksbbsk..ksbbsk.', '.kYkYYk..kYYkYk.', '.kYkYYk..kYYkYk.', '..ykyy....yyky..', '..k.kk....kk.k..', '................', '................'],
  ornament: ['................', '.....kkkkkk.....', '....klhllhlk....', '...klcCCCCclk...', '...kdkcCCckdk...', '...kddccccddk...', '...kbccddccbk...', '....kbccccbk....', '..kkkkkkkkkkkk..', '.klbblbblbbllbk.', '.kbkkbllbbkkkbk.', '.kYkkbbbbskkYyk.', '..k..kbsbsk..k..', '.....kskksk.....', '.....kYkkyk.....', '......k..k......'],
};
const LETTERS = { k: ['dark', 0], d: ['dark', 2], s: ['fur', 1], b: ['fur', 2], l: ['fur', 3], h: ['fur', 4], m: ['mask', 1], c: ['mask', 2], C: ['mask', 3], y: ['claw', 0], Y: ['claw', 1], v: ['gem', 1], V: ['gem', 3], w: ['gem', 5], W: ['gem', 7] };
/** The inventory pictures by hue and piece, as sixteen rows of `#rrggbb` or null. */
export const icons = (hue) =>
  Object.fromEntries(
    Object.entries(ICONS).map(([name, rows]) => {
      if (rows.length !== 16 || rows.some((row) => row.length !== 16)) throw Error('The icon of ' + name + ' is not 16 pixels wide and high');
      return [name, rows.flatMap((row) => [...row].map((c) => (c === '.' ? null : '#' + skins[hue][LETTERS[c][0]][LETTERS[c][1]].toString(16).padStart(6, '0'))))];
    }),
  );

export const rig = outfit();

/* -------------------------------------------------------------- output */

const LIMBS = { head: 'Head', body: 'Body', arm_l: 'LeftArm', arm_r: 'RightArm', leg_l: 'LeftLeg', leg_r: 'RightLeg' };
const SIZE = 256;
const art = (path, data) => writeFileSync(new URL(`../mod/assets/wardrobe/textures/${path}.png`, import.meta.url), data);
const atlas = Buffer.alloc(SIZE * SIZE * 4);
// The first pixel stays empty, for faces that nobody sees.
const shelf = { x: 1, y: 0, high: 1 };
const places = new Map();
/** Puts a picture on the atlas and returns its window. Equal pictures share a place. */
function window(w, h, colours) {
  const key = w + ' ' + colours.join();
  if (places.has(key)) return places.get(key);
  if (shelf.x + w > SIZE) Object.assign(shelf, { x: 0, y: shelf.y + shelf.high, high: 0 });
  const at = [shelf.x, shelf.y, w, h];
  shelf.x += w;
  shelf.high = Math.max(shelf.high, h);
  if (shelf.y + shelf.high > SIZE) throw Error('The atlas is full');
  colours.forEach((c, i) => c !== null && atlas.writeUInt32BE(c * 256 + 255, ((at[1] + ((i / w) | 0)) * SIZE + at[0] + (i % w)) * 4));
  places.set(key, at);
  return at;
}
/** Which picture of a box goes on its front, back, sides, top and bottom, and whether it is seen in a mirror there. */
const SEEN = [[4, 'front', 0, 0], [5, 'back', 1, 0], [3, 'right', 0, 0], [0, 'up', 0, 0], [1, 'down', 0, 1]];
function cuboid({ from, to, paint }, ramp) {
  const long = from.map((v, i) => clamp(Math.round(to[i] - v), 1, 16));
  let glow = 0;
  const windows = SEEN.map(([index, side, across, down]) => {
    const picture = paint[index];
    if (!picture) return [0, 0, 1, 1];
    const [w, h] = { up: [long[0], long[2]], down: [long[0], long[2]], right: [long[2], long[1]] }[side] ?? [long[0], long[1]];
    const inks = Array.from({ length: w * h }, (_, i) => {
      const [u, v] = [i % w, (i / w) | 0];
      return picture(across ? w - 1 - u : u, down ? h - 1 - v : v, w, h, side);
    });
    glow = Math.max(glow, ...inks.map((c) => c?.glow ?? 0));
    return window(w, h, inks.map((c) => (c ? ramp[c.ramp][clamp(c.step, 0, ramp[c.ramp].length - 1)] : null)));
  });
  return { glow, box: [from, to, 0, ...windows] };
}
const chain = (bone) => (bone ? [...chain(rig.bones[bone.parent]), bone.name] : []);
/** A piece in one colour as parts of the pattern. */
function parts(roots, ramp) {
  const bones = rig.bones.filter((b) => chain(b).some((name) => roots.includes(name)));
  return bones.flatMap((b) => {
    const cubes = b.cubes.map((cube) => cuboid(cube, ramp));
    const limb = chain(b).findLast((name) => name in LIMBS);
    const parent = bones.indexOf(rig.bones[b.parent]);
    const glow = Math.max(...cubes.map((c) => c.glow));
    // Buttons shine too little to light up the whole coat.
    const shines = cubes.every((c) => c.glow);
    return { bone: LIMBS[limb], ...(parent >= 0 && { parent }), pivot: b.pivot, rotation: b.turn, ...(b.name in SWAYS && { sway: SWAYS[b.name] }), ...(shines && { glow }), boxes: cubes.map((c) => c.box) };
  });
}
if (process.argv[1] === new URL(import.meta.url).pathname) {
  const pattern = {};
  Object.entries(skins).forEach(([hue, ramp], i) => {
    const pictures = icons(hue);
    for (const [slot, roots] of Object.entries(PIECES)) {
      if (i > 0 && !COLOURED.includes(slot)) continue;
      const name = `sloth_${slot}${i ? '_' + hue : ''}`;
      pattern[name] = parts(roots, ramp);
      art('item/' + name, texturePng([pictures[slot]]));
    }
  });
  art('entity/sloth', encodePng(SIZE, SIZE, atlas));
  writeFileSync(new URL('sloth.json', import.meta.url), JSON.stringify(pattern) + '\n');
  console.log(`sloth outfit: ${Object.keys(pattern).length} garments, ${shelf.y + shelf.high} rows of the atlas`);
}
