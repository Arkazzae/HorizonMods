// node view/shoot.mjs plants|lurker <out.png> <width> <height> <json>: a contact sheet, drawn by headless Chrome.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { hash } from '../../../../../shared/mobs/rig.mjs';
import { picture, shoot } from '../../hot-springs/view/shoot.mjs';
import { readModel } from '../../hot-springs/view/model.mjs';

const text = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
/** Tiles next to each other in one picture. The ground is a stand-in for packed ice. */
export function atlas(PIXELS) {
  const ground = (u, v) => {
    const n = hash((u + v * 2) >> 2, (v - (u >> 2)) >> 1, 90) * 0.7 + hash(u, v, 91) * 0.3;
    return [[126, 164, 238], [136, 175, 248], [142, 181, 250], [158, 192, 252]][Math.floor(n * 4)];
  };
  const names = [...Object.keys(PIXELS), 'ground'];
  const all = Buffer.alloc(names.length * 16 * 16 * 4);
  names.forEach((name, i) => {
    for (let v = 0; v < 16; v++)
      for (let u = 0; u < 16; u++) {
        const at = (v * 16 + u) * 4;
        all.set(PIXELS[name]?.subarray(at, at + 4) ?? [...ground(u, v), 255], (v * names.length * 16 + i * 16 + u) * 4);
      }
  });
  return { names, png: picture(encodePng(names.length * 16, 16, all)) };
}
export const mod = new URL('../../../mod/', import.meta.url);
export const lurker = () => {
  const m = readModel('icicle_lurker', mod);
  return { ...m, pictures: m.pictures.map((pair) => pair.map(picture)) };
};
export const page = (scripts, data) =>
  text('../../hot-springs/view/page.html')
    .replace('/*DATA*/null', () => JSON.stringify(data))
    .replace('/*ENGINE*/', () => text('../../hot-springs/view/engine.js') + text('models.js'))
    .replace('/*MAIN*/', () => scripts.map(text).join('\n'));

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [what, out, width, height, json] = process.argv.slice(2);
  const dist = new URL('../../../../../dist/deep-freeze/', import.meta.url);
  mkdirSync(dist, { recursive: true });
  const file = fileURLToPath(new URL(what + '.html', dist));
  if (what === 'plants') {
    const { PIXELS, PLANTS } = await import('../plants.mjs');
    const plants = Object.fromEntries(Object.entries(PLANTS).map(([name, stages]) => [name, Object.fromEntries(Object.entries(stages).map(([s, elements]) => [s, { elements }]))]));
    writeFileSync(file, page(['plants.js'], { tiles: atlas(PIXELS), plants }));
  } else writeFileSync(file, page(['../../hot-springs/view/sheet.js'], { mobs: [lurker()] }));
  await shoot(file, json, out, +width, +height);
}
