export const round = v => Math.round(v * 1e4) / 1e4 || 0;
export function bounds(boxes) {
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const b of boxes) for (let i = 0; i < 3; i++) { lo[i] = Math.min(lo[i], b[i]); hi[i] = Math.max(hi[i], b[i + 3]); }
  return [...lo, ...hi];
}

/** Turns a point as the game does: around one axis, or around x, then y, then z. */
export function spin(point, { axis, angle, x = 0, y = 0, z = 0, origin }) {
  const p = [...point];
  for (const [i, j, degrees] of axis ? [[...{ x: [1, 2], y: [2, 0], z: [0, 1] }[axis], angle]] : [[1, 2, x], [2, 0, y], [0, 1, z]]) {
    const [s, c] = [Math.sin(degrees * Math.PI / 180), Math.cos(degrees * Math.PI / 180)], [a, b] = [p[i] - origin[i], p[j] - origin[j]];
    p[i] = origin[i] + a * c - b * s;
    p[j] = origin[j] + a * s + b * c;
  }
  return p;
}
/** The box around an element of a model, also when the element is turned. */
export function extent({ from, to, rotation }) {
  if (!rotation) return [...from, ...to];
  const corners = [];
  for (const x of [from[0], to[0]]) for (const y of [from[1], to[1]]) for (const z of [from[2], to[2]]) {
    const p = spin([x, y, z], rotation).map(round);
    corners.push([...p, ...p]);
  }
  return bounds(corners);
}

export function turn(boxes, n) {
  let out = boxes;
  for (let k = 0; k < ((n % 4) + 4) % 4; k++) out = out.map(b => [16 - b[5], b[1], b[0], 16 - b[2], b[4], b[3], ...b.slice(6)]);
  return out;
}
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const inBlocks = boxes => boxes.map(b => b.map(v => round(v / 16)));

/** The same boxes for every horizontal facing, as a shape table for a block declaration. */
export function facingShapes(boxes) {
  const values = {};
  ['south', 'west', 'north', 'east'].forEach((facing, n) => { values[facing] = inBlocks(turn(boxes, n)); });
  return { properties: ['facing'], values, default: values.south };
}
export function rotationMatrix([x, y, z]) { // the order of item displays: X, then Y, then Z in the model's own axes
  const [a, b, c] = [x, y, z].map(v => v * Math.PI / 180), mul = (m, n) => m.map(r => [0, 1, 2].map(j => r[0] * n[0][j] + r[1] * n[1][j] + r[2] * n[2][j]));
  return mul(mul([[1, 0, 0], [0, Math.cos(a), -Math.sin(a)], [0, Math.sin(a), Math.cos(a)]], [[Math.cos(b), 0, Math.sin(b)], [0, 1, 0], [-Math.sin(b), 0, Math.cos(b)]]), [[Math.cos(c), -Math.sin(c), 0], [Math.sin(c), Math.cos(c), 0], [0, 0, 1]]);
}

/** Fits a model of any size into an inventory slot and shows its front. `flat` is for things that hang on a wall. */
export function display(box, flat = false) {
  const rotation = flat ? [8, 24, 0] : [30, 45, 0], m = rotationMatrix(rotation), corners = [];
  for (const x of [box[0], box[3]]) for (const y of [box[1], box[4]]) for (const z of [box[2], box[5]]) corners.push(m.map(r => r[0] * (x - 8) + r[1] * (y - 8) + r[2] * (z - 8)));
  const lo = [0, 1].map(i => Math.min(...corners.map(c => c[i]))), hi = [0, 1].map(i => Math.max(...corners.map(c => c[i])));
  const k = Math.min(1, 15 / Math.max(hi[0] - lo[0], hi[1] - lo[1])), shift = [0, 1].map(i => clamp(-(lo[i] + hi[i]) / 2 * k, -80, 80));
  const w = Math.min(1, 16 / Math.max(box[3] - box[0], box[4] - box[1], box[5] - box[2])), s = v => [v, v, v].map(round);
  return {
    gui: { rotation, translation: [shift[0], shift[1], 0].map(round), scale: s(k) },
    ground: { rotation: [0, 0, 0], translation: [0, 3, 0], scale: s(.25 * w) },
    fixed: { rotation: [0, 180, 0], translation: [0, 0, 0], scale: s(.5 * w) },
    thirdperson_righthand: { rotation: [75, 45, 0], translation: [0, 2.5, 0], scale: s(.375 * w) },
    firstperson_righthand: { rotation: [0, 45, 0], translation: [0, 0, 0], scale: s(.4 * w) },
    firstperson_lefthand: { rotation: [0, 225, 0], translation: [0, 0, 0], scale: s(.4 * w) },
  };
}
