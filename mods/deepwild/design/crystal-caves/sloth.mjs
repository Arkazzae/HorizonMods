// Crystal Sloth: hangs under the hanging trees and eats their crystals, which then grow on its back in the same colour.
// The model hangs from y = 0, with the head towards +z. Its back is at the bottom, so the crystals point down like the
// drops of a crown and hide it.
import { Rig, clamp, clip, hash, ink, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { babyFace, cropped, face, fringe, hair, horn, muzzle, pale, skins } from './fur.mjs';

const mod = new URL('../../mod/', import.meta.url);
/** Height of its collision box in blocks. It hangs from the top of it. */
const HIGH = 1.3;

/* ------------------------------------------------------------- pictures */

/** The back carries dust of the crystals it has eaten. */
const dusty = (seed) => {
  const coat = hair(seed);
  return (u, v, w, h, side) => {
    const n = hash(u * 3 + 1, v * 5 + 2, seed + 40);
    const low = side === 'down' || (side !== 'up' && v > h - 4);
    return low && n > 0.84 ? ink('gem', n > 0.94 ? 5 : 3, 6) : coat(u, v, w, h, side);
  };
};
/** A crystal is lit on one side and dark on the other. It brightens towards the tip, which hangs down. */
const gem = (tip) => (u, v, w, h, side) => {
  const tone = { front: 4, right: 4, left: 3, back: 4, up: 2, down: 6 }[side];
  return ink('gem', side === 'down' ? 6 : tone + (u === 0 && w > 1 ? 1 : 0) + (tip ? 1 : 0) + (tip && v > h * 0.6 ? 1 : 0), 11);
};

/* --------------------------------------------------------------- bones */

// x, z, width, length, and how it leans along the body and to the side.
const GEMS = [
  [0, 1, 4, 9, 3, 3],
  [-3, 4, 3, 6, 16, -20],
  [3, 3.5, 3, 5, 12, 22],
  [2.5, -3, 3, 7, -14, 16],
  [-2.5, -2, 3, 5, -8, -20],
  [0, -6, 3, 5, -28, 2],
];
export const GEM_BONES = GEMS.map((_, i) => 'gem_' + i);
const LIMBS = [['arm_l', 1, 5], ['arm_r', -1, 5], ['leg_l', 1, -6], ['leg_r', -1, -6]];

function sloth() {
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  rig
    .bone('body', 'root', [0, -14, 0])
    .box([-5, -19, -7], [5, -11, 7], dusty(3))
    .box([-4, -18, -10], [4, -12, -7], { front: null, rest: dusty(5) });
  // The hair hangs past the back.
  const long = [3, 2, 4, 3, 1, 3, 2, 4, 2, 3, 1, 2, 4, 2];
  rig.bone('hair', 'body', [0, -19, 0])
    .card(0, 5.1, [-22, -7], [-18, 7], fringe(long, 1))
    .card(0, -5.1, [-22, -7], [-18, 7], fringe([...long].reverse(), 2))
    .card(2, -10.1, [-4, -20], [4, -17], fringe([2, 3, 1, 3, 2, 2, 3, 1], 3))
    .card(2, 7.1, [-5, -21], [5, -18], fringe([1, 3, 2, 1, 2, 3, 1, 2, 3, 1], 4));
  GEMS.forEach(([x, z, w, l, lean, side], i) => {
    const r = w / 2;
    const s = w === 4 ? 1 : 0.5 + (w > 3 ? 0.5 : 0);
    rig
      .bone(GEM_BONES[i], 'body', [x, -18.5, z], [lean, 0, side])
      .box([x - r, -18.5 - l, z - r], [x + r, -18.5, z + r], { up: null, rest: gem(false) })
      .box([x - s, -20.5 - l, z - s], [x + s, -18.5 - l, z + s], { up: null, rest: gem(true) });
  });
  // The head is upright for whoever looks at it, although the rest hangs. It can turn all the way over.
  rig
    .bone('head', 'body', [0, -14.5, 7])
    .box([-4, -18, 6], [4, -11, 12], { front: face, rest: cropped(11) })
    .box([-3, -11, 7], [3, -10, 11], { down: null, rest: hair(12, 3) })
    .box([-2, -17, 12], [2, -14, 13.5], { front: muzzle, back: null, rest: pale(1) });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const [a, b] = s > 0 ? [2, 3] : [-3, -2];
    rig.bone('eye_' + name, 'head', [s * 2.5, -13, 12]).box([a, -14, 12], [b, -13, 12.08], { front: () => ink('eye', 0), rest: null });
    rig.bone('glint_' + name, 'eye_' + name, [s * 2.5, -13, 12]).box([a + 0.5, -13.5, 12], [b, -13, 12.12], { front: () => ink('eye', 1), rest: null });
    rig.bone('lid_' + name, 'head', [s * 2.5, -14, 12]).box([a, -14, 12], [b, -13.6, 12.1], { front: () => ink('mask', 1), rest: null });
  }
  for (const [name, s, z] of LIMBS) {
    const x = s * 4;
    const front = name.startsWith('arm');
    rig.bone(name, 'body', [x, -12, z]).box([x - 1.5, -13, z - 1.5], [x + 1.5, -6, z + 1.5], hair(front ? 21 : 23));
    rig.bone(name + '_low', name, [x, -6.5, z]).box([x - 1.4, -7, z - 1.4], [x + 1.4, 0, z + 1.4], hair(front ? 25 : 27, 3));
    const claws = rig.bone(name + '_claws', name + '_low', [x, -0.5, z]);
    // Three claws go up the side of a thin branch and close over it.
    const [p, q] = s > 0 ? [x - 2.4, x - 0.4] : [x + 0.4, x + 2.4];
    for (const c of [-1, 0, 1]) claws.box([x - 0.4, -1, z + c - 0.35], [x + 0.4, 4.5, z + c + 0.35], horn).box([p, 3.8, z + c - 0.35], [q, 4.5, z + c + 0.35], horn);
  }
  // A bite of crystal in the left hand.
  rig.bone('snack', 'arm_l_low', [4, -0.5, 5]).box([3, -0.5, 4], [5, 4, 6], gem(true));
  // The baby lies on its mother's belly and holds on.
  rig.bone('baby', 'body', [0, -11, -1]).box([-2.5, -11, -5], [2.5, -7.5, 1], hair(31, 3));
  rig
    .bone('baby_head', 'baby', [0, -9, 1])
    .box([-2.5, -11, 1], [2.5, -7, 4.5], { front: babyFace, rest: cropped(33) });
  for (const s of [1, -1]) {
    const [a, b] = s > 0 ? [2.5, 4] : [-4, -2.5];
    rig.bone('baby_arm_' + (s > 0 ? 'l' : 'r'), 'baby', [s * 2.5, -9, 0], [0, 0, s * 8]).box([a, -12, -0.5], [b, -8.5, 1], hair(35, 3)).box([a, -12, -4.5], [b, -9, -3], hair(36, 3));
  }
  return rig;
}

/* --------------------------------------------------------------- clips */

const STEP = 0.1;
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
const over = (t, from, to) => smooth((t - from) / (to - from));
const hold = (t, a, b, c, d) => over(t, a, b) - over(t, c, d);
const blink = (t, ...at) => (at.some((a) => t >= a && t < a + 0.3) ? 1 : 0);

/** `limbs` has `[swing, bend, out]` for each limb: forwards, folded at the elbow, and to the side. */
function posed({ sway = 0, breath = 0, limbs = {}, nod = 0, look = 0, over: turned = 0, chew = 0, shut = 0, gems = 1, snack = 0, shake = 0, sink = 0, crib = 0 }) {
  const turn = { root: [0, 0, sway], body: [0, 0, shake], head: [nod, look, turned], hair: [0, 0, -sway * 1.5 - shake], baby_head: [crib * 6, crib * 14, 0] };
  const size = { body: [1 + breath * 0.02, 1 + breath * 0.03, 1], snack: [snack, snack, snack] };
  LIMBS.forEach(([name, s, z]) => {
    const [swing, bend, out] = limbs[name] ?? [0, 0, 0];
    // The claws meet over the branch, a little ahead of the arms and behind the legs.
    turn[name] = [swing + (z > 0 ? 5 : -7), 0, (out - 7) * -s];
    turn[name + '_low'] = [bend, 0, 0];
  });
  GEM_BONES.forEach((name, i) => { const g = typeof gems === 'function' ? gems(i) : gems; size[name] = [g, g, g]; });
  for (const s of ['l', 'r']) {
    size['eye_' + s] = [1, shut > 0.5 ? 0 : 1, 1];
    size['lid_' + s] = [1, shut > 0.5 ? 1 : 0, 1];
  }
  return { turn, size, move: { root: [0, -sink, 0], head: [0, chew, 0] } };
}
const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
/** One limb of the climb: it holds on for three quarters of the time and then reaches ahead. */
const reach = (f) => {
  const p = ((f % 1) + 1) % 1;
  if (p < 0.75) return [18 - (36 * p) / 0.75, 0, 0];
  const s = (p - 0.75) / 0.25;
  const up = Math.sin(s * Math.PI);
  return [-18 + 36 * smooth(s) + up * 4, up * 46, up * 10];
};
const CLIPS = {
  // Nothing happens, slowly. Once in a while it turns its head over.
  idle: film(10, true, (t) => ({
    sway: wave(t, 5) * 2.2,
    breath: wave(t, 2.5),
    look: 22 * hold(t, 0.6, 1.8, 2.8, 3.8),
    over: 180 * hold(t, 4.6, 6.2, 7.6, 9.2),
    shut: blink(t, 1.9, 4.3, 6.8, 9.5),
    crib: wave(t, 5, 0.3),
  })),
  climb: film(2.4, true, (t) => ({
    limbs: { arm_l: reach(t / 2.4), leg_r: reach(t / 2.4 + 0.25), arm_r: reach(t / 2.4 + 0.5), leg_l: reach(t / 2.4 + 0.75) },
    sway: wave(t, 2.4) * 3,
    breath: wave(t, 1.2),
    nod: -4 + wave(t, 1.2) * 2,
    crib: wave(t, 2.4),
  })),
  // It takes a crystal down with the left arm and chews it for a long time.
  eat: film(6, true, (t) => {
    const down = hold(t, 0.3, 1.5, 4.8, 5.8);
    const bite = t > 1.6 && t < 4.8 ? wave(t, 0.8) : 0;
    return {
      limbs: { arm_l: [80 * down, 68 * down, -14 * down] },
      snack: over(t, 0.2, 0.4) * (1 - 0.5 * over(t, 2.4, 2.6) - 0.5 * over(t, 3.8, 4)),
      look: 12 * down,
      nod: 6 * down + bite * 4,
      chew: bite * 0.3,
      sway: -4 * down,
      breath: wave(t, 3),
      shut: t > 2.7 && t < 3.7 ? 1 : blink(t, 0.6, 5.2),
    };
  }),
  // Brushed: it closes its eyes, shivers and lets the crystals go one by one.
  brush: film(3.2, false, (t) => {
    const joy = hold(t, 0.1, 0.5, 2.7, 3.2);
    return { shut: t > 0.2 && t < 2.9 ? 1 : 0, nod: -14 * joy, over: 14 * joy, shake: wave(t, 0.4) * 3 * joy, breath: joy, gems: (i) => 1 - over(t, 0.7 + i * 0.28, 0.85 + i * 0.28), sway: 3 * joy };
  }),
  // Another colour is on its way, so the old crystals go.
  shed: film(0.8, false, (t) => ({ gems: (i) => 1 - over(t, i * 0.05, 0.4 + i * 0.05), shake: wave(t, 0.4) * 2 * hold(t, 0, 0.2, 0.5, 0.8) })),
  grow: film(3, false, (t) => ({ breath: wave(t, 3), sway: wave(t, 3) * 2, gems: (i) => over(t, i * 0.25, 1.3 + i * 0.25) + 0.12 * hold(t, 1 + i * 0.25, 1.3 + i * 0.25, 1.3 + i * 0.25, 1.6 + i * 0.25), look: 20 * hold(t, 0.3, 1, 2, 2.8) })),
  // It sees you, thinks about it, and waves.
  wave: film(6, false, (t) => {
    const arm = hold(t, 1.4, 2.6, 5, 6);
    return { limbs: { arm_l: [38 * arm, 30 * arm + wave(t, 1.1) * 22 * hold(t, 2.4, 2.7, 4.6, 5), 84 * arm] }, look: 18 * hold(t, 0.2, 1.2, 5, 6), over: -16 * hold(t, 0.6, 1.4, 5, 6), sway: -5 * arm, shut: blink(t, 1.2, 3.6), breath: wave(t, 3) };
  }),
};

const rig = sloth();
save({
  id: 'crystal_sloth',
  rig,
  skins,
  clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])),
  options: { baby: rig.bones.map((b) => b.name).filter((name) => name.startsWith('baby')), gems: GEM_BONES },
  lift: HIGH,
  code: new URL('src/models/', mod),
  assets: new URL('assets/deepwild/', mod),
  source: 'design/crystal-caves/sloth.mjs',
});
spawnEgg('crystal_sloth', ['#382c2b', '#9a8670', '#fbefd4', '#c56bd6']);
