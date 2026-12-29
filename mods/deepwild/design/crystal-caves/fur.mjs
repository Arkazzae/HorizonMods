// The fur, the face and the claws of the Crystal Sloth, for the animal and for the clothes that look like it.
import { fromRows, hash, ink, patch, ramps } from '../../../../shared/mobs/rig.mjs';
import { COLOURS } from './palette.mjs';

/* ------------------------------------------------------------- palettes */

const FUR = {
  fur: '5a4a41 786454 968069 b19b80 cbb698 e2d3b8',
  mask: 'b89a74 d6bb93 ecd8b2 fbefd4',
  dark: '2a2122 453634 604c45',
  claw: 'b09c7c d9c9a6 f5ecd3',
  eye: '120e12 ffffff',
};
export const skins = Object.fromEntries(['violet', 'rose', 'honey'].map((name) => [name, ramps({ ...FUR, gem: COLOURS[name] })]));

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -1, left: 0, right: 0, front: 0, back: -1 };
/** Long hair that falls towards the back of the animal, in strands of uneven length. */
export const hair = (seed, tone = 2) => (u, v, w, h, side) => {
  const flat = side === 'up' || side === 'down';
  const strand = hash(u, (v + Math.floor(hash(u, 9, seed) * 4)) >> 2, seed);
  return ink('fur', tone + SHADE[side] + (strand > 0.72 ? 1 : strand < 0.22 ? -1 : 0) + (!flat && v === 0 ? 1 : 0) - (!flat && v === h - 1 ? 1 : 0));
};
export const fringe = (long, seed) => (u, v) => (v < long[u % long.length] ? ink('fur', v === 0 ? 2 : v === long[u % long.length] - 1 ? 1 : 2 - (hash(u, v, seed) > 0.6 ? 1 : 0)) : null);
// Dark patches run down from the eyes, the nose is small, and the mouth always smiles.
const FACE = [
  '32233223',
  '2bccccb2',
  'addccdda',
  'dddccddd',
  'dsccccsd',
  'bbccccbb',
  '2bbccbb2',
];
export const face = fromRows(FACE, { 2: ink('fur', 2), 3: ink('fur', 3), a: ink('mask', 0), b: ink('mask', 1), c: ink('mask', 2), d: ink('dark', 2), s: ink('dark', 0) });
export const muzzle = fromRows(['cnnc', 'cccc', 'ssss'], { c: ink('mask', 3), n: ink('dark', 0), s: ink('dark', 0) });
export const babyFace = fromRows(['23332', 'abcba', 'ekcke', 'bcncb'], { 2: ink('fur', 3), 3: ink('fur', 4), a: ink('mask', 1), b: ink('mask', 2), c: ink('mask', 3), e: ink('dark', 2), k: ink('eye', 0), n: ink('dark', 0) });
export const pale = (step) => (u, v, w, h, side) => ink('mask', step + (side === 'up' ? 1 : side === 'down' ? -1 : 0));
export const cropped = (seed) => (u, v, w, h, side) => ink('fur', 3 + SHADE[side] + patch(u, v, seed));
export const horn = (u, v, w, h, side) => ink('claw', side === 'down' ? 0 : v < 1 ? 2 : 1);
