// Creatures that the game puts together in code. Their models are loose parts, so the wiki lays them out the way
// `scolopendra/draw.rs` and `gravity/legs.rs` of Deepwild do, and writes down one round of their walk as a clip.
const { sin, cos, hypot, atan2, asin, sqrt, max, min, PI } = Math;
const add = (a, b, k = 1) => a.map((v, i) => v + b[i] * k);
const sub = (a, b) => add(a, b, -1);
const dot = (a, b) => a.reduce((n, v, i) => n + v * b[i], 0);
const cross = ([a, b, c], [x, y, z]) => [b * z - c * y, c * x - a * z, a * y - b * x];
const unit = (v) => v.map((n) => n / (hypot(...v) || 1));
const rad = (v) => v.map((n) => (n * PI) / 180);
const fine = (v) => v.map((n) => +n.toFixed(4));
const FRAMES = 16;
/** Keys of a clip from a function of the time, as the difference from how the bone rests. */
const keys = (length, at) => Array.from({ length: FRAMES + 1 }, (_, i) => [+((i / FRAMES) * length).toFixed(3), ...fine(at(i / FRAMES))]);

/* ------------------------------------------------- Crystal Scolopendra */

const RINGS = 20;
const NECK = 5;
const RING = 9;
function dice(a, b) {
  let n = Math.imul(a * 7919 + b * 104729, 0x9e3779b9);
  n = Math.imul((n << 11) | (n >>> 21), 0x85ebca6b);
  return ((n ^ (n >>> 13)) >>> 0) / 4294967295;
}
/** The head, twenty rings and a tail on a winding line. */
export function scolopendra(head, ring, tail) {
  const out = { textures: [], faces: [], bones: [], looks: head.looks.map(({ name }) => ({ name })), clips: [], scale: 1 };
  const starts = [head, ring, tail].map((part, kind) => {
    const first = out.textures.length;
    out.textures.push(...part.textures);
    part.looks.forEach((look, i) => Object.assign(out.looks[i], { ['skin' + kind]: first + look.skin, ['glow' + kind]: look.glow === null ? null : first + look.glow }));
    return first;
  });
  const tracks = [];
  const length = 1.6;
  let [at, way] = [[0, 0, 0], 0];
  for (let i = 0; i < RINGS + 2; i++) {
    const kind = i === 0 ? 0 : i <= RINGS ? 1 : 2;
    const part = [head, ring, tail][kind];
    const n = i - 1;
    if (i) at = add(at, [sin(way), 0, cos(way)], -(i === 1 ? NECK : RING));
    way = 0.95 * sin((i / RINGS) * PI * 2.1);
    const holder = out.bones.push({ parent: -1, turn: [0, way, 0], at }) - 1;
    const size = min(1, 0.4 + 0.15 * min(n, RINGS - 1 - n)) * (0.62 + 0.45 * dice(n, 3));
    const gems = [n % 3 === 1 || dice(n, 8) > 0.86 ? size : 0, n % 3 === 2 || dice(n, 5) > 0.7 ? size * 0.85 : 0, n % 3 === 0 || dice(n, 6) > 0.6 ? size * 0.8 : 0];
    const index = new Map();
    part.bones.forEach((b, k) => {
      const gem = kind === 1 && b.name.match(/^gem_(\d)[ab]$/)?.[1];
      const grown = gem ? gems[gem] : kind === 0 && /^gem[ab]$/.test(b.name) ? 0.8 : 1;
      index.set(b.name, out.bones.push({ ...b, parent: holder + 1 + (b.parent < 0 ? -1 : b.parent), ...(grown !== 1 && { size: grown }), ...(!grown && { hidden: true }) }) - 1);
      out.faces.push(...part.faces.filter((f) => f.bone === k && grown).map((f) => ({ ...f, bone: holder + 1 + k, t: typeof f.t === 'string' ? f.t + kind : f.t + starts[kind] })));
    });
    const move = (bone, turn) => index.has(bone) && tracks.push([index.get(bone), 'r', keys(length, (t) => rad(turn(t * 2 * PI)))]);
    for (const [name, side, k] of [['l', 1, 0], ['r', -1, 1.7]]) {
      if (kind === 0) {
        for (let j = 0; j < 4; j++)
          move(`feel_${name}${j}`, (t) => (j ? [13 * sin(t - j * 0.9 + k * 2.3), side * 12 * sin(t - j * 0.8 + k * 2.3), 0] : [17 * sin(t + k * 2.3), side * 15 * sin(t + k * 2.3), 0]));
        continue;
      }
      const last = kind === 2;
      const phase = (t) => t + n * 0.66 + (side < 0 ? PI : 0);
      const lift = (t) => max(0, cos(phase(t))) * 17;
      move(`leg_${name}_1`, (t) => [0, -side * sin(phase(t)) * 23 * (last ? 0.35 : 1) + (last ? side * 52 : 0), side * lift(t) - (last ? side * 8 : 0)]);
      move(`leg_${name}_2`, (t) => [0, 0, -side * lift(t) * 0.5]);
    }
  }
  out.clips.push({ name: 'walk', loop: true, length, tracks });
  return out;
}

/* --------------------------------------------------------- Ring Keeper */

const HIPS = [[6.5, 4.5], [7, 1.5], [7, -1.5], [6.5, -4.5]];
const SPREAD = [[34, 29], [70, 27], [108, 27], [146, 30]];
const [HIP, THIGH, SHIN, FOOT] = [7, 17, 20, 11.5];
const HIGH = 13;
const UP = [0, 1, 0];
/** A piece of a leg between two points: where it begins and how it turns. */
function along(from, to, over) {
  const z = unit(sub(to, from));
  const side = cross(over, z);
  const x = unit(hypot(...side) < 0.05 ? cross([0, 0, 1], z) : side);
  const y = cross(z, x);
  return { at: from, turn: [atan2(y[2], z[2]), asin(max(-1, min(1, -x[2]))), atan2(x[1], x[0])] };
}
function leg(i, reach, high) {
  const side = i < 4 ? 1 : -1;
  const [x, z] = HIPS[i % 4];
  const [angle, far] = SPREAD[i % 4];
  const hip = [side * x, 0, z];
  const [turn] = rad([angle]);
  const foot = add(add(hip, [side * sin(turn), 0, cos(turn)], far), [0, high - HIGH, reach]);
  const flat = ([a, , c]) => unit([a, 0, c]);
  const out = flat(sub(foot, hip));
  const ankle = add(foot, unit(add([0, 1.05, 0], out, -0.3)), FOOT);
  const root = add(hip, unit(add(out, UP, 0.35)), HIP);
  const way = sub(ankle, root);
  const long = hypot(...way);
  const bend = (long * long + THIGH * THIGH - SHIN * SHIN) / (2 * long);
  const ahead = unit(way);
  const pole = unit(add(UP, ahead, -dot(UP, ahead)));
  const knee = long >= THIGH + SHIN - 0.1 ? add(root, way, THIGH / (THIGH + SHIN)) : add(add(root, ahead, bend), pole, sqrt(max(0, THIGH * THIGH - bend * bend)));
  return [along(hip, root, UP), along(root, knee, UP), along(knee, ankle, add(UP, out, 0.4)), along(ankle, foot, out)];
}
/** The body stands on eight legs, and every other leg steps. */
export function keeper(model) {
  const bones = model.bones.map((b) => ({ ...b }));
  const tracks = [];
  const length = 1.1;
  for (let i = 0; i < 8; i++) {
    const half = ((i < 4 ? i : i + 1) % 2) / 2;
    const step = (t) => {
      const way = (t + half) % 1;
      if (way < 0.5) return [7 - 28 * way, 0];
      const k = (way - 0.5) * 2;
      return [-7 + 14 * k * k * (3 - 2 * k), sin(PI * k) * 6.7];
    };
    const still = leg(i, 0, 0);
    ['hip', 'thigh', 'shin', 'foot'].forEach((name, n) => {
      const bone = bones.findIndex((b) => b.name === name + i);
      Object.assign(bones[bone], still[n]);
      const near = (v, k) => v - 2 * PI * Math.round((v - still[n].turn[k]) / (2 * PI));
      tracks.push([bone, 'p', keys(length, (t) => sub(leg(i, ...step(t))[n].at, still[n].at))]);
      tracks.push([bone, 'r', keys(length, (t) => leg(i, ...step(t))[n].turn.map((v, k) => near(v, k) - still[n].turn[k]))]);
    });
  }
  return { ...model, bones, clips: [{ name: 'walk', loop: true, length, tracks }, ...model.clips.filter((c) => c.name !== 'walk')] };
}

/* ------------------------------------------- Glow Bud and Vine Snatcher */

/** The neck in one bow from the leaves on the ground up to the head. The vines around it only come out to grab somebody. */
export function stalk(model) {
  const bones = model.bones.map((b) => ({ ...b }));
  const neck = bones.filter((b) => /^neck\d+$/.test(b.name));
  const points = [[0, 3, 0], [0, 12, -20], [0, 40, -24], [0, 40, -3]];
  const curve = (t) => [0, 1, 2].map((i) => points.reduce((n, p, k) => n + p[i] * [1, 3, 3, 1][k] * (1 - t) ** (3 - k) * t ** k, 0));
  neck.forEach((bone, i) => {
    const [from, to] = [curve(i / neck.length), curve((i + 1) / neck.length)];
    Object.assign(bone, along(from, to, [0, 0.2, -1]), { size: [1, 1, hypot(...sub(to, from)) / 12] });
  });
  for (const bone of bones) if (/^vine/.test(bone.name) && bone.parent < 0) bone.hidden = true;
  return { ...model, bones };
}
