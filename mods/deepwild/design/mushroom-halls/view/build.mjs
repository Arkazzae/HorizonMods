// node view/build.mjs [out.png width height json]: writes dist/mushroom-halls/preview.html, and a picture when asked.
// GAME is the folder `assets/minecraft` of the game. Its textures go only into the page in dist, which git ignores.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { packed, picture, shoot } from '../../hot-springs/view/shoot.mjs';
import { HATS } from '../capling.mjs';
import { FUNGI, PIXELS } from '../fungi.mjs';
import { MATS, MOLD } from '../mold.mjs';
import '../pillbug.mjs';
import { SOLID } from '../solid.mjs';

const root = new URL('../../../../../', import.meta.url);
const dist = new URL('dist/mushroom-halls/', root);
if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));
const read = (path, base) => readFileSync(new URL(path, base));

const tiles = Object.fromEntries(Object.entries(PIXELS).filter(([, px]) => px.length === 1024).map(([name, px]) => [name, picture(encodePng(16, 16, px))]));
// The preview lays whole mats: the first picture of a sheet.
for (const [age, name] of [[1, 'mold_mat'], [2, 'mold_fur']]) {
  const px = Buffer.alloc(1024);
  for (let v = 0; v < 16; v++) PIXELS[MATS[age][0]].copy(px, v * 64, v * 128, v * 128 + 64);
  tiles[name] = picture(encodePng(16, 16, px));
}
for (const name of ['deepslate', 'cobbled_deepslate', 'tuff', 'stone', 'smooth_basalt', 'dirt', 'coarse_dirt', 'rooted_dirt', 'podzol_top', 'podzol_side', 'mycelium_top', 'mycelium_side', 'mushroom_stem', 'mushroom_block_inside', 'red_mushroom_block', 'brown_mushroom_block', 'shelf_mushroom_stage0', 'shelf_mushroom_stage1'])
  tiles[name] = picture(read(`textures/block/${name}.png`, game));

/** A model from a file; every face gets the name of its tile. */
const model = (path, base, rename = (t) => t) => {
  const { textures, elements } = JSON.parse(read(path, base));
  const find = (t) => (t[0] === '#' ? find(textures[t.slice(1)]) : rename(t.split('/').at(-1)));
  return elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => [k, { uv: f.uv, tile: find(f.texture) }])) }));
};
const own = (models) => Object.fromEntries(Object.entries(models).map(([name, elements]) => [name, elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => [k, { uv: f.uv, tile: f.texture === '#all' ? (name === 'mold_ripe' ? 'mold_pins' : name) : f.texture.slice(1) }])) }))]));
const models = { ...own(FUNGI), ...own(SOLID), ...own({ mold_fuzz: MOLD.mold_fuzz, mold_ripe: MOLD.mold_pins }), shelf_small: model('models/block/shelf_mushroom_stage0.json', game), shelf_large: model('models/block/shelf_mushroom_stage1.json', game) };
// Glowcaps come from Fern Gardens.
const mod = new URL('mods/deepwild/mod/assets/deepwild/', root);
tiles.glowcaps = picture(read('textures/block/glowcaps.png', mod));
for (const n of [1, 2, 3]) models['glowcaps_' + n] = model(`models/block/glowcaps_${n}.json`, mod);

const data = { tiles, models, hats: Object.values(HATS), mobs: [packed('capling', 'mushroom-halls/'), packed('pill_bug', 'mushroom-halls/')] };
const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const parts = { DATA: JSON.stringify(data), ENGINE: text('../../hot-springs/view/engine.js') + text('scene.js'), MAIN: text('main.js') };
const html = text('page.html').replace('/*DATA*/null', () => parts.DATA).replace('/*ENGINE*/', () => parts.ENGINE).replace('/*MAIN*/', () => parts.MAIN);
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, html);
const shots = process.argv.slice(2);
for (let i = 0; i + 3 < shots.length; i += 4) await shoot(file, shots[i + 3], shots[i], +shots[i + 1], +shots[i + 2]);
