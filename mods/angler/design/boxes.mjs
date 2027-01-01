// Parts of the models as boxes of an item model.
import { parts, materialTiles } from './assets.mjs';

export const faces = ['east', 'west', 'up', 'down', 'south', 'north'];
export function boxes(name, dy = 0, rod = false) {
  return parts[name].map(([a, b, uv]) => {
    const pose = ([x, y, z]) => (rod ? [x, (y + dy) * 0.8 - 4, z] : [x, y + dy, z]);
    const box = { from: pose(a), to: pose(b), faces: {} };
    if (rod) box.rotation = { origin: [8, 8, 8], axis: 'z', angle: -45 };
    uv.forEach((v, i) => {
      if (v) box.faces[faces[i]] = { texture: '#' + v[0], uv: v.slice(1, 5), rotation: v[5] || 0 };
    });
    return box;
  });
}
export function box(from, to, tex) {
  return {
    from,
    to,
    faces: Object.fromEntries(faces.map((d) => [d, { texture: '#' + tex, uv: [0, 0, 16, 16] }])),
  };
}
/** Writes the textures of a model below `dir` with `png` and returns their names. */
export function tileSet(o, dir, png) {
  const tex = {};
  for (const [k, t] of Object.entries(materialTiles(o))) {
    png(dir + k, t);
    tex[k] = 'angler:' + dir + k;
  }
  return tex;
}
