// The Brood Spitter: four thin legs under a gland that it carries over its head, like a bombardier beetle that learned from
// a scorpion. Before it spits, the gland swells, so you can see it coming.
import { Legs, Rig, bulk, flaps, limb, bump, clamp, down, flat, gland, hash, hatch, heart, ink, meat, mix, over, plate, spine, stained, taut, wave, ahead } from './bug.mjs';

const rig = new Rig();
const PIVOT = [0, 10, 0];
rig
  .bone('core', null, PIVOT)
  .box([-4, 7, -4], [4, 12, 5], meat(21))
  .box([-5, 11, -4], [5, 13, 4], { down: plate(22, 2.4), rest: plate(22) });

const legs = new Legs({
  pivot: PIVOT,
  hips: { fl: [4, 9, 3], fr: [-4, 9, 3], hl: [4, 9, -2], hr: [-4, 9, -2] },
  feet: { fl: [11, 0, 10], fr: [-11, 0, 10], hl: [11, 0, -9], hr: [-11, 0, -9] },
  thigh: 8,
  shin: 14,
}).build(rig, { wide: 2, upper: limb(24, 2), parts: [[2, 15]] });

// A small face with big round eyes, and palps that never stop.
const eye = (u, v, w, h, side) => ink('acid', side === 'up' ? 4.3 : [4.4, 3.6, 2.6][v] ?? 3, 15);
rig.bone('head', 'core', [0, 9.5, 5]).box([-3, 7, 5], [3, 12, 9], { back: null, rest: stained(25, 12, 6) }).box([-2, 11, 5], [2, 13, 8], { down: null, rest: plate(26, 4) });
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(2, 4);
  rig.bone('eye_' + name, 'head', [s * 3, 10, 8]).box([a, 8.5, 6.5], [b, 11.5, 9.5], eye);
  const [c, d] = span(0.5, 1.5);
  rig.bone('palp_' + name, 'head', [s, 8, 9]).box([c, 5, 8.6], [d, 8, 9.6], spine(27, down(8, 5)));
}

// The gland grows out of the back end, bends up and hangs over the head.
rig.bone('stalk', 'core', [0, 10, -4]).box([-3, 8, -9], [3, 13, -4], { front: null, rest: taut(28, 3) });
const stem = rig.bone('stem', 'stalk', [0, 11, -8]);
stem.box([-3.5, 10, -13], [3.5, 17, -7], taut(29, 4));
const sac = rig.bone('sac', 'stem', [0, 17, -10]);
bulk(sac, [-6, 15, -15], [6, 25, -4], gland(30));
sac
  // A cap of shell over the back of it.
  .box([-6.6, 17, -16], [6.6, 26, -11], { down: null, rest: flaps(32) });
// The nozzle.
rig
  .bone('nozzle', 'sac', [0, 21, -4])
  .box([-3.5, 17.5, -4], [3.5, 23.5, -2.5], { back: null, rest: taut(34, 3) })
  .box([-2, 18.5, -2.5], [2, 22.5, 0.5], { back: null, front: (u, v, w, h) => (u % (w - 1) && v % (h - 1) ? ink('gum', v === 1 ? 0 : 0.6) : ink('skin', 2)), rest: taut(35, 3) });
// What drips from it between two shots.
rig.bone('drop', 'nozzle', [0, 19.4, 1.5]).box([-0.5, 17.4, 1], [0.5, 19.4, 2], flat('acid', 4, 15));

const pose = ({ y = 0, z = 0, pitch = 0, yaw = 0, roll = 0, step = {}, spread = 1, nod = 0, look = 0, tail = 0, sway = 0, fill = 0, aim = 0, squeeze = 0, drip = 0, palps = 0 }) => {
  const [move, turn] = [[0, y, z], [pitch, yaw, roll]];
  const fat = 1 + fill * 0.22 - squeeze * 0.2;
  return {
    move: { core: move, drop: [0, -drip * 3, 0] },
    turn: {
      core: turn, ...legs.pose(move, turn, step, spread),
      head: [nod - pitch * 0.6, look, 0], palp_l: [palps * 26, 0, 8], palp_r: [-palps * 26, 0, -8],
      stalk: [-tail * 0.4, sway * 0.5, 0], stem: [-tail * 0.5, sway, 0], sac: [aim, sway, 0], nozzle: [aim * 0.4, 0, 0],
    },
    size: { sac: [fat, fat, 1 + fill * 0.12 - squeeze * 0.1], nozzle: [1 / fat, 1 / fat, 1 + squeeze * 0.35], drop: [clamp(drip * 3, 0.02), clamp(drip * 2, 0.02), clamp(drip * 3, 0.02)] },
  };
};

const LATE = { fl: 0, hr: 0.06, fr: 0.5, hl: 0.56 };
hatch('brood_spitter', rig, {
  idle: [3.2, true, (t) => pose({ y: 0.4 * wave(t, 3.2), fill: 0.25 * heart(t), look: 18 * (over(t, 0.7, 0.9) - over(t, 1.6, 1.9)) - 14 * (over(t, 2.2, 2.4) - over(t, 2.8, 3.1)), palps: wave(t, 0.4), sway: 3 * wave(t, 3.2, 0.2), drip: t < 2.4 ? 0 : over(t, 2.4, 2.9) - over(t, 3.1, 3.2) })],
  walk: [0.8, true, (t) => pose({ y: 0.5 * Math.abs(wave(t, 0.8)), roll: 2.5 * wave(t, 0.8, 0.1), step: legs.gait(t, 0.8, 9, 3.5, LATE), sway: -5 * wave(t, 0.8, 0.2), palps: wave(t, 0.4), fill: 0.1, tail: 4 * wave(t, 0.4) })],
  // It plants its feet, fills the gland for most of a second and squeezes. The shot leaves at 0.9 seconds.
  spit: [1.5, false, (t) => {
    const fill = over(t, 0.05, 0.8) - over(t, 0.86, 0.94);
    const shot = over(t, 0.86, 0.94) - over(t, 1, 1.45);
    const shake = fill > 0.7 ? wave(t, 0.1) : 0;
    return pose({ y: -1.5 * fill - 2.5 * shot, z: -1.5 * fill - 2 * shot, pitch: -8 * fill + 7 * shot, spread: 1 + 0.12 * fill, fill, squeeze: shot, aim: -14 * fill + 3 * shot, tail: 12 * fill - 5 * shot, sway: shake * 2.5, nod: 8 * shot });
  }],
  // Somebody came too close: it hops back.
  dodge: [0.6, false, (t) => pose({ y: 5 * bump(t, 0.05, 0.5) - 1.5 * bump(t, 0, 0.12), z: 0, pitch: -10 * bump(t, 0.05, 0.45), step: Object.fromEntries(Object.keys(LATE).map((k) => [k, [0, 5 * bump(t, 0.08, 0.5), 3 * bump(t, 0.1, 0.5)]])), tail: 14 * bump(t, 0, 0.5) })],
  // The gland bursts first and the legs fold.
  die: [1, false, (t) => {
    const fall = over(t, 0.2, 0.6);
    const pop = over(t, 0, 0.2) - 1.9 * over(t, 0.2, 0.28);
    return pose({ y: -7.5 * fall, roll: 8 * fall, spread: 1 + 0.35 * fall, fill: Math.max(0, pop), squeeze: 2.6 * clamp(-pop), tail: mix(6, -30, over(t, 0.3, 0.8)), nod: 18 * fall, aim: 20 * fall });
  }],
}, { pace: 1.4 });
