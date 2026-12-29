// The Brood Larva: a fat grub with a hard head. The acid that it has eaten shows through its back. It creeps like a
// caterpillar, jumps at your legs, and it is what comes out of an egg, or of you.
import { Rig, bump, hatch, hash, heart, ink, mirror, mix, over, spine, taut, wave, ahead, plate } from './bug.mjs';

/** The skin of a segment, with the gut shining through in the middle of the back. */
const grub = (seed, middle = 4) => (u, v, w, h, side, at) => {
  const off = Math.abs(at[0]);
  if (side === 'up' && off < 1) return ink('acid', 1.7 + hash(Math.floor(at[0]), Math.floor(at[2]), 7), 7);
  const skin = taut(seed, side === 'up' && off < 2 ? middle - 0.7 : middle);
  return skin(u, v, w, h, side, at);
};
const skull = (u, v, w, h, side, at) => {
  if (side !== 'front') return plate(3, 3.6)(u, v, w, h, side, at);
  // One small eye on each side, and a dark mouth.
  const x = Math.min(u, w - 1 - u);
  if (v === 1 && x === 0) return ink('acid', 4.2, 15);
  if (v === h - 1 && x > 0) return ink('gum', 0);
  return ink('bone', (v === 0 ? 4.4 : 3.6) - (v === 1 && x === 1 ? 1.4 : 0) - (v === h - 1 ? 0.8 : 0));
};
const JAW = 2;

const rig = new Rig();
const peg = (bone, x, z) => bone.box([x - 0.5, 0, z - 0.5], [x + 0.5, 1.2, z + 0.5], { up: null, rest: (u, v) => ink('bone', 2 + v) });
const mid = rig.bone('core', null, [0, 2, 0]).box([-3.5, 0.8, -2], [3.5, 6.2, 2], grub(11));
const neck = rig.bone('neck', 'core', [0, 2.5, 2]).box([-3, 0.6, 2], [3, 5.4, 5], { back: null, rest: grub(12) });
for (const x of [-2, 2]) (peg(mid, x, 0), peg(neck, x, 3.2));
const head = rig.bone('head', 'neck', [0, 2.5, 5]).box([-2.5, 0.8, 5], [2.5, 4.8, 8], { back: null, rest: skull }).box([-1.5, 4.8, 5], [1.5, 5.4, 7], { down: null, rest: plate(4, 4) });
peg(head, 0, 5.6);
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const tooth = spine(5, ahead(8, 8 + JAW));
  const [a, b] = s > 0 ? [1, 2] : [-2, -1];
  rig.bone('jaw_' + name, 'head', [s * 2, 1.5, 7.6]).box([a, 1, 8], [b, 2, 8 + JAW], { back: null, rest: s > 0 ? tooth : mirror(tooth, 1) });
}
rig.bone('hip', 'core', [0, 2.5, -2]).box([-3, 0.6, -5.5], [3, 5.4, -2], { front: null, rest: grub(13) });
rig.bone('rump', 'hip', [0, 2, -5.5]).box([-2, 0.4, -8.5], [2, 3.8, -5.5], { front: null, rest: grub(14, 3) }).box([-0.5, 2.4, -10], [0.5, 3.4, -8.5], spine(8, ahead(-8.5, -10)));

/** `hump` lifts the middle and pulls both ends in, `bend` curves the grub sideways, `rear` lifts its front. */
const pose = ({ hump = 0, bend = 0, rear = 0, jaws = 0, y = 0, z = 0, roll = 0, nod = 0, look = 0, fat = 0, curl = 0 }) => ({
  move: { core: [0, y + hump * 2.4, z], neck: [0, 0, -hump * 0.8], hip: [0, 0, hump * 1.2] },
  turn: {
    core: [-rear * 0.4, bend * 0.3, roll],
    neck: [hump * 26 - rear * 0.5 + curl * 50, bend, 0],
    head: [hump * 8 - rear * 0.3 + nod + curl * 45, bend * 0.8 + look, 0],
    jaw_l: [0, 24 * jaws, 0],
    jaw_r: [0, -24 * jaws, 0],
    hip: [-hump * 30 + rear * 0.4 - curl * 55, -bend, 0],
    rump: [hump * 10 - curl * 50, -bend * 1.2, 0],
  },
  size: { core: [1 + fat, 1 + fat, 1], neck: [1 + fat * 0.6, 1 + fat * 0.6, 1], hip: [1 + fat * 0.8, 1 + fat * 0.8, 1] },
});

const CLIPS = {
  // It tastes the air and gulps with the beat of the nest.
  idle: [3.2, true, (t) => pose({ fat: 0.05 * heart(t), look: 14 * (over(t, 0.6, 0.9) - over(t, 1.5, 1.8)) - 12 * (over(t, 2.1, 2.3) - over(t, 2.8, 3.1)), rear: 10 * bump(t, 0.5, 2), jaws: bump(t, 1, 1.2) + bump(t, 1.2, 1.4) + 0.5 * bump(t, 2.4, 2.7) })],
  walk: [0.6, true, (t) => pose({ hump: 0.5 + 0.5 * wave(t, 0.6), bend: 7 * wave(t, 0.6, 0.2), nod: 4 * wave(t, 0.6, 0.3), jaws: 0.4 })],
  // A spring that is pressed together and let go. It bites at 0.45 seconds.
  leap: [0.9, false, (t) => {
    const press = over(t, 0, 0.22) - over(t, 0.26, 0.34);
    const fly = over(t, 0.28, 0.42) - over(t, 0.55, 0.85);
    return pose({ hump: press * 1.2, rear: 34 * fly, y: 3.5 * bump(t, 0.28, 0.7), z: -1.5 * press + 3 * fly, jaws: 1.6 * over(t, 0.24, 0.36) - 1.9 * over(t, 0.42, 0.48) + 0.3 * over(t, 0.6, 0.9) });
  }],
  // Out of an egg: it pushes up, shakes itself and drops on its feet.
  hatch: [1.2, false, (t) => {
    const up = over(t, 0, 0.5);
    return pose({ y: mix(-7, 5, up) - 5 * over(t, 0.75, 0.95), rear: 62 * up - 62 * over(t, 0.7, 0.95), roll: 10 * wave(t, 0.16) * bump(t, 0.35, 0.8), jaws: bump(t, 0.4, 0.9) * 1.4, hump: 0.6 * bump(t, 0.9, 1.15) });
  }],
  // It rolls up like a grub under a stone and turns over.
  die: [1, false, (t) => pose({ curl: over(t, 0, 0.45) * 0.8, roll: 100 * over(t, 0.25, 0.7), y: 4 * bump(t, 0.05, 0.75) + 1.8 * over(t, 0.4, 0.7), jaws: over(t, 0.1, 0.3) })],
};
hatch('brood_larva', rig, CLIPS, { pace: 1.3 });

// One that was raised on royal jelly: rosy, with honey instead of acid in its gut.
hatch('brood_pet', rig, {
  ...CLIPS,
  // It takes a stone, crushes it with its whole body and swallows.
  chew: [1.2, false, (t) => {
    const bite = bump(t, 0.05, 0.35) + bump(t, 0.35, 0.6) + bump(t, 0.6, 0.85);
    return pose({ nod: 16 * bump(t, 0, 0.3) - 14 * bump(t, 0.85, 1.15), jaws: 1.5 * bite, fat: 0.1 * bump(t, 0.7, 1.2), hump: 0.5 * bump(t, 0.8, 1.15) });
  }],
  // It swells and spits out what it can't digest.
  spit: [1, false, (t) => {
    const swell = over(t, 0, 0.5) - over(t, 0.52, 0.64);
    return pose({ fat: 0.22 * swell, rear: 26 * swell, z: -1.2 * swell + 1.6 * bump(t, 0.52, 0.8), jaws: 1.9 * bump(t, 0.48, 0.8), nod: 18 * bump(t, 0.5, 0.85) });
  }],
}, {
  pace: 1.3,
  skins: { default: { skin: '6d4152 a0606f c98c8c e6b7a8 f5d7c4 fdeee0', acid: '7a3d10 a8641c d58d28 f0b83c fbdc7a fff4c4' } },
  source: 'mods/deepwild/design/brood-warrens/larva.mjs',
});
