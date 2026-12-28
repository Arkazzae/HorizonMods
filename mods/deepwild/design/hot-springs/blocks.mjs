// The ground of Hot Springs: travertine in layers, mats and films that show how hot the water is, and drips under a lip.
// Every texture is 16 pixels wide and repeats without a seam.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { clamp, hash, ink, put, ramps } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

const assets = new URL('../../../../dist/hot-springs/assets/deepwild/', import.meta.url);
const INK = ramps({ ...COMMON, mud: '3b322e 54483f 6d5f52 877868 a39581 beb29c', vent: '3a1710 b4501d ffb347' });

/** The pixels of every tile, for the preview. */
export const PIXELS = {};
/** Draws a tile. `draw` gives an ink or null for the pixel (u, v), v down. */
export function tile(name, draw) {
  const px = Buffer.alloc(16 * 16 * 4);
  for (let v = 0; v < 16; v++)
    for (let u = 0; u < 16; u++) {
      const c = draw(u, v);
      if (c) px.writeUInt32BE(INK[c.ramp][clamp(c.step, 0, INK[c.ramp].length - 1)] * 256 + 255, (v * 16 + u) * 4);
    }
  PIXELS[name] = px;
  put(assets, `textures/block/${name}.png`, encodePng(16, 16, px));
}
/** Smooth noise that repeats after 16 pixels, 0 to 1. `cells` is how many bumps fit in a tile. */
export const swell = (u, v, seed, cells = 4) => {
  const [x, y] = [(u * cells) / 16, (v * cells) / 16];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const at = (a, b) => hash((a + cells) % cells, (b + cells) % cells, seed);
  const [s, t] = [x - i, y - j].map((f) => f * f * (3 - 2 * f));
  return (at(i, j) * (1 - s) + at(i + 1, j) * s) * (1 - t) + (at(i, j + 1) * (1 - s) + at(i + 1, j + 1) * s) * t;
};

/** A mat of small living things: wavy bands, and here and there a bubble. */
const mat = (ramp, seed, low = 2) => (u, v) => {
  const n = swell(u, v, seed) + 0.35 * swell(u, v, seed + 1, 8);
  const band = Math.floor(n * 7) % 3;
  if (hash(u, v, seed + 2) > 0.975) return ink(ramp, 5);
  return ink(ramp, low + band - (hash(u >> 1, v, seed + 3) > 0.88 ? 1 : 0));
};
// Steps of the layers from the top of a block down.
const LAYERS = [5, 4, 4, 3, 4, 5, 4, 3, 3, 4, 4, 5, 3, 2, 3, 4];
const STAINS = { 4: 5, 5: 2, 12: 3 };

tile('travertine', (u, v) => {
  const n = swell(u, v, 5) + 0.3 * swell(u, v, 6, 8);
  return ink('crust', hash(u, v, 7) > 0.97 ? 2 : n > 0.8 ? 5 : n < 0.42 ? 3 : 4);
});
tile('travertine_side', (u, v) => {
  const row = (v + Math.round(Math.sin((u / 16) * 2 * Math.PI) * 0.9) + 16) % 16;
  if (v < (STAINS[u] ?? 0)) return ink('ochre', v > STAINS[u] - 3 ? 5 : 4);
  return ink('crust', LAYERS[row] - (hash(u >> 1, v, 9) > 0.86 ? 1 : 0));
});
tile('rust_mat', mat('rust', 20));
tile('ochre_mat', mat('ochre', 30));
tile('algae_mat', mat('algae', 40));
tile('sinter', mat('sinter', 50, 3));
tile('boiling_mud', mat('mud', 60, 1));
tile('travertine_drips', (u, v) => {
  const long = 3 + Math.floor(hash(u, 0, 12) * 5) + (hash(u >> 1, 1, 13) > 0.7 ? 4 : 0);
  if (v >= long) return null;
  return v === long - 1 && long > 8 ? ink('ochre', 4) : ink('crust', v < 2 ? 5 : hash(u, 2, 14) > 0.5 ? 4 : 3);
});
// What floats on a pool. Water has one colour in a whole biome, so the films give it its rings. They are drawn like the
// flat plants of the game: a few small, flat shapes of solid pixels with a dark edge. The digits are steps of the ramp.
const PADS = {
  big: ['..111..', '.133311', '1343331', '1333321', '1323331', '.11331.', '...11..'],
  long: ['.111...', '133311.', '1343331', '.133231', '..1111.'],
  round: ['.111.', '13341', '13331', '.1231', '..11.'],
  small: ['.11.', '1331', '1321', '.1..'],
  dot: ['33', '32'],
  bud: ['.3.', '331', '.1.'],
  plate: ['.554.', '55443', '.4433', '..33.'],
  chip: ['54.', '543', '.33'],
  crumb: ['54', '43'],
};
const FILMS = {
  rust: ['rust', [['big', 1, 1], ['round', 10, 3], ['long', 7, 10], ['small', 1, 11], ['dot', 13, 0], ['dot', 5, 9]]],
  ochre: ['ochre', [['long', 1, 2], ['big', 8, 7], ['round', 10, 0], ['small', 3, 9], ['dot', 1, 14], ['dot', 7, 14]]],
  algae: ['algae', [['round', 1, 1], ['small', 9, 1], ['round', 9, 8], ['small', 2, 9], ['bud', 6, 6], ['bud', 13, 4], ['dot', 6, 13], ['dot', 14, 14]]],
  // Scalding water is too hot for anything alive. Thin plates of white stone float on it instead.
  azure: ['sinter', [['plate', 2, 3], ['chip', 10, 9], ['crumb', 11, 2], ['crumb', 4, 12]]],
};
export const FLOATS = Object.keys(FILMS).map((name) => name + '_film');
for (const [name, [ramp, pads]] of Object.entries(FILMS))
  tile(name + '_film', (u, v) => {
    const step = pads.map(([pad, x, y]) => PADS[pad][v - y]?.[u - x]).find((c) => c && c !== '.');
    return step ? ink(ramp, +step) : null;
  });

// Pointed travertine has the parts of pointed dripstone, so it grows out of a roof or a floor in the same way. Every row
// is a layer of its own with a ragged edge, lit from the left.
const PROFILES = {
  base: (v) => 14 - Math.floor(v / 9),
  middle: () => 12,
  frustum: (v) => 12 - Math.floor(v / 3.6),
  tip: (v) => (v > 11 ? 0 : Math.max(2, 8 - Math.floor(v / 1.7))),
  tip_merge: (v) => 8 - Math.floor(v / 2.9),
};
export const POINTED = Object.keys(PROFILES);
for (const [i, part] of POINTED.entries())
  for (const way of ['down', 'up'])
    tile(`pointed_travertine_${way}_${part}`, (u, y) => {
      const v = way === 'down' ? y : 15 - y;
      const wide = PROFILES[part](v);
      if (!wide) return null;
      const seed = 70 + i * 4 + (way === 'up' ? 2 : 0);
      // Neighbouring parts meet at full width. Between them each edge steps in and out in runs of two to four rows.
      const worn = (side) => (v === 0 || v === 15 || wide < 5 || hash(Math.floor((v + side) / 3), side, seed) < 0.55 ? 0 : 1);
      const from = Math.floor(8 - wide / 2) + worn(1);
      const to = Math.ceil(8 + wide / 2) - worn(2);
      if (u < from || u >= to) return null;
      const across = (u - from) / (to - from) + 0.26 * (hash(u >> 2, v, seed + 1) - 0.5);
      // The long parts repeat, so only the ends have a stain.
      if ((part === 'tip' || part === 'frustum') && hash(v, 3, seed) > 0.9 && across < 0.4) return ink('ochre', 4);
      return ink('crust', across < 0.16 ? 3 : across < 0.42 ? 4 : across < 0.6 ? 3 : across < 0.82 ? 2 : 1);
    });

// The mouth of a geyser: white crust that rises around a hole, with a glow far down.
tile('geyser', (u, v) => {
  const out = Math.hypot(u - 7.5, v - 7.5) + 1.5 * (swell(u, v, 90) - 0.5);
  if (out < 1.7) return ink('vent', 1);
  if (out < 3) return ink('vent', 0);
  if (out < 4) return ink('sinter', 1);
  if (out < 5.2) return ink('sinter', 5);
  return ink(out < 6.6 ? 'sinter' : 'crust', hash(u >> 1, v >> 1, 91) > 0.6 ? 4 : 3);
});
