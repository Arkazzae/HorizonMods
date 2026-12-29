// What the five creatures of the Brood Warrens share: how their shells, skin and glands are painted, legs with a knee, and
// the timing of their moves.
import { Rig, clamp, clip, hash, ink as tone, patch, ramps, save } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

export const RAD = Math.PI / 180;
const mod = new URL('../../mod/', import.meta.url);

/* ------------------------------------------------------------- pictures */

/** The creatures are shaded softly, as the game's are: between two colours of a ramp there are two more. */
const FINE = 3;
const finer = (ramp) => {
  const steps = ramp.split(' ').map((c) => [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16)));
  const between = (i) => steps[i >> 0].map((a, k) => Math.round(a + ((steps[Math.min(steps.length - 1, (i >> 0) + 1)][k] - a) * (Math.round(i * FINE) % FINE)) / FINE));
  return Array.from({ length: (steps.length - 1) * FINE + 1 }, (_, n) => between(n / FINE + 1e-9).map((c) => c.toString(16).padStart(2, '0')).join('')).join(' ');
};
const LAST = Object.fromEntries(Object.entries(COMMON).map(([name, ramp]) => [name, (ramp.split(' ').length - 1) * FINE]));
/** A colour of a ramp; `step` may lie between two of them. */
export const ink = (ramp, step, glow = 0) => tone(ramp, clamp(Math.round(step * FINE), 0, LAST[ramp]), glow);
/** The same colour for pictures that other mods draw with these paints. */
export const hex = ({ ramp, step }) => '#' + finer(COMMON[ramp]).split(' ')[step];

const LIGHT = { up: 0.6, down: -1.5, left: -0.1, right: -0.1, front: 0.05, back: -0.35 };
const upright = (side) => side !== 'up' && side !== 'down';
/** Spots that run into each other, from 0 to 1. */
const cloud = (u, v, seed) => {
  const [i, j] = [Math.floor(u), Math.floor(v)];
  const [a, b] = [u - i, v - j].map((t) => t * t * (3 - 2 * t));
  const row = (y) => hash(i, y, seed) * (1 - a) + hash(i + 1, y, seed) * a;
  return row(j) * (1 - b) + row(j + 1) * b;
};
/** Light on a box: from above, darker towards the ground and along the edges, and uneven like skin. `fall` is how dark the foot of it gets. */
export const shade = (seed, fall = 1, rough = 1) => (u, v, w, h, side) => {
  const down = upright(side) && h > 2 ? 0.3 - (fall * v) / (h - 1) : 0;
  const edge = w > 4 && (u === 0 || u === w - 1) ? -0.25 : 0;
  return LIGHT[side] + down + edge + rough * ((hash(u, v, seed) - 0.5) * 0.5 + (cloud(u / 3.2, v / 2.6, seed + 1) - 0.5) * 1.1);
};
/** The markings of a shell: the same on the left and the right, with a dark seam down the middle of the back. */
const marks = (u, v, w, side, [x, y, z], seed) => {
  if (w < 6) return 0;
  const off = Math.abs(x);
  const [a, b] = side === 'up' ? [off, z] : side === 'left' || side === 'right' ? [off + v, z] : [off, y];
  const seam = side === 'up' ? (off < 1 ? -1.2 : off < 2 ? 0.3 : 0) : 0;
  const spot = cloud(a / 3.6 + 0.4, b / 3 + 40, seed + 3);
  return seam || (spot > 0.66 ? -1.15 : spot > 0.56 ? -0.5 : 0);
};
/** A plate of shell: worn bright along its top edge, dark under the lower one, with faint lines of growth. */
export const plate = (seed, middle = 4) => (u, v, w, h, side, at) => {
  const rim = !upright(side) || h < 3 ? 0 : v === 0 ? 0.5 : v === h - 1 ? -0.8 : 0;
  const line = upright(side) && h > 6 && v % 5 === 3 ? -0.3 : 0;
  return ink('bone', middle + shade(seed, 0.8, 0.6)(u, v, w, h, side, at) + rim + line + marks(u, v, w, side, at, seed));
};
/** A band of shell over a soft back. Its lower edge hangs down in round flaps. */
export const flaps = (seed, middle = 4) => (u, v, w, h, side, at) => {
  const f = u % 4;
  if ((side === 'left' || side === 'right') && v === h - 1 && w > 5 && (f === 3 || u === 0)) return null;
  return plate(seed, middle)(u, v, w, h, side, at);
};
/** The same shell where it is old and stained: from bone at the top to the flesh under it. */
export const stained = (seed, from, to) => (u, v, w, h, side, at) => {
  const low = (from - at[1]) / (from - to) + (cloud(u / 2, v / 2, seed + 7) - 0.5) * 0.5;
  return side === 'down' || low > 0.7 ? meat(seed, 2.6)(u, v, w, h, side, at) : plate(seed, low > 0.5 ? 3 : 3.8)(u, v, w, h, side, at);
};
/** Flesh with folds that run around the body. */
export const meat = (seed, middle = 3) => (u, v, w, h, side, at) => {
  const fold = upright(side) && (v + (hash(u >> 2, 0, seed) > 0.5 ? 1 : 0)) % 4 === 3 ? -0.45 : 0;
  return ink('flesh', middle + shade(seed)(u, v, w, h, side, at) + fold);
};
/** The shell of a leg: dark at the body and lighter towards the foot. */
export const limb = (seed, middle = 1.8) => (u, v, w, h, side, at) => ink('bone', middle + shade(seed, 0.4, 0.9)(u, v, w, h, side, at));
/** Skin that is stretched thin: pale on top, bruised where it hangs, with a crease at both ends of a segment. */
export const taut = (seed, middle = 4) => (u, v, w, h, side, at) => {
  const end = side === 'left' || side === 'right' ? u === 0 || u === w - 1 : side === 'up' ? v === 0 || v === h - 1 : false;
  return ink('skin', middle + shade(seed, 2.4, 0.8)(u, v, w, h, side, at) - (end ? 0.6 : 0));
};
/** A gland full of acid: light in the middle, darker towards its edges, with a few strands of skin over it. */
export const gland = (seed, glow = 13, strands = true) => (u, v, w, h, side, at) => {
  const [a, b] = [(u + 0.5) / w - 0.5, (v + 0.5) / h - 0.5];
  if (strands && (side === 'left' || side === 'right') && w > 6 && (u === 2 || u === w - 4) && hash(u, v, seed) > 0.15) return ink('skin', 1.4 + shade(seed)(u, v, w, h, side, at) * 0.5);
  return ink('acid', 4.1 - 6.5 * (a * a + b * b) + (cloud(u / 2.4, v / 2.4, seed) - 0.5) * 1.1 - (side === 'down' ? 1 : 0), glow);
};
export const flat = (ramp, step, glow = 0) => () => ink(ramp, step, glow);
/** A claw, a tooth or a horn: dark at its root and pale at its end. `along` is 0 at the root and 1 at the end. */
export const spine = (seed, along, root = 1.6) => (u, v, w, h, side, at) => ink('bone', root + clamp(along(at)) * (5.2 - root) + shade(seed, 0, 0.6)(u, v, w, h, side, at) * 0.8);
export const down = (root, tip) => ([, y]) => (root - y) / (root - tip);
export const ahead = (root, tip) => ([, , z]) => (z - root) / (tip - root);
export const mirror = (draw, w) => (u, v, ...rest) => draw(w - 1 - u, v, ...rest);

/* --------------------------------------------------------------- bones */

/** Lets a paint see a whole side of a box although it draws only a part of it. */
const whole = (paint, from, to) => paint && ((u, v, w, h, side, at) => {
  const size = [0, 1, 2].map((k) => Math.max(1, Math.round(to[k] - from[k])));
  const [x, y, z] = [Math.floor(at[0] - from[0]), Math.floor(to[1] - at[1]), Math.floor(at[2] - from[2])];
  return side === 'up' || side === 'down' ? paint(x, z, size[0], size[2], side, at) : side === 'left' || side === 'right' ? paint(z, y, size[2], size[1], side, at) : paint(x, y, size[0], size[1], side, at);
});
/** A box of any size: a face has at most 16 pixels, so a bigger one is put together from parts. */
export function bulk(bone, from, to, paint, skip = []) {
  const cuts = [0, 1, 2].map((k) => {
    const n = Math.ceil((to[k] - from[k]) / 16);
    return Array.from({ length: n + 1 }, (_, i) => (i === n ? to[k] : from[k] + Math.round(((to[k] - from[k]) * i) / n)));
  });
  const [xs, ys, zs] = cuts;
  for (let i = 0; i < xs.length - 1; i++)
    for (let j = 0; j < ys.length - 1; j++)
      for (let k = 0; k < zs.length - 1; k++) {
        const outside = { up: j === ys.length - 2, down: j === 0, left: i === xs.length - 2, right: i === 0, front: k === zs.length - 2, back: k === 0 };
        const each = Object.fromEntries(Object.entries(outside).map(([side, on]) => [side, on && !skip.includes(side) ? whole(typeof paint === 'function' ? paint : (paint[side] ?? paint.rest), from, to) : null]));
        if (Object.values(each).some(Boolean)) bone.box([xs[i], ys[j], zs[k]], [xs[i + 1], ys[j + 1], zs[k + 1]], { ...each, rest: null });
      }
  return bone;
}

/** Turns a point into the frame of a body that is moved and turned around its pivot. */
const inside = ([x, y, z], [mx, my, mz], [a, b, c], [px, py, pz]) => {
  let [p, q, r] = [x - px - mx, y - py - my, z - pz - mz];
  const turn = (u, v, angle) => [u * Math.cos(angle) + v * Math.sin(angle), v * Math.cos(angle) - u * Math.sin(angle)];
  [p, q] = turn(p, q, c * RAD);
  [r, p] = turn(r, p, b * RAD);
  [q, r] = turn(q, r, a * RAD);
  return [p + px, q + py, r + pz];
};
/**
 * Legs with a knee. `hips` and `feet` are points by name, `thigh` and `shin` the lengths of the two parts. A thigh is
 * modelled pointing forward and a shin hanging down from its end; the pose turns both so that the foot stands on its point.
 */
export class Legs {
  constructor({ parent = 'core', pivot, hips, feet, thigh, shin }) {
    Object.assign(this, { parent, pivot, hips, feet, thigh, shin });
  }
  /** `parts` are the boxes of a shin from the knee down, `[width, length]`; `upper` paints the thigh. */
  build(rig, { wide, upper, parts, seed = 90, rise = 1 }) {
    for (const [name, [x, y, z]] of Object.entries(this.hips)) {
      const r = wide / 2;
      rig.bone('thigh_' + name, this.parent, [x, y, z]).box([x - r, y - r, z - r], [x + r, y + r, z + this.thigh], upper);
      const shin = rig.bone('shin_' + name, 'thigh_' + name, [x, y, z + this.thigh]);
      let top = y + rise;
      const tip = y - this.shin;
      parts.forEach(([w, h], i) => {
        const low = i === parts.length - 1 ? tip : top - h;
        const paint = spine(seed + i, ([, at]) => ((y + rise - at) / (y + rise - tip)) ** 2.4, 1.7);
        shin.box([x - w / 2, low, z + this.thigh - w / 2], [x + w / 2, top, z + this.thigh + w / 2], i ? { up: null, rest: paint } : paint);
        top = low;
      });
    }
    return this;
  }
  /** The turns of all legs while the body is moved and turned. `step` moves single feet, `spread` sets them wider. */
  pose(move = [0, 0, 0], turn = [0, 0, 0], step = {}, spread = 1) {
    const out = {};
    for (const [name, hip] of Object.entries(this.hips)) {
      const [fx, fy, fz] = this.feet[name];
      const [sx, sy, sz] = step[name] ?? [0, 0, 0];
      const [x, y, z] = inside([fx * spread + sx, fy + sy, fz * spread + sz], move, turn, this.pivot);
      const [dx, dy, dz] = [x - hip[0], y - hip[1], z - hip[2]];
      const flatWay = Math.hypot(dx, dz);
      const whole = Math.hypot(flatWay, dy);
      const far = clamp(whole, Math.abs(this.shin - this.thigh) + 0.1, this.shin + this.thigh - 0.1);
      const up = Math.atan2(dy, flatWay) + Math.acos(clamp((this.thigh ** 2 + far ** 2 - this.shin ** 2) / (2 * this.thigh * far), -1));
      const lean = Math.atan2((flatWay * far) / whole - Math.cos(up) * this.thigh, Math.sin(up) * this.thigh - (dy * far) / whole);
      out['thigh_' + name] = [-up / RAD, Math.atan2(dx, dz) / RAD, 0];
      out['shin_' + name] = [(up - lean) / RAD, 0, 0];
    }
    return out;
  }
  /** A step of the walk: `late` says when each foot goes. Feet slide back on the ground and swing forward in the air. */
  gait(t, period, long, high, late) {
    return Object.fromEntries(
      Object.entries(late).map(([name, l]) => {
        const f = (((t / period + l) % 1) + 1) % 1;
        return [name, f < 0.5 ? [0, 0, long * (0.5 - 2 * f)] : [0, high * Math.sin((f - 0.5) * 2 * Math.PI), long * (smooth((f - 0.5) * 2) - 0.5)]];
      }),
    );
  }
}

/* --------------------------------------------------------------- moves */

const STEP = 0.05;
export const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
export const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
/** 0 before `from`, 1 after `to`. */
export const over = (t, from, to) => smooth((t - from) / (to - from));
/** Up and down again. */
export const bump = (t, from, to) => over(t, from, (from + to) / 2) - over(t, (from + to) / 2, to);
export const mix = (a, b, f) => a + (b - a) * f;
/** The heart of the nest: two beats and a rest in 1.6 seconds, like the blocks. */
export const heart = (t) => {
  const f = (((t / 1.6) % 1) + 1) % 1;
  return bump(f, 0.28, 0.5) + 0.7 * bump(f, 0.55, 0.8);
};

/** Writes a creature. `poses` are `{ clip: [seconds, loops, (t) => { turn, move, size }] }`. */
export function hatch(id, rig, poses, { skins = { default: {} }, ...rest } = {}) {
  const clips = Object.fromEntries(
    Object.entries(poses).map(([name, [seconds, loop, pose]]) => {
      const n = Math.round(seconds / STEP);
      const keys = Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), { turn: {}, move: {}, size: {}, ...pose(i * STEP) }]);
      return [name, clip(rig, loop, keys)];
    }),
  );
  save({
    id,
    rig,
    skins: Object.fromEntries(Object.entries(skins).map(([name, skin]) => [name, ramps(Object.fromEntries(Object.entries({ ...COMMON, ...skin }).map(([k, ramp]) => [k, finer(ramp)])))])),
    clips,
    source: `mods/deepwild/design/brood-warrens/${id.replace('brood_', '')}.mjs`,
    ...rest,
    code: new URL('src/models/', mod),
    assets: new URL('assets/deepwild/', mod),
  });
}
export { Rig, clamp, hash, patch };
