// node view/shoot.mjs mobs|props <out.png> <width> <height> <json>: a contact sheet, drawn by headless Chrome.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { shoot } from '../../hot-springs/view/shoot.mjs';
import { readModel } from '../../hot-springs/view/model.mjs';
import { PROPS } from '../props.mjs';
import { atlas, picture } from './tiles.mjs';

export const dist = new URL('../../../../../dist/brood-warrens/', import.meta.url);
const text = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const mod = new URL('../../../mod/', import.meta.url);
export const MOBS = ['brood_larva', 'brood_spitter', 'brood_burrower', 'brood_keeper', 'brood_mother'];
export const mobs = () =>
  MOBS.filter((id) => existsSync(new URL(`src/models/${id}.rs`, mod))).map((id) => {
    const m = readModel(id, mod);
    return { ...m, pictures: m.pictures.map((pair) => pair.map(picture)) };
  });
export const page = (scripts, data) =>
  text('../../hot-springs/view/page.html')
    .replace('/*DATA*/null', () => JSON.stringify(data))
    .replace('/*ENGINE*/', () => text('../../hot-springs/view/engine.js') + text('../../deep-freeze/view/models.js'))
    .replace('/*MAIN*/', () => scripts.map(text).join('\n'));

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [what, out, width, height, json] = process.argv.slice(2);
  mkdirSync(dist, { recursive: true });
  const file = fileURLToPath(new URL(what + '.html', dist));
  writeFileSync(file, what === 'mobs' ? page(['../../hot-springs/view/sheet.js'], { mobs: mobs() }) : page(['props.js'], { tiles: atlas(), props: PROPS }));
  await shoot(file, json, out, +width, +height);
}
