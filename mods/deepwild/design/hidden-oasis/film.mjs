// Clips drawn by a formula: a pose for every twentieth of a second.
import { clamp, clip } from '../../../../shared/mobs/rig.mjs';

const STEP = 0.05;
export const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
export const over = (t, from, to) => smooth((t - from) / (to - from));
/** Up at `from`, down again at `to`, with `ease` seconds for each. */
export const during = (t, from, to, ease = 0.2) => over(t, from, from + ease) - over(t, to - ease, to);
export const show = (on) => (on ? [1, 1, 1] : [0, 0, 0]);
/** `posed` turns a few numbers into `{ turn, move, size }`; `pose` gives those numbers for a moment. */
export const filmed = (posed) => (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
