// The Brood Mother: the queen that the whole nest grew around. In front she is a hunter with two scythes; behind, a sack of
// eggs so big that the dark plates on her back have drifted apart. She sleeps on it. Five blocks long, three high.
import { writeFileSync } from 'node:fs';
import { Legs, RAD, Rig, flaps, limb, shade, ahead, bulk, bump, clamp, down, flat, hash, hatch, heart, ink, meat, mix, over, plate, spine, stained, taut, wave } from './bug.mjs';

const rig = new Rig();
const PIVOT = [0, 28, 0];
/** Adds more boxes to a bone. */
const more = (bone, ...boxes) => boxes.reduce((b, [from, to, paint, skip]) => bulk(b, from, to, paint, skip), bone);
more(rig.bone('core', null, PIVOT), [[-9, 20, -10], [9, 34, 8], stained(101, 34, 22)], [[-11, 28, -9], [11, 37, 6], flaps(102), ['down']]);

const legs = new Legs({
  pivot: PIVOT,
  hips: { fl: [8, 23, 5], fr: [-8, 23, 5], ml: [9, 23, -2], mr: [-9, 23, -2], hl: [8, 23, -9], hr: [-8, 23, -9] },
  feet: { fl: [25, 0, 19], fr: [-25, 0, 19], ml: [31, 0, 0], mr: [-31, 0, 0], hl: [26, 0, -21], hr: [-26, 0, -21] },
  thigh: 18,
  shin: 32,
}).build(rig, { wide: 5, upper: limb(105), parts: [[5, 17], [3, 17]], rise: 2 });

/* The head: three eyes on each side under a hood of shell, jaws that open sideways, and a crown. */
const mask = (u, v, w, h, side, at) => {
  if (side !== 'front') return stained(106, 38, 24)(u, v, w, h, side, at);
  const x = Math.min(u, w - 1 - u);
  if (v > 7 && x > 3) return v === 8 && x === 4 ? ink('bone', 5) : ink('gum', v === 8 ? 0.7 : 0);
  // A ridge between the eyes, and the hollows that they lie in.
  return ink('bone', 3.5 + shade(107, 1.2)(u, v, w, h, side, at) + (x === 6 ? 0.8 : x > 1 && x < 5 && v < 7 ? -0.7 : 0));
};
const head = rig.bone('head', 'core', [0, 31, 8]);
more(head, [[-7, 25, 8], [7, 37, 19], mask, ['back']], [[-8, 35, 8], [8, 39, 20], plate(108, 4.2), ['back']]);
const lens = (u, v) => ink('acid', [4.6, 3.9, 3][v] ?? 3, 15);
const lids = (u, v) => ink('bone', v === 1 ? 1.6 : 3.4);
for (const [name, paint, grow] of [['eyes', lens, 0], ['lids', lids, 0.15]]) {
  const bone = rig.bone(name, 'head', [0, 32, 19]);
  for (const s of [1, -1])
    for (const [x, y, z, r] of [[5, 33, 18.2, 1.5], [6.6, 30, 16, 1.5], [6.6, 34, 13.5, 1.5]])
      bone.box([s * x - r - grow, y - r - grow, z - r - grow], [s * x + r + grow, y + r + grow, z + r + grow], paint);
}
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(3, 7);
  const [c, d] = span(2, 4.5);
  rig
    .bone('jaw_' + name, 'head', [s * 6, 27, 16])
    .box([a, 24, 15], [b, 28, 23], spine(110, ahead(13, 28)))
    .box([c, 24.5, 21], [d, 27.5, 28], spine(111, ahead(15, 28)));
}
// Acid runs from her mouth when she is awake.
rig.bone('drool', 'head', [0, 27, 18]).box([-1.5, 20, 17.5], [-0.5, 27, 18.5], (u, v) => ink('acid', v > 5 ? 5 : 4, 14)).box([1, 23, 17.5], [2, 27, 18.5], flat('acid', 4, 14));
// The crown: three flat horns that stand up behind the hood.
rig.bone('crown', 'head', [0, 36, 9]);
for (const [i, [x, lean, wide, long]] of [[0, 0, 6, 15], [5, 32, 5, 12], [-5, 32, 5, 12]].entries()) {
  const paint = spine(112 + i, ([, at]) => (at - 36) / long, 2.6);
  const half = Math.round(long * 0.62);
  rig
    .bone('horn' + i, 'crown', [x, 36, 9], [-16, 0, -Math.sign(x) * lean])
    .box([x - wide / 2, 35, 8], [x + wide / 2, 35 + half, 10], { up: paint, rest: paint })
    .box([x - wide / 4, 35 + half, 8.2], [x + wide / 4, 35 + long, 9.8], { down: null, rest: paint });
}

/* The scythes: a strong upper arm and a broad blade, held up like the arms of a mantis. The inner edge is worn white. */
const blunt = (seed) => (u, v, w, h, side, at) => {
  const wide = side === 'left' || side === 'right' ? 1 - u / (w - 1) : side === 'back' ? 1 : 0;
  return ink('bone', 3.5 + wide * 1.5 + clamp(down(35, 4)(at)) * 0.8 + shade(seed, 0, 0.7)(u, v, w, h, side, at) * 0.7);
};
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const x = s * 10;
  rig.bone('arm_' + name, 'core', [x, 31, 6]).box([x - 3, 28, 4], [x + 3, 34, 20], limb(120, 2.4));
  rig
    .bone('blade_' + name, 'arm_' + name, [x, 31, 19])
    .box([x - 2, 15, 16], [x + 2, 35, 23], blunt(122))
    .box([x - 1, 8, 17], [x + 1, 15, 22], { up: null, rest: blunt(123) })
    .box([x - 1, 3, 18], [x + 1, 8, 21], { up: null, rest: blunt(124) });
}

/* The brood sack. Under the bands of shell the skin is so thin that the eggs shine through. */

// Where the eggs lie along the side: the middle of each one and its size.
const EGGS = [
  [-21, 9, 2.6], [-28, 12, 3.4], [-31, 6, 2], [-38, 13, 3.4], [-44, 7, 3], [-47, 15, 2.6], [-53, 11, 3.8], [-58, 5, 2.2], [-39, 5, 1.8], [-64, 9, 3], [-70, 12, 2.4], [-70, 6, 1.8],
];
const sack = (seed) => (u, v, w, h, side, at) => {
  const [, y, z] = at;
  if (side === 'left' || side === 'right')
    for (const [ez, ey, r] of EGGS) {
      const [a, b] = [z - ez, (y - ey) * 0.85];
      const far = Math.hypot(a, b);
      if (far < r) return ink('acid', 4.1 - 2 * (far / r) ** 2 + b * 0.12 + (hash(u, v, seed) - 0.5) * 0.5, 12);
      if (far < r + 1) return ink('skin', 1.6 - (b < 0 ? 0.5 : 0));
    }
  return taut(seed, 4.2)(u, v, w, h, side, at);
};
more(rig.bone('waist', 'core', [0, 26, -10]), [[-7, 17, -18], [7, 31, -10], taut(130, 3.4), ['front']]);
/** A segment: one big box, and bands of shell `[from, to]` that lie over its back like a saddle. */
const part = (name, parent, pivot, [from, to], bands, seed) => {
  const [half, top] = [to[0] + 1, to[1] + 1.5];
  const bone = more(rig.bone(name, parent, pivot), [from, to, sack(seed)]);
  bands.forEach(([a, b], i) => more(bone, [[-half, top - 13, a], [half, top, b], flaps(seed + 2 + i, 3.8), ['down']]));
};
part('sack', 'waist', [0, 20, -18], [[-13, 3, -34], [13, 27, -18]], [[-32, -23]], 140);
part('sack1', 'sack', [0, 17, -34], [[-17, 1, -60], [17, 33, -34]], [[-46, -37], [-58, -49]], 150);
part('sack2', 'sack1', [0, 15, -60], [[-12, 2, -74], [12, 25, -60]], [[-72, -64]], 160);
more(rig.bone('vent', 'sack2', [0, 10, -74]), [[-7, 4, -81], [7, 17, -74], taut(170, 3), ['front']], [[-4, 6, -85], [4, 13, -81], meat(171, 3.6), ['front']]);

/* --------------------------------------------------------------- moves */

const REST = { up: 42, out: 26, blade: 6 };
const pose = ({ y = 0, z = 0, pitch = 0, yaw = 0, roll = 0, step = {}, spread = 1, nod = 0, look = 0, tilt = 0, jaws = 0, awake = 1, drool = 0, crown = 0, arms = [{}, {}], beat = 0, push = 0, bend = 0, lift = 0 }) => {
  const [move, turn] = [[0, y, z], [pitch, yaw, roll]];
  const all = { core: turn, ...legs.pose(move, turn, step, spread), head: [nod - pitch * 0.6, look, tilt], jaw_l: [0, 26 * jaws, 0], jaw_r: [0, -26 * jaws, 0], crown: [-crown * 12, 0, 0] };
  ['l', 'r'].forEach((n, i) => {
    const s = i ? -1 : 1;
    const { up, out, blade } = { ...REST, ...arms[i] };
    all['arm_' + n] = [-up, s * out, 0];
    all['blade_' + n] = [blade, 0, s * -6];
  });
  // The sack stays on the ground whatever the front does. It is too heavy to follow.
  all.waist = [-pitch * 0.5 + lift, -yaw * 0.6 + bend * 0.4, -roll];
  all.sack = [-pitch * 0.4 - lift * 0.6, -yaw * 0.4 + bend * 0.5, 0];
  all.sack1 = [-lift * 0.4, bend, 0];
  all.sack2 = [0, bend, 0];
  all.vent = [push * 8, 0, 0];
  const ring = (late) => 1 + 0.045 * beat + 0.07 * bump(push, late, late + 0.5);
  return {
    move: { core: move, waist: [0, -y * 0.55, 0], sack: [0, -y * 0.45, -z * 0.5], vent: [0, 0, -push * 2] },
    turn: all,
    size: {
      eyes: Array(3).fill(clamp(awake, 0.02)), lids: Array(3).fill(awake > 0.5 ? 0.02 : 1),
      sack: [ring(0.3), ring(0.3), 1], sack1: [ring(0.15) / ring(0.3), ring(0.15) / ring(0.3), 1], sack2: [ring(0) / ring(0.15), ring(0) / ring(0.15), 1],
      vent: [1 + push * 0.25, 1 + push * 0.25, 1 - push * 0.15], drool: [1, clamp(drool, 0.02, 1.3), 1],
    },
  };
};
const LATE = { fl: 0, mr: 0.03, hl: 0.06, fr: 0.5, ml: 0.53, hr: 0.56 };
/** How she lies while she sleeps: down on her knees, the scythes folded under her chin. */
const ASLEEP = { y: -13, pitch: 6, nod: 26, awake: 0, spread: 1.12, arms: [{ up: 4, out: -8, blade: -58 }, { up: 0, out: -10, blade: -60 }] };
const between = (a, b, f) => ({ y: mix(a.y ?? 0, b.y ?? 0, f), pitch: mix(a.pitch ?? 0, b.pitch ?? 0, f), nod: mix(a.nod ?? 0, b.nod ?? 0, f), spread: mix(a.spread ?? 1, b.spread ?? 1, f), arms: [0, 1].map((i) => Object.fromEntries(Object.keys(REST).map((k) => [k, mix(a.arms?.[i][k] ?? REST[k], b.arms?.[i][k] ?? REST[k], f)]))) });
const both = (arm) => [arm, arm];

// The server turns the entity, so planted feet must turn back by exactly the same angle in model space.
const TICKS = 12;
export const heading = (t) => 36 * over(t, 0.1, 0.55);
const headings = Array.from({ length: TICKS + 1 }, (_, i) => heading(i / 20).toFixed(4));
writeFileSync(new URL('../../mod/src/warrens/bugs/mother_turn.rs', import.meta.url), 'const TURN: &[f32] = &[' + headings.join(', ') + '];\n');

const pivot = (side) => [TICKS / 20, false, (t) => {
  const step = {};
  for (const [name, [x, , z]] of Object.entries(legs.feet)) {
    // Alternate tripods. Each foot stays at its old world position until lifted, and at its new one once planted.
    const start = LATE[name] < 0.5 ? 0.05 : 0.3;
    const stride = over(t, start, start + 0.25);
    const a = side * (heading(t) - heading(TICKS / 20) * stride) * RAD;
    step[name] = [x * (Math.cos(a) - 1) + z * Math.sin(a), 5 * Math.sin(Math.PI * stride), z * (Math.cos(a) - 1) - x * Math.sin(a)];
  }
  const load = bump(t, 0, 0.6);
  const lead = over(t, 0, 0.15) - over(t, 0.2, 0.55);
  const drag = heading(t) - heading(t - 0.15);
  return pose({ step, look: -side * 23 * lead, y: -2 * load, roll: -side * 3 * load, bend: side * 0.38 * drag * (1 - over(t, 0.45, 0.6)), jaws: 0.4, drool: 0.6 });
}];

hatch('brood_mother', rig, {
  sleep: [6.4, true, (t) => pose({ ...ASLEEP, y: ASLEEP.y + 0.7 * wave(t, 6.4), nod: 26 + 2 * wave(t, 6.4, 0.1), beat: heart(t), push: 0.35 * bump(t, 4, 5.6), jaws: 0.15 * bump(t, 2, 3) })],
  // One eye after the other would be too kind: she is up in two seconds and screams.
  wake: [3.6, false, (t) => {
    const up = over(t, 0.5, 1.6);
    const roar = over(t, 1.7, 2) - over(t, 3, 3.5);
    const shake = wave(t, 0.1) * roar;
    return pose({ ...between(ASLEEP, { y: 2 }, up), awake: t > 0.35 ? 1 : 0, pitch: mix(6, 0, up) - 16 * roar, nod: mix(26, 0, up) - 14 * roar, look: shake * 2.5, tilt: shake * 2, jaws: 1.5 * roar + 0.5 * bump(t, 0.5, 1.2), crown: 1.4 * roar, drool: 0.2 + roar, beat: heart(t * 2), y: mix(-13, 2, up) + 2 * roar - 2 * over(t, 3, 3.5), arms: both({ up: mix(4, REST.up, up) + 46 * roar, out: mix(-8, REST.out, up) + 26 * roar, blade: mix(-58, REST.blade, up) - 34 * roar }) });
  }],
  idle: [3.2, true, (t) => pose({ y: 0.8 * wave(t, 3.2), look: 10 * wave(t, 3.2, 0.1), nod: 2 * wave(t, 1.6), jaws: 0.35 + 0.35 * wave(t, 0.8), beat: heart(t * 2), drool: 0.7 + 0.3 * wave(t, 1.6), arms: [{ blade: REST.blade + 6 * wave(t, 1.6) }, { blade: REST.blade + 6 * wave(t, 1.6, 0.3) }], bend: 1.5 * wave(t, 3.2) })],
  // She drags the sack behind her.
  walk: [1.2, true, (t) => pose({ y: 1.2 * Math.abs(wave(t, 1.2)) - 1, roll: 2 * wave(t, 1.2, 0.1), pitch: 3, step: legs.gait(t, 1.2, 17, 7, LATE), look: -3 * wave(t, 1.2), bend: 2.5 * wave(t, 1.2, 0.3), beat: heart(t * 4 / 3), jaws: 0.4, drool: 0.6, arms: [{ up: REST.up + 6 * wave(t, 1.2) }, { up: REST.up - 6 * wave(t, 1.2) }] })],
  turn_left: pivot(-1),
  turn_right: pivot(1),
  // She sinks onto her legs before she raises the scythes. They meet in front at 0.75 seconds.
  reap: [1.5, false, (t) => {
    const brace = bump(t, 0, 0.35);
    const wind = over(t, 0.1, 0.5) - over(t, 0.55, 0.75);
    const cut = over(t, 0.55, 0.75) - over(t, 1.05, 1.5);
    return pose({ pitch: -9 * wind + 11 * cut, y: -2 * brace + 2 * wind - 6 * cut, z: -3 * wind + 10 * cut, nod: 6 * cut, jaws: 1.2 * bump(t, 0.2, 1.2), crown: wind, drool: 0.8, arms: both({ up: REST.up + 30 * wind - 28 * cut, out: REST.out + 46 * wind - 36 * cut, blade: REST.blade - 50 * wind - 60 * cut }) });
  }],
  // Both blades straight down into the floor at 0.9 seconds; a wave runs through the flesh.
  slam: [1.8, false, (t) => {
    const wind = over(t, 0, 0.6) - over(t, 0.76, 0.9);
    const hit = over(t, 0.76, 0.9) - over(t, 1.25, 1.75);
    return pose({ pitch: -20 * wind + 13 * hit, y: -2 * bump(t, 0, 0.4) + 5 * wind - 7 * hit, z: 4 * hit, nod: -6 * wind + 8 * hit, jaws: wind * 1.3, crown: 1.2 * wind, drool: 0.9, arms: both({ up: REST.up + 48 * wind - 22 * hit, out: 8, blade: REST.blade - 14 * wind - 12 * hit }) });
  }],
  // A wave runs down the sack, and an egg drops at 1.4 seconds.
  lay: [2, false, (t) => pose({ y: -3 * bump(t, 0, 1.9), pitch: -5 * bump(t, 0.2, 1.8), push: over(t, 0.2, 1.4) - over(t, 1.45, 1.8), beat: 0.5, jaws: 0.6 * bump(t, 0.6, 1.6), nod: -8 * bump(t, 0.4, 1.6), lift: 4 * bump(t, 0.5, 1.7), drool: 0.7 })],
  // The scythes hold her for a moment. Then the light in the sack goes out with her.
  die: [3, false, (t) => {
    const [a, b] = [over(t, 0.2, 0.9), over(t, 1.4, 2.1)];
    return pose({ y: -9 * a - 9 * b, pitch: 9 * a + 4 * b, roll: 7 * b, spread: 1 + 0.1 * a + 0.12 * b, nod: -20 * bump(t, 0.9, 1.7) + 26 * b, jaws: 1.4 * bump(t, 0.7, 1.8), awake: t > 2.2 ? 0 : 1, crown: -0.8 * b, drool: 1 - b, tilt: 14 * b, arms: [{ up: mix(REST.up, 12, a) - 16 * b, out: 16 + 24 * b, blade: mix(REST.blade, 18, a) - 60 * b }, { up: mix(REST.up, 16, a) - 22 * b, out: 16 + 18 * b, blade: mix(REST.blade, 12, a) - 66 * b }] });
  }],
}, { scale: 1.75, pace: 3.1 });
