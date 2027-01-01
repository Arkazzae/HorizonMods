// node view/build.mjs [out.png width height json]…: writes dist/storm-caves/preview.html, and a picture for every four
// arguments. GAME is the folder `assets/minecraft` of the game. Its textures go only into the page in dist, which git ignores.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { packed, picture, shoot } from '../../hot-springs/view/shoot.mjs';
import { FLORA, ICONS, PIXELS } from '../flora.mjs';
import '../frizzle.mjs';
import '../hermit.mjs';
import '../sandman.mjs';
import '../mirrors.mjs';

const dist = new URL('../../../../../dist/storm-caves/', import.meta.url);
if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));
const read = (path) => readFileSync(new URL(path, game));

const tiles = Object.fromEntries(Object.entries(PIXELS).map(([name, px]) => [name, picture(encodePng(16, 16, px))]));
for (const [name, png] of Object.entries(ICONS)) tiles['item_' + name] = picture(png);
const BLOCKS = 'sand sandstone sandstone_top sandstone_bottom red_sandstone_top terracotta orange_terracotta white_terracotta yellow_terracotta stone granite tuff deepslate deepslate_top oak_planks water_still suspicious_sand_0 redstone_dust_line0';
for (const name of BLOCKS.split(' ')) tiles[name] = picture(read(`textures/block/${name}.png`));

/** A model of the game with what it takes from its parents. Every face gets the name of its tile. */
const model = (name) => {
  let [textures, elements, parent] = [{}, null, 'block/' + name];
  while (parent) {
    const m = JSON.parse(read(`models/${parent.replace('minecraft:', '')}.json`));
    textures = { ...m.textures, ...textures };
    elements ??= m.elements;
    parent = m.parent;
  }
  const find = (t) => (typeof t === 'object' ? find(t.sprite) : t[0] === '#' ? find(textures[t.slice(1)]) : t.split('/').at(-1));
  return elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => {
    const tile = find(f.texture);
    tiles[tile] ??= picture(read(`textures/block/${tile}.png`));
    return [k, { uv: f.uv, tile }];
  })) }));
};
tiles.gold_nugget = picture(read('textures/item/gold_nugget.png'));
const models = Object.fromEntries('cactus short_dry_grass tall_dry_grass dead_bush redstone_lamp redstone_lamp_on iron_door_bottom_left iron_door_top_left lever_on'.split(' ').map((name) => [name, model(name)]));
models.dust = [{ from: [0, 0.25, 0], to: [16, 0.25, 16], faces: { up: { uv: [0, 0, 16, 16], tile: 'redstone_dust_line0' } } }];
for (const [name, elements] of Object.entries(FLORA)) {
  const { textures } = JSON.parse(readFileSync(new URL(`assets/deepwild/models/block/${name}.json`, dist)));
  models[name] = elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => [k, { uv: f.uv, turn: f.rotation, tile: textures[f.texture.slice(1)].split('/').at(-1) }])) }));
}

const data = { tiles, models, mobs: ['frizzle', 'pot_hermit', 'pot_hermit_sun', 'sandman'].map((id) => packed(id, 'storm-caves/')) };
const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const parts = { '/*DATA*/null': JSON.stringify(data), '/*ENGINE*/': text('../../hot-springs/view/engine.js') + text('scene.js') + text('air.js'), '/*MAIN*/': text('main.js') };
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, Object.entries(parts).reduce((html, [mark, part]) => html.replace(mark, () => part), text('page.html')));
console.log(file);
const shots = process.argv.slice(2);
for (let i = 0; i + 3 < shots.length; i += 4) await shoot(file, shots[i + 3], shots[i], +shots[i + 1], +shots[i + 2]);
