// Echo ice and the crystal lamp.
import { hash, ink, ramps } from '../../../../shared/mobs/rig.mjs';
import { kit, swell } from '../kit.mjs';
import { COLOURS } from './palette.mjs';

const assets = new URL('../../mod/assets/deepwild/', import.meta.url);
export const { PIXELS, tile } = kit(assets, ramps(COLOURS));

/** Streaks that rise to the right, the way they do in packed ice. */
const grain = (u, v, seed) => 0.65 * swell((u + v) % 16, (u - v + 16) % 16, seed, 8, 2) + 0.35 * swell(u, v, seed + 1);
const edge = (u, v) => Math.min(u, v, 15 - u, 15 - v);

/* ------------------------------------------------------------ echo ice */

// One step darker than blue ice. The tiles share their outer pixels, so any of them can stand next to any other.
const SHARED = 100;
const calm = (seed) => (u, v) => {
  const own = Math.min(1, edge(u, v) / 3);
  // Without a dark or a light line along the seam.
  const seam = 0.5 + (grain(u, v, SHARED) - 0.5) * 0.6;
  const n = seam * (1 - own) + grain(u, v, seed) * own;
  return ink('echo', n > 0.75 ? 5 : n > 0.65 ? 4 : n > 0.5 ? 3 : n > 0.34 ? 2 : n > 0.24 ? 1 : 0);
};
tile('echo_ice', calm(110));
tile('echo_ice_deep', calm(120));
/** Where a sound froze: waves that run through the ice along its grain, brightest in the middle. */
const waves = (seed, [x, y], radii) => {
  const under = calm(seed);
  return (u, v) => {
    const far = Math.hypot(u - x, y - v);
    const off = Math.abs((Math.atan2(y - v, u - x) / Math.PI) * 180 - 45);
    const wave = radii.findIndex((r) => Math.abs(far - r) < 0.55);
    const wide = 30 - wave * 3;
    if (wave < 0 || off > wide) return under(u, v);
    return ink('echo', off < wide * 0.45 ? 6 : 5);
  };
};
tile('echo_ice_ring', waves(130, [0, 15], [6.4, 10.2, 14]));

/* ---------------------------------------------------------------- lamp */

// A light inside a block of ordinary ice. The tile of the ice has an opening, and the light is drawn under it.
tile('ice_crystal_lamp', (u, v) => {
  const [x, y] = [Math.abs(u - 7.5), Math.abs(v - 7.5)];
  // A round opening with a frosted edge.
  if (Math.hypot(x, y) < 5.9 + hash(u, v, 143) * 1.3) return null;
  const n = grain(u, v, 140);
  return ink('lamp', n > 0.62 ? 3 : n > 0.4 ? 2 : 1);
});
/** White in the middle, and fading into the ice around it. */
tile('ice_crystal_lamp_core', (u, v) => {
  const [x, y] = [Math.abs(u - 7.5), Math.abs(v - 7.5)];
  const far = 0.65 * Math.hypot(x, y) + 0.35 * Math.max(x, y) + (grain(u, v, 153) - 0.5) * 1.5;
  return ink('lamp', far < 2.5 ? 5 : far < 4 ? 4 : far < 5.6 ? 3 : 2);
});
