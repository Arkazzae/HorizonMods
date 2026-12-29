// Tools for plants that are drawn by a script: tiles of 16 pixels and block models made of boxes and cards. One pixel is
// one sixteenth of a block.
import { encodePng } from '../../furnitureanddecor/design/lib/png.mjs';
import { clamp, hash, put } from '../../../shared/mobs/rig.mjs';

const RAD = Math.PI / 180;

/** Draws tiles and writes models into the folder `assets`. `ramps` are the colours by name. */
export function kit(assets, ramps) {
  /** The pixels of every tile, for a preview. */
  const PIXELS = {};
  /** `draw` gives an ink or null for the pixel (u, v), v down. An ink with `alpha` is see-through. */
  const tile = (name, draw) => {
    const px = Buffer.alloc(16 * 16 * 4);
    for (let v = 0; v < 16; v++)
      for (let u = 0; u < 16; u++) {
        const c = draw(u, v);
        if (c) px.writeUInt32BE(ramps[c.ramp][clamp(c.step, 0, ramps[c.ramp].length - 1)] * 256 + (c.alpha ?? 255), (v * 16 + u) * 4);
      }
    PIXELS[name] = px;
    put(assets, `textures/block/${name}.png`, encodePng(16, 16, px));
  };
  /** Writes a model. Its faces use the tile `picture` unless they name another one. */
  const shape = (name, picture, elements) => {
    const others = new Set(elements.flatMap((e) => Object.values(e.faces).map((f) => f.texture.slice(1))).filter((t) => t !== 'all'));
    const textures = { particle: 'deepwild:block/' + picture, all: 'deepwild:block/' + picture };
    for (const other of others) textures[other] = 'deepwild:block/' + other;
    put(assets, `models/block/${name}.json`, JSON.stringify({ ambientocclusion: false, textures, elements }, null, 2) + '\n');
    return elements;
  };
  return { PIXELS, tile, shape };
}

/** Smooth noise that repeats after 16 pixels, 0 to 1. `cells` and `rows` are how many bumps fit in a tile. */
export const swell = (u, v, seed, cells = 4, rows = cells) => {
  const [x, y] = [(u * cells) / 16, (v * rows) / 16];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const at = (a, b) => hash((a + cells) % cells, (b + rows) % rows, seed);
  const [s, t] = [x - i, y - j].map((f) => f * f * (3 - 2 * f));
  return (at(i, j) * (1 - s) + at(i + 1, j) * s) * (1 - t) + (at(i, j + 1) * (1 - s) + at(i + 1, j + 1) * s) * t;
};

/** A picture on a tile: where it is, and what is drawn there. */
export const on = (parts) => (u, v) => {
  for (const [x, y, w, h, draw] of parts) if (u >= x && v >= y && u < x + w && v < y + h) return draw(u - x, v - y, w, h);
  return null;
};
/** A box with one window of the tile for its sides, its top and its bottom. `turn` is `[origin, { x, y, z }]`. */
export const box = (from, to, { side, up, down }, { turn, glow, tile = 'all' } = {}) => ({
  from,
  to,
  ...(turn && { rotation: { origin: turn[0], ...{ x: 0, y: 0, z: 0 }, ...turn[1] } }),
  ...(glow && { light_emission: glow, shade_direction_override: 'up' }),
  faces: Object.fromEntries(
    Object.entries({ up, down, north: side, south: side, west: side, east: side })
      .filter(([, w]) => w)
      .map(([name, [x, y, w, h]]) => [name, { uv: [x, y, x + w, y + h], texture: '#' + tile }]),
  ),
});
/** An upright picture seen from both sides. */
export const card = ([x, y, z], [u, v, w, h], turn, glow, tile = 'all') => ({
  from: [x - w / 2, y, z],
  to: [x + w / 2, y + h, z],
  rotation: { origin: [x, y, z], x: 0, y: 0, z: 0, ...turn },
  shade_direction_override: 'up',
  ...(glow && { light_emission: glow }),
  faces: {
    south: { uv: [u, v, u + w, v + h], texture: '#' + tile },
    north: { uv: [u + w, v, u, v + h], texture: '#' + tile },
  },
});
export const around = (n, make, from = 0) => Array.from({ length: n }, (_, i) => make(from + (360 / n) * i, i)).flat();
/**
 * A leaf that bends. It starts at `foot` and grows towards `yaw`; `tilts` are the angles from straight up of its parts,
 * from the root to the tip, and `heights` how many rows of the picture each part has.
 */
export function bend(foot, [u, v, w], yaw, heights, tilts, glow) {
  let at = foot;
  let row = v + heights.reduce((a, b) => a + b, 0);
  return heights.map((h, i) => {
    row -= h;
    const part = card(at, [u, row, w, h], { x: tilts[i], y: yaw }, glow);
    const out = Math.sin(tilts[i] * RAD) * h;
    at = [at[0] + Math.sin(yaw * RAD) * out, at[1] + Math.cos(tilts[i] * RAD) * h, at[2] + Math.cos(yaw * RAD) * out];
    return part;
  });
}
/** The point at a distance from the middle of a block. */
export const off = (yaw, far, y) => [8 + Math.sin(yaw * RAD) * far, y, 8 + Math.cos(yaw * RAD) * far];

/** Draws square pictures from rows of letters, with `ink` as the colour of each letter. A dot is empty, and a colour with eight digits lets light through. */
export const painter = (ink) => (art) => {
  const rows = art.trim().split('\n');
  const size = rows.length;
  const px = Buffer.alloc(size * size * 4);
  rows.forEach((row, y) => {
    if (row.length !== size) throw new Error(`row ${y} has ${row.length} of ${size} pixels: ${row}`);
    [...row].forEach((letter, x) => {
      if (letter === '.') return;
      if (!ink[letter]) throw new Error('no ink ' + letter);
      px.writeUInt32BE(parseInt(ink[letter].padEnd(8, 'f'), 16), (y * size + x) * 4);
    });
  });
  return encodePng(size, size, px);
};
