// Clips drawn by a formula: a pose for every twentieth of a second.
import { clamp, clip, put, save } from '../../../../shared/mobs/rig.mjs';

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

/** The mod, and the preview. */
export const [mod, dist] = ['../../mod/', '../../../../dist/storm-caves/'].map((path) => new URL(path, import.meta.url));
/** Writes a mob into these places, with its clips made for its bones. */
export function cast(places, clips, { rig, ...mob }) {
  const made = Object.fromEntries(Object.entries(clips).map(([name, make]) => [name, make(rig)]));
  for (const place of places) save({ ...mob, rig, clips: made, code: new URL('src/models/', place), assets: new URL('assets/deepwild/', place) });
}
/** An item in a loot table, so many of it. */
export const some = (name, min, max = min) => ({ type: 'minecraft:item', name, modifier: [{ type: 'minecraft:set_count', count: min === max ? min : { type: 'minecraft:uniform', min, max } }] });
/** What a mob leaves. Every pool is a list of entries, or `{ rolls, entries }`. */
export function loot(path, type, ...pools) {
  const table = { type, pools: pools.map((pool) => (Array.isArray(pool) ? { rolls: 1, entries: pool } : pool)) };
  put(mod, `data/deepwild/loot_table/${path}.json`, JSON.stringify(table, null, 2) + '\n');
}
