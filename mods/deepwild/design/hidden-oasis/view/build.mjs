// node view/build.mjs [page out.png width height json]…: writes dist/hidden-oasis/preview.html (the oasis) and
// network.html (the caves around it), and a picture of `preview` or `network` for every five arguments. GAME is the
// folder `assets/minecraft` of the game. Its textures go only into the pages in dist, which git ignores.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { blocks, palmLayout, tiles as pantry } from '../../../../foodandfestivities/design/blocks.mjs';
import { packed, picture, shoot } from '../../hot-springs/view/shoot.mjs';
import { FLORA, PIXELS } from '../flora.mjs';
import '../antlion.mjs';
import '../jerboa.mjs';
import '../lacewing.mjs';
import '../sandgrouse.mjs';

const root = new URL('../../../../../', import.meta.url);
const dist = new URL('dist/hidden-oasis/', root);
if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));
const read = (path) => readFileSync(new URL(path, game));

const tiles = Object.fromEntries(Object.entries(PIXELS).map(([name, px]) => [name, picture(encodePng(16, 16, px))]));
const BLOCKS = 'sand sandstone sandstone_top sandstone_bottom red_sandstone red_sandstone_top terracotta orange_terracotta white_terracotta yellow_terracotta brown_terracotta stone granite deepslate deepslate_top dirt grass_block_top grass_block_side oak_planks stone_bricks crafting_table_top crafting_table_front crafting_table_side barrel_top barrel_side barrel_bottom farmland_moist water_still suspicious_sand_0';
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
const models = Object.fromEntries('cactus cactus_flower short_dry_grass tall_dry_grass dead_bush firefly_bush wheat_stage7 wheat_stage2'.split(' ').map((name) => [name, model(name)]));
for (const [name, elements] of Object.entries(FLORA)) {
  const { textures } = JSON.parse(readFileSync(new URL(`assets/deepwild/models/block/${name}.json`, dist)));
  models[name] = elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => [k, { uv: f.uv, turn: f.rotation, tile: textures[f.texture.slice(1)].split('/').at(-1) }])) }));
}

// The date palm of Food & Festivities, in whole blocks.
for (const [name, key] of [['palm_bark', 'bark'], ['palm_rings', 'rings'], ['palm_leaves', 'frond'], ['palm_fruit', 'fruit']])
  tiles[name] = picture(encodePng(16, 16, Buffer.from(pantry[key].flatMap((c) => (c ? [...Buffer.from(c.slice(1), 'hex'), 255] : [0, 0, 0, 0])))));
const PALM = { '#bark': 'palm_bark', '#rings': 'palm_rings', '#frond': 'palm_leaves', '#fruit': 'palm_fruit' };
for (const [name, key] of [['palm_leaves', 'leaves'], ['palm_cluster', 'cluster'], ['palm_log', 'trunk']]) models[name] = blocks[key].elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => [k, { uv: f.uv, tile: PALM[f.texture] }])) }));

const data = { tiles, models, palm: palmLayout, mobs: ['sandgrouse', 'jerboa', 'antlion', 'lacewing'].map((id) => packed(id, 'hidden-oasis/')) };
const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const shared = text('../../hot-springs/view/engine.js') + text('scene.js') + text('air.js');
const pages = {
  preview: { title: 'Ukryta Oaza', about: 'Oaza w jaskini pod pustynią.', engine: shared, main: text('main.js') },
  network: { title: 'Ukryta Oaza: sieć jaskiń', about: 'Sieć jaskiń wokół oazy.', engine: shared + text('network.js'), main: text('network-main.js') },
};
mkdirSync(dist, { recursive: true });
const file = (name) => fileURLToPath(new URL(name + '.html', dist));
for (const [name, { title, about, engine, main }] of Object.entries(pages)) {
  const parts = { '/*DATA*/null': JSON.stringify(data), '/*ENGINE*/': engine, '/*MAIN*/': main, '<!--TITLE-->': title, '<!--ABOUT-->': about };
  writeFileSync(file(name), Object.entries(parts).reduce((html, [mark, part]) => html.replace(mark, () => part), text('page.html')));
}
const shots = process.argv.slice(2);
for (let i = 0; i + 4 < shots.length; i += 5) await shoot(file(shots[i]), shots[i + 4], shots[i + 1], +shots[i + 2], +shots[i + 3]);
