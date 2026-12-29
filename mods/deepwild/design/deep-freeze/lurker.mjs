// The Icicle Lurker: something dark and soft that wears a shell of ice. Under a roof its legs and its two spears are a
// bunch of icicles. When it drops, the face comes out from under the brow and crystals bristle on its back. The shell
// has the colour of the ice that it grew on. Every pixel is a sixteenth of a block.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { Rig, clamp, clip, fromRows, hash, ink, patch, put, ramps, save } from '../../../../shared/mobs/rig.mjs';

const mod = new URL('../../mod/', import.meta.url);
const RAD = Math.PI / 180;

/* ------------------------------------------------------------- palettes */

const SKINS = {
  packed: { ice: '567bca 6b94e4 82abf6 98bdff b4d3ff d9ebff', flesh: '090f20 111b36 1b2a50 2a3f6e 41598c', eye: '0d5f8a 1fc4f2 8df4ff f2ffff' },
  blue: { ice: '3768d2 4c85ef 669cfd 80b0ff a3c9ff cfe3ff', flesh: '0c0a26 17133f 251f5c 382f7c 53479b', eye: '4a2a94 9a63f5 d3b0ff fbf4ff' },
  // Echo ice is dark and smoky, and gold hums inside it.
  echo: { ice: '263f78 345896 4673b0 5c8fca 82b4e2 b9defa', flesh: '0c0d18 181a2b 272a42 3a3e5c 555b7c', eye: '8a4712 f2a22c ffdb77 fffbe0' },
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps(skin)]));

/* ------------------------------------------------------------- pictures */

const LIGHT = { up: 1, down: -1, left: 0, right: 0, front: 0, back: 0 };
/** Packed ice: calm, with short pale scratches that all run the same way. The top edge is worn bright. */
const slab = (seed) => (u, v, w, h, side) => {
  const line = u + 2 * v;
  const scratch = hash(line >> 1, (u - v) >> 2, seed) > 0.8;
  const edge = side !== 'up' && side !== 'down' && v === 0 ? 1 : 0;
  return ink('ice', 2 + LIGHT[side] + edge + (scratch ? 1 : 0) + (patch(u, v, seed + 1) < 0 ? -1 : 0));
};
/** An icicle or a crystal: clearer towards its end, which is at `tip`, with a lit edge on the left. */
const shard = (root, tip, seed) => (u, v, w, h, side, [, y]) => {
  const far = clamp((y - root) / (tip - root));
  const lit = w > 1 && u === 0 && side !== 'up' && side !== 'down' ? 1 : 0;
  return ink('ice', Math.floor(1.4 + far * 3.4 + hash(u, Math.floor(y), seed) * 0.7) + lit - (side === 'back' ? 1 : 0));
};
/** The animal: dark, with a few flecks of frost on its back. */
const flesh = (seed) => (u, v, w, h, side) => {
  if (side !== 'down' && hash(u, v, seed) > 0.95) return ink('ice', 1);
  return ink('flesh', 2 + LIGHT[side] + patch(u, v, seed + 1) - (v === h - 1 && side !== 'up' ? 1 : 0));
};
/** A fringe of icicles under an edge. The numbers are how long each one is. */
const fringe = (long) => (u, v) => (v < long[u] ? ink('ice', v === long[u] - 1 ? 5 : v ? 4 : 3) : null);

const FACE = fromRows(['2222222222', '1222222221', '1112222111', '0011221100', '0011221100', '1000110001', '1121001211'], Object.fromEntries([0, 1, 2].map((n) => [n, ink('flesh', n)])));
// The eyes lean towards the nose.
const EYE = fromRows(['..a', '.bc', 'bcb', 'aa.'], { a: ink('eye', 1, 15), b: ink('eye', 2, 15), c: ink('eye', 3, 15) });
const mirror = (draw, w) => (u, v, ...rest) => draw(w - 1 - u, v, ...rest);

/* --------------------------------------------------------------- bones */

// The body hangs from its shell. Legs are given by the hip, and by the place where the foot stands.
const HIPS = { fl: [5, 11, 3], fr: [-5, 11, 3], hl: [5, 11, -4], hr: [-5, 11, -4] };
const FEET = { fl: [12, 0, 10], fr: [-12, 0, 10], hl: [12, 0, -11], hr: [-12, 0, -11] };
const THIGH = 7;
/** From the knee to the point. */
const SPIKE = 17;
const SHOULDERS = { l: [4, 11, 4.5], r: [-4, 11, 4.5] };
const ARM = 6;

/** Boxes on top of each other, from `at` up or down. `parts` are `[width, length]`. */
const taper = (bone, [x, y, z], parts, way, seed) => {
  const tip = y + way * parts.reduce((sum, [, h]) => sum + h, 0);
  let from = y;
  parts.forEach(([w, h], i) => {
    const to = from + way * h;
    const paint = shard(y, tip, seed + i);
    const hidden = way > 0 ? 'down' : 'up';
    bone.box([x - w / 2, Math.min(from, to), z - w / 2], [x + w / 2, Math.max(from, to), z + w / 2], i ? { [hidden]: null, rest: paint } : paint);
    from = to;
  });
};

const CROWN = {
  tall: [[1, 17, -3.5], [-34, 0, -7], [[4, 5], [3, 4], [2, 3], [1, 2]]],
  mate: [[-1.5, 17, -1.5], [-14, 0, 9], [[3, 4], [2, 3], [1, 2]]],
  left: [[4, 16, -3], [-16, 0, -30], [[3, 4], [2, 4], [1, 2]]],
  right: [[-4, 16, -2], [-10, 0, 34], [[3, 3], [2, 3], [1, 2]]],
  low_left: [[3, 16.5, 2], [10, 0, -18], [[2, 4], [1, 2]]],
  low_right: [[-3, 16.5, 1.5], [6, 0, 20], [[2, 5], [1, 2]]],
  tail: [[0.5, 14, -7], [-68, 0, 6], [[3, 4], [2, 3], [1, 2]]],
};
const BEARD = [
  [0, 0, [[5, 3], [4, 3], [3, 3], [2, 2], [1, 2]]],
  [-3, 4, [[2, 3], [1, 3]]], [3.5, -3, [[3, 3], [2, 3], [1, 2]]], [3, 4, [[2, 2], [1, 2]]], [-3.5, -3, [[2, 4], [1, 2]]],
  // Along the outer edge.
  [-6, 0, [[2, 3], [1, 2]]], [6, 2, [[2, 2], [1, 1]]], [-6, 6, [[2, 2], [1, 2]]], [5.5, 7, [[2, 4], [1, 2]]], [1.5, 7, [[1, 3]]], [-2, 7, [[2, 2], [1, 1]]],
  [6, -6, [[2, 3], [1, 2]]], [0, -6, [[2, 2], [1, 3]]], [-6, -6, [[2, 3], [1, 1]]], [6, -2, [[1, 3]]], [-6, 3, [[1, 2]]],
];

function lurker() {
  const rig = new Rig();
  rig
    .bone('core', null, [0, 11, 0])
    .box([-7, 12, -7], [7, 16, 6], slab(1))
    .box([-5, 16, -6], [5, 18, 4], { down: null, rest: slab(3) })
    .box([-6, 13, 6], [6, 16, 8], { back: null, rest: slab(5) })
    .box([-3, 16, 4], [2, 17, 7], { down: null, rest: slab(7) })
    .card(2, 7.98, [-6, 10], [6, 13], fringe([2, 1, 3, 1, 2, 1, 1, 2, 1, 3, 1, 2]))
    .card(2, -6.98, [-7, 8], [7, 12], fringe([2, 3, 1, 2, 4, 2, 1, 3, 2, 1, 4, 2, 1, 2]))
    .card(0, 6.98, [9, -7], [12, 6], fringe([2, 1, 3, 2, 1, 2, 1, 1, 3, 1, 2, 1, 2]))
    .card(0, -6.98, [9, -7], [12, 6], fringe([1, 3, 1, 2, 1, 1, 2, 3, 1, 2, 1, 3, 1]));

  const front = (u, v) => FACE(u, v);
  rig
    .bone('body', 'core', [0, 12, 0])
    .box([-5, 5, -5], [5, 12, 6], { up: null, front, rest: flesh(11) })
    .box([-4, 6, -8], [4, 11, -5], { front: null, rest: flesh(13) });
  // One flat card for each eye, so that it can shut.
  rig.bone('eyes', 'body', [0, 8.5, 6]);
  rig.bone('eye_l', 'eyes', [2.5, 8, 6.1]).box([1, 6, 6.06], [4, 10, 6.1], { front: EYE, rest: null });
  rig.bone('eye_r', 'eyes', [-2.5, 8, 6.1]).box([-4, 6, 6.06], [-1, 10, 6.1], { front: mirror(EYE, 3), rest: null });
  for (const [name, s] of [['l', 1], ['r', -1]]) taper(rig.bone('fang_' + name, 'body', [s * 1.5, 6, 5.5]), [s * 1.5, 6, 5.5], [[2, 2], [1, 2]], -1, 21);

  rig.bone('crown', 'core', [0, 16, -2]);
  Object.entries(CROWN).forEach(([name, [at, turn, parts]], i) => taper(rig.bone(name, 'crown', at, turn), at, parts, 1, 30 + i * 4));

  // What closes the shell from below while it hangs.
  const beard = rig.bone('beard', 'core', [0, 12, 0]).box([-7, 10, -7], [7, 12, 8], { up: null, rest: slab(9) }).box([-5, 8, -5], [5, 10, 6], { up: null, rest: slab(10) });
  BEARD.forEach(([x, z, parts], i) => taper(beard, [x, Math.max(Math.abs(x), Math.abs(z)) > 5 ? 10 : 8, z], parts, -1, 60 + i * 4));

  // A thigh points forward and its spike hangs down from the knee; the clips turn both.
  for (const [name, [x, y, z]] of Object.entries(HIPS)) {
    rig
      .bone('thigh_' + name, 'core', [x, y, z])
      .box([x - 1, y - 1, z - 1], [x + 1, y + 1, z + THIGH], flesh(15));
    const knee = [x, y, z + THIGH];
    const spike = rig.bone('spike_' + name, 'thigh_' + name, knee);
    taper(spike, [x, y + 2, z + THIGH], [[4, 6], [3, 5], [2, 5], [1, 3]], -1, 40 + name.charCodeAt(0));
  }
  for (const [name, [x, y, z]] of Object.entries(SHOULDERS)) {
    rig.bone('arm_' + name, 'core', [x, y, z]).box([x - 1, y - 1, z - 1], [x + 1, y + 1, z + ARM], flesh(17));
    taper(rig.bone('spear_' + name, 'arm_' + name, [x, y, z + ARM]), [x, y + 1.5, z + ARM], [[3, 5], [2, 6], [1, 4]], -1, 50 + name.charCodeAt(0));
  }
  return rig;
}

/* --------------------------------------------------------------- clips */

const STEP = 0.05;
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
/** 0 before `from`, 1 after `to`. */
const over = (t, from, to) => smooth((t - from) / (to - from));
/** Up and down again. */
const bump = (t, from, to) => over(t, from, (from + to) / 2) - over(t, (from + to) / 2, to);
const mix = (a, b, f) => a + (b - a) * f;

/** A point of the world in the frame of the body, which is moved and turned around its pivot. */
const inside = ([x, y, z], move, [a, b, c]) => {
  let [p, q, r] = [x - move[0], y - 11 - move[1], z - move[2]];
  const turn = (u, v, angle) => [u * Math.cos(angle) + v * Math.sin(angle), v * Math.cos(angle) - u * Math.sin(angle)];
  [p, q] = turn(p, q, c * RAD);
  [r, p] = turn(r, p, b * RAD);
  [q, r] = turn(q, r, a * RAD);
  return [p, q + 11, r];
};
/** The angles of a leg whose foot stands at a point: `[thigh, yaw, spike]`. */
function leg([hx, hy, hz], [x, y, z]) {
  const [dx, dy, dz] = [x - hx, y - hy, z - hz];
  const out = Math.hypot(dx, dz);
  const far = clamp(Math.hypot(out, dy), SPIKE - THIGH + 0.1, SPIKE + THIGH - 0.1);
  // The knee is above the line from the hip to the foot.
  const up = Math.atan2(dy, out) + Math.acos(clamp((THIGH ** 2 + far ** 2 - SPIKE ** 2) / (2 * THIGH * far), -1));
  const [kx, ky] = [Math.cos(up) * THIGH, Math.sin(up) * THIGH];
  const reach = far / Math.hypot(out, dy);
  // How far the spike leans outwards from straight down.
  const lean = Math.atan2(out * reach - kx, ky - dy * reach);
  return [-up / RAD, Math.atan2(dx, dz) / RAD, -lean / RAD + up / RAD];
}

/**
 * A pose from a few numbers. The feet stay where they are while the body moves (`x`, `y`, `z`) and turns (`pitch`, `yaw`,
 * `roll`); `step` moves single feet and `arms` are `[up, yaw, spear]` in degrees. `open` is how much the eyes are open,
 * `peek` turns the animal under its shell, and `out` is how far it has come out of it.
 */
function posed({ x = 0, y = 0, z = 0, pitch = 0, yaw = 0, roll = 0, step = {}, arms = {}, open = [1, 1], peek = [0, 0, 0], out = 1, crown = 1, bristle = 0, beard = 0, fangs = 0, fold = 0, drop = 0 }) {
  const turn = { core: [pitch, yaw, roll], body: peek, fang_l: [fangs * -16, 0, fangs * 12], fang_r: [fangs * -16, 0, fangs * -12], crown: [bristle * -6, 0, 0] };
  const move = { core: [x, y, z], body: [0, 0, mix(-1.5, 0, out)] };
  const none = 0.02;
  const size = {
    body: [mix(0.7, 1, out), Math.max(none, out), mix(0.6, 1, out)],
    eye_l: [1, Math.max(none, open[0]), 1],
    eye_r: [1, Math.max(none, open[1]), 1],
    crown: [mix(0.5, 1, crown), Math.max(none, crown), mix(0.5, 1, crown)],
    beard: [Math.max(none, beard), Math.max(none, beard), Math.max(none, beard)],
  };
  for (const [name, hip] of Object.entries(HIPS)) {
    const [dx, dy, dz] = step[name] ?? [0, 0, 0];
    const foot = FEET[name];
    const spread = 1 + drop * 0.35;
    const [a, b, c] = leg(hip, inside([foot[0] * spread + dx, foot[1] + dy + drop * 4, foot[2] * spread + dz], move.core, turn.core));
    const [fa, fb, fc, long] = FOLDED[name];
    turn['thigh_' + name] = [mix(a, fa, fold), mix(b, fb, fold), 0];
    turn['spike_' + name] = [mix(c, fc, fold), 0, 0];
    size['spike_' + name] = [1, mix(1, long, fold), 1];
  }
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const [up, side, spear] = arms[name] ?? REST;
    const [fa, fb, fc, long] = FOLDED[name];
    turn['arm_' + name] = [mix(-up, fa, fold), mix(s * side, fb, fold), 0];
    turn['spear_' + name] = [mix(spear, fc, fold), 0, 0];
    size['spear_' + name] = [1, mix(1, long, fold), 1];
  }
  return { turn, move, size };
}
/** The spears at rest: folded in front of the face like the arms of a mantis. */
const REST = [40, 46, 24];
// Under a roof the thighs point up into the shell and the spikes hang straight down, each to its own length.
const FOLDED = {
  fl: [-122, 45, 122, 0.98], fr: [-124, -40, 124, 0.7], hl: [-122, 130, 122, 0.62], hr: [-124, -140, 124, 0.88],
  l: [-100, 30, 100, 0.84], r: [-98, -20, 98, 1.05],
};
/** How high the shell is lifted so that it touches the roof: the collision box is 1.55 blocks high. */
const ROOF = 24.8 - 18;

const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
const hidden = { y: ROOF, out: 0, crown: 0, beard: 1, open: [0, 0], fold: 1 };
const shut = (t, ...at) => 1 - at.reduce((sum, a) => sum + bump(t, a, a + 0.25), 0);

const CLIPS = {
  // It breathes, looks about under its shell and sharpens its spears.
  idle: film(6, true, (t) => {
    const look = 16 * (over(t, 1, 1.25) - over(t, 2.2, 2.5)) - 20 * (over(t, 3.4, 3.6) - over(t, 4.6, 5));
    const near = over(t, 2.5, 2.7) - over(t, 3.2, 3.4);
    const rub = wave(t, 0.3) * near;
    return {
      y: wave(t, 3) * 0.35 - 0.2,
      pitch: wave(t, 3, 0.2) * 0.8,
      peek: [2, look, look * 0.25],
      open: [shut(t, 0.5, 2.9, 5.2), shut(t, 0.5, 2.9, 5.2)],
      arms: { l: [REST[0] + wave(t, 3) * 3, REST[1] - near * 44, REST[2] + rub * 10], r: [REST[0] + wave(t, 3, 0.1) * 3, REST[1] - near * 40, REST[2] - rub * 10] },
      step: { hr: [0, bump(t, 4, 4.3) * 1.5, 0], fl: [0, bump(t, 1.4, 1.7) * 1.2, 0] },
      fangs: bump(t, 2.6, 3.2),
      crown: 1 + wave(t, 3) * 0.015,
    };
  }),
  hide: film(6, true, () => hidden),
  // The bunch of icicles comes apart: legs fly out, the face pushes through and the back bristles.
  reveal: film(0.55, false, (t) => {
    const go = over(t, 0, 0.3);
    return {
      y: mix(ROOF, 3, go),
      out: over(t, 0.04, 0.26),
      beard: 1 - over(t, 0, 0.16),
      fold: 1 - over(t, 0.02, 0.32),
      crown: over(t, 0.12, 0.34) * 1.18 - 0.18 * over(t, 0.34, 0.55),
      open: [over(t, 0.16, 0.28), over(t, 0.16, 0.28)],
      drop: go,
      pitch: -8 * go,
      arms: { l: [mix(REST[0], 70, go), 50, mix(REST[2], -30, go)], r: [mix(REST[0], 70, go), 50, mix(REST[2], -30, go)] },
      fangs: go,
      bristle: go,
    };
  }),
  // It hits the ground: the shell dips between the knees and comes up again.
  land: film(0.45, false, (t) => {
    const down = over(t, 0, 0.08) - over(t, 0.12, 0.45);
    return { y: -4.5 * down, pitch: 5 * down, crown: 1 + 0.12 * bump(t, 0.05, 0.4), bristle: 1 - over(t, 0.2, 0.45), arms: { l: [REST[0] + 26 * down, REST[1] + 10 * down, REST[2] - 50 * down], r: [REST[0] + 26 * down, REST[1] + 10 * down, REST[2] - 50 * down] }, fangs: down };
  }),
  // Two legs at a time, on their points. The shell sways a little behind the animal.
  walk: film(1, true, (t) => {
    const go = (late) => {
      const f = (t + late) % 1;
      // A foot slides back for half of the time and swings forward through the air in the other half.
      return f < 0.5 ? [0, 0, 4 - 16 * f] : [0, 3.4 * Math.sin((f - 0.5) * 2 * Math.PI), -4 + 16 * smooth((f - 0.5) * 2) * 0.5];
    };
    return {
      y: Math.abs(wave(t, 1)) * 0.7 - 0.6,
      roll: wave(t, 1, 0.1) * 2.5,
      yaw: wave(t, 1) * 2,
      pitch: 3,
      peek: [-2, wave(t, 1, 0.5) * 3, 0],
      step: { fl: go(0), hr: go(0.04), fr: go(0.5), hl: go(0.54) },
      arms: { l: [REST[0] + wave(t, 1) * 6, REST[1] - 8, REST[2] - 12 + wave(t, 1, 0.1) * 8], r: [REST[0] - wave(t, 1) * 6, REST[1] - 8, REST[2] - 12 - wave(t, 1, 0.1) * 8] },
      bristle: wave(t, 0.5) * 0.3,
    };
  }),
  // It rears up with both spears high, waits just long enough to be seen, and stabs. The blow lands at 0.55 seconds.
  attack: film(1.25, false, (t) => {
    const rear = over(t, 0, 0.3) - over(t, 0.44, 0.55);
    const stab = over(t, 0.44, 0.55) - over(t, 0.8, 1.2);
    const shake = wave(t, 0.1) * (over(t, 0.2, 0.3) - over(t, 0.4, 0.45));
    const arm = (late) => [mix(mix(REST[0], 86, rear), 8, stab) + shake * 3, mix(REST[1], 10 + 14 * rear, clamp(rear + stab)), mix(mix(REST[2], -50, rear), -44, stab) + late];
    return {
      y: 1.8 * rear - 2.4 * stab,
      z: -2.5 * rear + 4.5 * stab,
      pitch: -20 * rear + 12 * stab,
      peek: [10 * rear - 6 * stab, 0, 0],
      arms: { l: arm(0), r: arm(-4) },
      step: { fl: [0, 2.4 * bump(t, 0.05, 0.5), 0], fr: [0, 2 * bump(t, 0.08, 0.5), 0] },
      bristle: 2 * rear,
      crown: 1 + 0.1 * rear,
      fangs: 1.4 * clamp(rear + stab),
    };
  }),
  // The legs give way one after another, and the eyes go out under the shell.
  die: film(1, false, (t) => {
    const fall = over(t, 0.05, 0.6);
    return {
      y: -5 * fall + 0.8 * bump(t, 0.6, 0.8),
      roll: 9 * over(t, 0.1, 0.4) - 5 * over(t, 0.4, 0.6),
      pitch: 6 * fall,
      step: { fl: [4 * over(t, 0.05, 0.4), 0, 2 * fall], fr: [-5 * over(t, 0.2, 0.6), 0, fall], hl: [5 * over(t, 0.15, 0.5), 0, -2 * fall], hr: [-4 * fall, 0, -2 * fall] },
      arms: { l: [mix(REST[0], -12, fall), 40, mix(REST[2], -58, fall)], r: [mix(REST[0], -14, over(t, 0.2, 0.7)), 40, mix(REST[2], -62, over(t, 0.2, 0.7))] },
      open: [1 - over(t, 0.35, 0.7), 1 - over(t, 0.25, 0.55)],
      bristle: -2 * fall,
    };
  }),
};

const rig = lurker();
const clips = Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)]));
save({
  id: 'icicle_lurker',
  rig,
  skins,
  clips,
  options: { eyes: ['eyes', 'eye_l', 'eye_r'], crown: ['crown', ...Object.keys(CROWN)] },
  code: new URL('src/models/', mod),
  assets: new URL('assets/deepwild/', mod),
  source: 'mods/deepwild/design/deep-freeze/lurker.mjs',
});

// Its spawn egg: a shell with a jagged edge, and the eyes in the dark under it.
const EGG = [
  '................',
  '......4.5.......',
  '.....55454......',
  '.....443343.....',
  '....54333332....',
  '...4443333322...',
  '...5333233322...',
  '..453332332221..',
  '..445434534432..',
  '..5D4D5D4DD5D4..',
  '..DDiDDDDDDiDd..',
  '..DDwiDDDDiwDd..',
  '..DDDwDDDDwDDd..',
  '...DDDDDDDDdd...',
  '....DDDDDddd....',
  '................',
];
const EGG_INKS = { D: ['flesh', 1], d: ['flesh', 0], i: ['eye', 1], w: ['eye', 3] };
const egg = Buffer.alloc(16 * 16 * 4);
EGG.forEach((row, y) =>
  [...row].forEach((c, x) => {
    if (c === '.') return;
    const [ramp, step] = EGG_INKS[c] ?? ['ice', +c];
    egg.writeUInt32BE(skins.packed[ramp][step] * 256 + 255, (y * 16 + x) * 4);
  }),
);
put(new URL('assets/deepwild/', mod), 'textures/item/icicle_lurker_spawn_egg.png', encodePng(16, 16, egg));
