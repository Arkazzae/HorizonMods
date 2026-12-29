// node view/build.mjs [out.png width height json]…: writes dist/crystal-caves/preview.html, and pictures when asked.
// GAME is the folder `assets/minecraft` of the game. Its textures go only into the page in dist, which git ignores.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { packed, picture, shoot } from '../../hot-springs/view/shoot.mjs';
import { MODELS, PIXELS } from '../crystals.mjs';
import { GEM_BONES } from '../sloth.mjs';
import { COOKIE, cookieIcon } from '../geode.mjs';
import { PIECES, icons } from '../../../../wardrobe/design/sloth.mjs';
import './wear.mjs';
import { shapes } from '../../../../foodandfestivities/design/food/shapes.mjs';

const dist = new URL('../../../../../dist/crystal-caves/', import.meta.url);
if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));
const art = (path) => picture(readFileSync(new URL(`textures/${path}.png`, game)));

const tiles = Object.fromEntries(Object.entries(PIXELS).map(([name, px]) => [name, picture(encodePng(16, 16, px))]));
for (const name of ['deepslate', 'cobbled_deepslate', 'tuff', 'smooth_basalt', 'calcite', 'gravel', 'diamond_ore', 'bone_block_side', 'bone_block_top', 'barrel_top', 'barrel_side', 'barrel_bottom', 'raw_gold_block', 'lantern', 'iron_chain', 'deepslate_diamond_ore', 'deepslate_emerald_ore', 'deepslate_gold_ore', 'deepslate_redstone_ore']) tiles[name] = art('block/' + name);

for (const m of new Set(shapes.plate.map((b) => b[6]))) tiles['gear_' + m] = picture(readFileSync(new URL(`../../../../foodandfestivities/design/food/gear_${m}.png`, import.meta.url)));
/** An inventory picture as PNG, from colours or null. */
const icon = (colours) => {
  const px = Buffer.alloc(16 * 16 * 4);
  colours.forEach((c, i) => c && (px.writeUIntBE(parseInt(c.slice(1), 16), i * 4, 3), (px[i * 4 + 3] = 255)));
  return picture(encodePng(16, 16, px));
};
const NAMES = { hat: 'Kaptur leniwca', scarf: 'Futrzany kołnierz', sweater: 'Futro z kryształami', pants: 'Kudłate spodnie', boots: 'Buty z pazurami', mittens: 'Rękawice z pazurami', ornament: 'Wtulone młode' };
const outfit = { pieces: Object.fromEntries(Object.entries(PIECES).map(([name, bones]) => [name, { pl: NAMES[name], bones }])), icons: ['violet', 'rose', 'honey'].map((hue) => Object.fromEntries(Object.entries(icons(hue)).map(([name, px]) => [name, icon(px)]))) };

const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const parts = { DATA: JSON.stringify({ sloth: packed('crystal_sloth', '../mods/deepwild/mod/'), gems: GEM_BONES, wear: packed('sloth_outfit', 'crystal-caves/'), outfit, cookie: { ...COOKIE, icon: icon(cookieIcon), plate: shapes.plate }, tiles, models: MODELS, pictures: Object.fromEntries(Object.keys(MODELS).map((m) => [m, m.split('_')[0] + '_prism'])), skin: art('entity/player/wide/steve') }), ENGINE: text('../../hot-springs/view/engine.js') + text('scene.js') + text('light.js'), MAIN: text('main.js') };
const html = text('page.html').replace('/*DATA*/null', () => parts.DATA).replace('/*ENGINE*/', () => parts.ENGINE).replace('/*MAIN*/', () => parts.MAIN);
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, html);
const shots = process.argv.slice(2);
for (let i = 0; i + 3 < shots.length; i += 4) await shoot(file, shots[i + 3], shots[i], +shots[i + 1], +shots[i + 2]);
