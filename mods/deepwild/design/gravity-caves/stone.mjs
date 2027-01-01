// The foreign rock as paint for models.
import { clamp, hash, ink } from '../../../../shared/mobs/rig.mjs';
import { DENTS } from './blocks.mjs';

const AXIS = { up: 1, down: -1, front: 0, back: -1, left: 0, right: 0 };
/** Mobs are made of the very rock that lies around them: every side shows a piece of the picture of the block. */
export const stone = (base = 2) => (u, v, w, h, side) => {
  const [x, y] = [0, 1].map((k) => Math.floor(hash(w * 5 + k, h * 3 + side.length, side.charCodeAt(0)) * 16));
  return ink('stone', clamp(+DENTS[0][(v + y) % 16][(u + x) % 16] + base - 1 + AXIS[side] + (v === 0 && side !== 'down' ? 1 : 0), 0, 6));
};
/** The side that looks at whatever holds the pieces together: dark, with a few grains of dust on it. */
export const inner = (u, v, w, h) => (u % (w - 1) && v % (h - 1) && hash(u, v, w + h) > 0.55 ? ink('light', hash(u, v, 9) > 0.6 ? 1 : 0) : ink('stone', hash(u >> 1, v, 4) > 0.5 ? 1 : 0));
/** Digits for the rock, letters for the dust on it. The dust hardly shines. */
export const KEY = { ...Object.fromEntries([...'0123456'].map((d) => [d, ink('stone', +d)])), a: ink('light', 1), b: ink('light', 2, 5), c: ink('light', 3, 9) };
