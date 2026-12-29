// The pictures of the Brood Warrens for a preview: a column for every tile and a row for every step of the loop.
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { hash } from '../../../../../shared/mobs/rig.mjs';
import { FRAMES, LOOPS, PIXELS } from '../blocks.mjs';
import '../props.mjs';

export const picture = (png) => 'data:image/png;base64,' + png.toString('base64');
const rgb = (hex) => hex.split(' ').map((c) => [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16)));
const DARK = rgb('3e3e45 48484e 525257 5f5f63 6e6e71');
// Stand-ins for the game's own stone and for light. Only the preview uses them.
const ROCK = [
  '1122233321112222', '2233222110122333', '3322111223332211', '1110123343221100', '0122344332110012', '2233332211122233', '3322211001233332', '2110012223332211',
  '1012233433221101', '2233443221100122', '3332211012223333', '2211122333443221', '1001233322221100', '1223322110012233', '2332110122233322', '2210012334332111',
];
const STANDINS = {
rock: (u, v) => [...DARK[+ROCK[v][u]], 255],
  blank: () => [255, 255, 255, 255],
  puff: (u, v) => {
    const far = Math.hypot(u - 7.5, v - 7.5) / 8;
    return [255, 255, 255, far > 1 ? 0 : Math.round(255 * (1 - far) ** 1.4)];
  },
};
export function atlas() {
  const names = [...Object.keys(PIXELS), ...Object.keys(STANDINS)];
  const width = names.length * 16;
  const all = Buffer.alloc(width * 16 * FRAMES * 4);
  names.forEach((name, i) => {
    for (let k = 0; k < FRAMES; k++)
      for (let v = 0; v < 16; v++)
        for (let u = 0; u < 16; u++) {
          const px = LOOPS[name]?.[k] ?? PIXELS[name];
          const at = (v * 16 + u) * 4;
          all.set(px?.subarray(at, at + 4) ?? STANDINS[name](u, v), ((k * 16 + v) * width + i * 16 + u) * 4);
        }
  });
  return { names, frames: FRAMES, png: picture(encodePng(width, 16 * FRAMES, all)) };
}
