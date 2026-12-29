// The Brood Burrower: a mole cricket as long as a wolf, with two spades for arms. It lies in the wall with only its feelers
// out. If you see them in time, you go around.
import { Legs, Rig, ahead, flaps, limb, bulk, bump, clamp, down, hash, hatch, heart, ink, meat, mirror, shade, mix, over, plate, spine, stained, taut, wave } from './bug.mjs';

const rig = new Rig();
const PIVOT = [0, 7, 0];
rig
  .bone('core', null, PIVOT)
  .box([-6, 3, -4], [6, 11, 5], stained(41, 11, 5))
  .box([-5, 11, -3], [5, 13, 4], { down: null, rest: plate(42) });

const legs = new Legs({
  pivot: PIVOT,
  hips: { ml: [5, 5, -1], mr: [-5, 5, -1], hl: [4, 5, -9], hr: [-4, 5, -9] },
  feet: { ml: [10.5, 0, 1], mr: [-10.5, 0, 1], hl: [10, 0, -14], hr: [-10, 0, -14] },
  thigh: 6,
  shin: 8,
}).build(rig, { wide: 3, upper: limb(44, 2), parts: [[2, 9]] });

const face = (u, v, w, h, side, at) => {
  if (side !== 'front') return plate(45, 3.6)(u, v, w, h, side, at);
  const x = Math.min(u, w - 1 - u);
  if (v === 1 && x === 1) return ink('acid', 4.4, 15);
  if (v === 2 && x === 1) return ink('acid', 3.2, 15);
  if (v > 3 && x > 1) return ink('gum', v === 4 ? 0.6 : 0);
  return ink('bone', 3.7 + shade(45)(u, v, w, h, side, at) - ((v === 1 || v === 2) && x < 3 ? 1.2 : 0));
};
rig.bone('head', 'core', [0, 7, 5]).box([-4, 4, 5], [4, 10, 10], { back: null, rest: face });
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(1, 2);
  const tooth = spine(46, ahead(10, 13));
  rig.bone('jaw_' + name, 'head', [s * 2, 5, 9.5]).box([a, 4, 10], [b, 6, 13], { back: null, rest: s > 0 ? tooth : mirror(tooth, 1) });
  // Long feelers in two parts. They are all that shows while it waits.
  const [c, d] = span(2.5, 3.5);
  rig.bone('feeler_' + name, 'head', [s * 3, 9.5, 9]).box([c, 9, 8.5], [d, 18, 9.5], (u, v) => ink('skin', v % 3 === 2 ? 2.2 : 3.6));
  rig.bone('tip_' + name, 'feeler_' + name, [s * 3, 18, 9]).box([c + 0.2, 18, 8.7], [d - 0.2, 26, 9.3], (u, v) => (v < 2 ? ink('acid', 3.4, 9) : ink('skin', v % 3 === 2 ? 2 : 3.2)));
  // An arm, and a spade with four claws. The edge is worn white from digging.
  const [e, f] = span(5, 9);
  rig.bone('arm_' + name, 'core', [s * 5.5, 7, 3]).box([e, 4.5, 1], [f, 9.5, 7], limb(47, 2.4));
  const spade = rig.bone('spade_' + name, 'arm_' + name, [s * 8, 7, 6]);
  const [g, i] = span(6, 9);
  spade.box([g, 2, 5], [i, 12, 13], { rest: (u, v, w, h, side, [x, y, z]) => ink('bone', 1.8 + (z - 5) * 0.38 + shade(48, 0.6)(u, v, w, h, side, [x, y, z])) });
  const [j, k] = span(6.5, 8.5);
  for (const [n, y] of [10, 7.3, 4.6, 2].entries()) spade.box([j, y, 13], [k, y + 1.9, 17 - n * 0.7], { back: null, rest: spine(49 + n, ahead(13, 16.5)) });
}
rig
  .bone('belly', 'core', [0, 7, -4])
  .box([-5, 3, -12], [5, 10, -4], { front: null, rest: taut(53, 3.6) })
  .box([-5.6, 6, -11], [5.6, 11, -6], { down: null, rest: flaps(54) });
const rump = rig
  .bone('rump', 'belly', [0, 6, -12])
  .box([-4, 3, -19], [4, 9, -12], { front: null, rest: taut(55, 3.6) })
  .box([-4.6, 5, -17], [4.6, 10, -13], { down: null, rest: flaps(56) });
for (const x of [-3, 2]) rump.box([x, 5, -25], [x + 1, 6, -19], { front: null, rest: spine(57, ahead(-19, -25)) });

const pose = ({ y = 0, z = 0, pitch = 0, yaw = 0, roll = 0, step = {}, nod = 0, look = 0, jaws = 0, up = [0, 0], out = [0, 0], cut = [0, 0], feel = [0, 0], tips = [0, 0], bend = 0, sag = 0, fat = 0, tuck = 0 }) => {
  const [move, turn] = [[0, y, z], [pitch, yaw, roll]];
  const all = { core: turn, ...legs.pose(move, turn, step), head: [nod - pitch * 0.5, look, 0], jaw_l: [0, -20 * jaws, 0], jaw_r: [0, 20 * jaws, 0], belly: [sag, bend, 0], rump: [sag, bend, 0] };
  [['l', 1], ['r', -1]].forEach(([n, s], i) => {
    all['arm_' + n] = [-up[i], s * out[i], 0];
    all['spade_' + n] = [-cut[i], s * (14 + out[i] * 0.4), s * -12];
    all['feeler_' + n] = [32 + feel[i], s * 24, 0];
    all['tip_' + n] = [22 + tips[i], 0, 0];
  });
  // Buried, the legs lie along the body.
  for (const n of Object.keys(legs.hips)) all['thigh_' + n] = all['thigh_' + n].map((a, i) => mix(a, i === 1 ? 180 : 0, tuck));
  return { move: { core: move }, turn: all, size: { belly: [1 + fat, 1 + fat, 1] } };
};

const LATE = { ml: 0, hr: 0.05, mr: 0.5, hl: 0.55 };
/** Upright in its hole, with nothing but the feelers above the ground. */
const DEEP = { y: -21, pitch: -78, tuck: 1 };
/** The spades lie against the belly while it waits. */
const FOLDED = -78;
// Both beats fit into the 3.2 seconds of a loop.
const twitch = (t) => [16 * wave(t, 1.6) + 9 * wave(t, 0.4), 16 * wave(t, 1.6, 0.4) + 9 * wave(t, 3.2 / 6)];
hatch('brood_burrower', rig, {
  idle: [3.2, true, (t) => pose({ y: 0.3 * wave(t, 1.6), fat: 0.05 * heart(t), look: 12 * wave(t, 3.2), feel: twitch(t).map((v) => v * 0.6), tips: twitch(t + 0.2), up: [6 * bump(t, 0.5, 1), 6 * bump(t, 1.9, 2.4)], jaws: bump(t, 1, 1.3) })],
  lurk: [3.2, true, (t) => pose({ ...DEEP, up: [FOLDED, FOLDED], feel: [18 + twitch(t)[0], 18 + twitch(t)[1]], tips: twitch(t + 0.3) })],
  // Out of the ground with both spades first. It lands at 0.55 seconds.
  burst: [0.8, false, (t) => {
    const go = over(t, 0, 0.26);
    const land = over(t, 0.3, 0.55);
    return pose({ y: mix(mix(DEEP.y, 15, go), 0, land), pitch: mix(mix(DEEP.pitch, -58, go), 0, land), tuck: 1 - over(t, 0.12, 0.4), up: Array(2).fill(mix(FOLDED, 70, go) - 70 * land), out: [26 * bump(t, 0.05, 0.6), 26 * bump(t, 0.05, 0.6)], jaws: go - 0.8 * land, sag: 14 * go - 14 * land - 6 * bump(t, 0.5, 0.75), feel: [-30 * go + 30 * land, -30 * go + 30 * land] });
  }],
  walk: [0.6, true, (t) => pose({ y: 0.4 * Math.abs(wave(t, 0.6)), yaw: 4 * wave(t, 0.6), bend: -8 * wave(t, 0.6, 0.15), step: legs.gait(t, 0.6, 8, 2.5, LATE), up: [18 * Math.max(0, wave(t, 0.6)), 18 * Math.max(0, wave(t, 0.6, 0.5))], out: [10 * wave(t, 0.6, 0.25), 10 * wave(t, 0.6, 0.75)], feel: [6 * wave(t, 0.3), 6 * wave(t, 0.3, 0.4)] })],
  // One spade after the other. The blows land at 0.35 and 0.65 seconds.
  slash: [1, false, (t) => {
    const blow = (at) => over(t, at - 0.3, at - 0.08) - over(t, at - 0.08, at + 0.04);
    const after = (at) => over(t, at - 0.08, at + 0.04) - over(t, at + 0.1, at + 0.32);
    const [a, b] = [0.35, 0.65].map((at) => [blow(at), after(at)]);
    return pose({ pitch: -10 * a[0] - 4 * b[0] + 5 * a[1] + 6 * b[1], z: 2 * a[1] + 3 * b[1], yaw: 12 * (a[1] - b[1]) - 8 * (a[0] - b[0]), up: [64 * a[0] - 16 * a[1], 64 * b[0] - 16 * b[1]], out: [30 * a[0] - 34 * a[1], 30 * b[0] - 34 * b[1]], jaws: 0.8 * bump(t, 0, 0.9) });
  }],
  // Down again: it shovels itself under in a second and a half.
  dig: [1.5, false, (t) => {
    const go = over(t, 0.2, 1.4);
    return pose({ y: -26 * go, pitch: 58 * over(t, 0, 0.5), tuck: over(t, 0.5, 1.1), up: [34 * wave(t, 0.3), 34 * wave(t, 0.3, 0.5)], out: [20 * wave(t, 0.3, 0.25), 20 * wave(t, 0.3, 0.75)], sag: -12 * over(t, 0.2, 0.6), feel: [-50 * over(t, 0, 0.3), -50 * over(t, 0, 0.3)] });
  }],
  // It falls on its back and the spades close.
  die: [1, false, (t) => {
    const over180 = over(t, 0.1, 0.55);
    return pose({ y: 7 * bump(t, 0.05, 0.55) - 0.5 * over180, roll: 172 * over180, tuck: 0.7 * over180, up: [-50 * over(t, 0.5, 0.9), -40 * over(t, 0.55, 0.95)], out: [-20 * over(t, 0.5, 0.9), -20 * over(t, 0.5, 0.9)], sag: -10 * over(t, 0.5, 0.8), jaws: bump(t, 0.1, 0.8), feel: Array(2).fill(46 * over180), tips: Array(2).fill(-20 * over180) });
  }],
}, { pace: 1.7 });
