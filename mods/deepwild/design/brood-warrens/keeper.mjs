// The Brood Keeper: a beetle whose head is a door. Some ants do the same with a flat head that fits the hole. It stands in
// a tunnel two blocks wide with its plate against the rim, and it lets through only what smells of the nest. The plate
// stops every blow; behind it the body is soft.
import { Legs, Rig, bulk, flaps, limb, shade, bump, clamp, down, gland, hash, hatch, heart, ink, meat, over, plate, spine, stained, taut, wave } from './bug.mjs';

const rig = new Rig();
const PIVOT = [0, 13, 0];
const core = rig.bone('core', null, PIVOT);
bulk(core, [-10, 6, -9], [10, 20, 4], stained(61, 20, 8));
bulk(core, [-11, 14, -7], [11, 22, 2], flaps(62), ['down']);

const legs = new Legs({
  pivot: PIVOT,
  hips: { fl: [9, 9, 2], fr: [-9, 9, 2], ml: [10, 9, -3], mr: [-10, 9, -3], hl: [9, 9, -8], hr: [-9, 9, -8] },
  feet: { fl: [15, 0, 6], fr: [-15, 0, 6], ml: [16, 0, -4], mr: [-16, 0, -4], hl: [15, 0, -14], hr: [-15, 0, -14] },
  thigh: 7,
  shin: 11,
}).build(rig, { wide: 4, upper: limb(63), parts: [[4, 7], [3, 5]] });

// The soft part, with light in it. That is where to hit.
const back = rig.bone('back', 'core', [0, 13, -9]);
bulk(back, [-9, 5, -21], [9, 19, -9], taut(64, 4), ['front']);
bulk(back, [-10, 12, -19], [10, 20.5, -12], flaps(65, 3.8), ['down']);
const tail = rig.bone('tail', 'back', [0, 12, -21]).box([-7, 5, -28], [7, 16, -21], { front: null, rest: taut(66, 3) });
tail.box([-5, 6, -31], [5, 14, -28], { front: null, rest: gland(67, 14) });

// The face behind the door: small, and a little shy.
const face = (u, v, w, h, side, at) => {
  if (side !== 'front') return meat(68, 3)(u, v, w, h, side, at);
  const x = Math.min(u, w - 1 - u);
  if (v > 1 && v < 4 && x > 0 && x < 3) return ink('acid', v === 2 && x === 1 ? 5 : 3, 15);
  return v > 5 && x > 2 ? ink('gum', v === 6 ? 1 : 0) : ink('flesh', 2 + (v === 0 ? 1 : 0) + (hash(u, v, 69) > 0.8 ? 1 : 0));
};
const head = rig.bone('head', 'core', [0, 14, 4]).box([-5, 8, 4], [5, 17, 9], { back: null, rest: face });
for (const x of [-4, 2]) head.box([x, 5, 7], [x + 2, 9, 9], spine(70, down(9, 5)));

// The door: a thick shell that hangs from a hinge over the head. It is built like a limpet, in three steps that get
// smaller, with lines of growth around its middle and two slits through which the beetle looks out.
const MIDDLE = 17;
const lid = (bright) => (u, v, w, h, side, at) => {
  if (side === 'back') return meat(71, 1.8)(u, v, w, h, side, at);
  if (side !== 'front') return ink('bone', bright + (side === 'up' ? 1 : side === 'down' ? -1.6 : -0.4));
  const [x, y] = [at[0], at[1] - MIDDLE];
  // Rounded squares, like the lines on the shell of a turtle.
  const ring = (Math.abs(x) ** 4 + Math.abs(y) ** 4) ** 0.25;
  const corner = Math.abs(x) > w / 2 - 2 && Math.min(v, h - 1 - v) < 2 ? -0.9 : 0;
  return ink('bone', bright + shade(72, 1.1, 0.8)(u, v, w, h, side, at) + (ring % 3.5 < 1 ? -0.7 : ring % 3.5 < 2 ? 0.25 : 0) + (v === 0 ? 0.5 : 0) + corner);
};
const slits = (u, v, w, h, side, at) => {
  const [a, b] = [Math.min(u, w - 1 - u), v - 7];
  if (side === 'front' && a > 1 && a < 7 && b >= 0 && b < 2) return a > 3 && a < 6 ? ink('acid', b ? 3 : 4.2, 15) : ink('gum', b ? 0 : 0.7);
  return lid(4.1)(u, v, w, h, side, at);
};
const door = rig.bone('door', 'core', [0, 27, 7]);
bulk(door, [-17, 0, 10], [17, 33, 12], lid(3.2));
bulk(door, [-14, 3, 12], [14, 31, 14], lid(3.7), ['back']);
bulk(door, [-9, 8, 14], [9, 26, 16], slits, ['back']);
door.box([-3, 20, 5], [3, 25, 10], { front: null, rest: meat(73, 3) });

const pose = ({ y = 0, z = 0, pitch = 0, yaw = 0, roll = 0, step = {}, spread = 1, open = 0, shake = 0, nod = 0, look = 0, fat = 0, push = 0, sag = 0 }) => {
  const [move, turn] = [[0, y, z], [pitch, yaw, roll]];
  return {
    move: { core: move, door: [0, open * 1.5, push] },
    turn: { core: turn, ...legs.pose(move, turn, step, spread), door: [-open * 74, shake, shake * 0.4], head: [nod, look, 0], back: [sag, 0, 0], tail: [sag * 1.4, 0, 0] },
    size: { back: [1 + fat, 1 + fat, 1], tail: [1 + fat * 1.4, 1 + fat * 1.4, 1 + fat] },
  };
};
const LATE = { fl: 0, mr: 0.04, hl: 0.08, fr: 0.5, ml: 0.54, hr: 0.58 };
hatch('brood_keeper', rig, {
  // The door is shut and nothing moves but its breath.
  shut: [3.2, true, (t) => pose({ y: 0.3 * wave(t, 3.2), fat: 0.05 * heart(t), sag: wave(t, 3.2) })],
  // Somebody knocked: it lifts the door by a hand, looks left and right, and shuts it again.
  peek: [2.4, false, (t) => {
    const up = over(t, 0.1, 0.4) - over(t, 1.9, 2.1);
    return pose({ open: 0.62 * up + 0.03 * wave(t, 0.8) * up, look: 22 * (over(t, 0.6, 0.8) - over(t, 1.1, 1.3)) - 22 * (over(t, 1.2, 1.4) - over(t, 1.7, 1.9)), nod: 6 * up, y: -up, fat: 0.05 * heart(t) });
  }],
  walk: [1, true, (t) => pose({ y: 0.6 * Math.abs(wave(t, 1)), roll: 2 * wave(t, 1, 0.1), step: legs.gait(t, 1, 8, 3, LATE), shake: 2 * wave(t, 1, 0.2), open: 0.05, sag: 2 * wave(t, 0.5) })],
  // It backs up, puts its weight behind the plate and charges. The blow lands at 0.6 seconds.
  ram: [1.2, false, (t) => {
    const wind = over(t, 0, 0.35) - over(t, 0.42, 0.58);
    const hit = over(t, 0.42, 0.58) - over(t, 0.75, 1.15);
    return pose({ z: -5 * wind + 7 * hit, y: -1.5 * wind - hit, pitch: 7 * wind + 5 * hit, push: 2.5 * hit, sag: -8 * wind + 10 * hit, shake: 3 * wave(t, 0.12) * bump(t, 0.56, 0.9), step: Object.fromEntries(Object.keys(LATE).map((k, i) => [k, [0, 2 * bump(t, 0.4 + i * 0.01, 0.6), 4 * hit - 1.5 * wind]])) });
  }],
  die: [1.4, false, (t) => {
    const fall = over(t, 0.1, 0.6);
    return pose({ y: -8 * fall, spread: 1 + 0.2 * fall, pitch: 5 * fall, open: 0.5 * bump(t, 0, 0.6) - 0.08 * over(t, 0.6, 0.8), push: 2 * over(t, 0.5, 0.8), roll: 6 * fall, fat: -0.12 * over(t, 0.4, 1.2), nod: 30 * fall });
  }],
}, { pace: 1 });
