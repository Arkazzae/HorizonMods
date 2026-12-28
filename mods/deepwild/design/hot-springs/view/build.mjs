// node view/build.mjs [out.png width height json]: writes dist/hot-springs/preview.html, and a picture of it when asked.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { hash } from '../../../../../shared/mobs/rig.mjs';
import { PIXELS } from '../blocks.mjs';
import { EMBERCUP, HORSETAIL, LILY } from '../plants.mjs';
import '../springback.mjs';
import { packed, page, picture, shoot } from './shoot.mjs';

const dist = new URL('../../../../../dist/hot-springs/', import.meta.url);
// Stand-ins for blocks of the game, and pictures for steam and light. Only the preview uses them.
const grain = (colours, seed) => (u, v) => {
  const n = hash(u >> 1, v >> 1, seed) * 0.6 + hash(u, v, seed + 1) * 0.4;
  return [...colours[Math.floor(n * colours.length)], 255];
};
const rgb = (hex) => hex.split(' ').map((c) => [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16)));
const STANDINS = {
  rock: grain(rgb('4a5059 545b65 5c646f 656d79 6e7682'), 90),
  snow: grain(rgb('dfeaf2 e8f1f7 f0f6fa f7fbfd'), 91),
  snow_side: grain(rgb('c9d8e4 d6e3ec e2ecf3 ecf4f8'), 92),
  blank: () => [255, 255, 255, 255],
  flake: (u, v) => [255, 255, 255, u > 2 && u < 13 && v > 2 && v < 13 ? 255 : 0],
  puff: (u, v) => {
    const far = Math.hypot(u - 7.5, v - 7.5) / 8 + (hash(u >> 1, v >> 1, 94) - 0.5) * 0.3;
    return [255, 255, 255, far > 1 ? 0 : Math.round(255 * (1 - far) ** 0.8)];
  },
  beam: (u) => [255, 255, 255, Math.round(255 * Math.sin(((u + 0.5) / 16) * Math.PI) ** 1.5)],
  fall: (u, v) => [255, 255, 255, hash(u, v >> 2, 95) > 0.25 ? 255 : 150],
};
const names = [...Object.keys(PIXELS), ...Object.keys(STANDINS)];
const atlas = Buffer.alloc(names.length * 16 * 16 * 4);
names.forEach((name, i) => {
  for (let v = 0; v < 16; v++)
    for (let u = 0; u < 16; u++) {
      const at = (v * 16 + u) * 4;
      atlas.set(PIXELS[name]?.subarray(at, at + 4) ?? STANDINS[name](u, v), (v * names.length * 16 + i * 16 + u) * 4);
    }
});
const data = {
  tiles: { names, png: picture(encodePng(names.length * 16, 16, atlas)) },
  plants: { whistling_horsetail: HORSETAIL.alone.whistling_horsetail, embercup: EMBERCUP, snowmelt_lily: LILY },
  mobs: [packed('springback', 'hot-springs/')],
  // Block positions; the height comes from the ground. The first one is the one that the buttons move.
  lizards: [
    { at: [32, 35.7], yaw: 24, clip: 'idle', skin: 0 },
    { at: [24, 33], yaw: 60, clip: 'soak', skin: 1, shift: 1 },
    { at: [40, 36.5], yaw: -50, clip: 'curl', skin: 2 },
    { at: [21.5, 20.5], yaw: 30, clip: 'dance', skin: 0, shift: 0.4 },
  ],
  moves: [['idle', 'Rozgląda się'], ['walk', 'Idzie'], ['dance', 'Parzy w łapy'], ['bask', 'Wygrzewa się'], ['soak', 'Pływa'], ['shake', 'Otrzepuje się'], ['scoop', 'Oddaje wodę'], ['curl', 'Marznie'], ['attack', 'Gryzie'], ['throw', 'Pluje wrzątkiem']],
};
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, page('main.js', data));
const [out, width, height, json] = process.argv.slice(2);
if (out) await shoot(file, json ?? '', out, +width, +height);
