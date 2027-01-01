// node geodes/build.mjs: writes dist/krysztalowe-geody/preview.html, a walk through the hall of today and the cave of geodes.
// Both come from the generators of the mod, compiled without the game. GAME is the folder `assets/minecraft` of the game.
// Its textures go only into the page in dist, which git ignores. SEEDS has one seed for each colour.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { gzipSync } from 'node:zlib';
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { packed, picture } from '../../hot-springs/view/shoot.mjs';
import * as old from '../crystals.mjs';
import { MODELS, PIXELS } from './tiles.mjs';
// Draws the scolopendra and writes its models and textures next to the page.
import './scolopendra.mjs';

const SEEDS = (process.env.SEEDS ?? '42 31 41').split(' ');
const dist = new URL('../../../../../dist/krysztalowe-geody/', import.meta.url);
if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));

const tiles = {};
for (const [name, px] of [...Object.entries(old.PIXELS), ...Object.entries(PIXELS)]) tiles[name] = picture(encodePng(16, 16, px));
for (const name of 'stone cobblestone tuff smooth_basalt calcite gravel diamond_ore raw_gold_block barrel_top barrel_side barrel_bottom bone_block_top bone_block_side water_still'.split(' ')) tiles[name] = picture(readFileSync(new URL(`textures/block/${name}.png`, game)));
/** A model with the tile of every face. */
const named = (elements, main) => elements.map(({ from, to, rotation, faces }) => ({ from, to, rotation, faces: Object.fromEntries(Object.entries(faces).map(([side, f]) => [side, { uv: f.uv, tile: f.texture === '#all' ? main : f.texture.slice(1) }])) }));
const models = {};
for (const [name, elements] of Object.entries(old.MODELS)) models['old_' + name] = named(elements, name.split('_')[0] + '_prism');
for (const [name, elements] of Object.entries(MODELS)) models[name] = named(elements, `geode_${name}`);

const work = mkdtempSync(tmpdir() + '/geodes-');
execFileSync('rustc', ['--edition', '2024', '-O', fileURLToPath(new URL('dump.rs', import.meta.url)), '-o', work + '/dump'], { stdio: 'inherit' });
execFileSync(work + '/dump', [work, ...SEEDS], { stdio: 'inherit' });
const caves = {};
for (const seed of SEEDS) {
  const [before, after] = ['before', 'after'].map((side) => readFileSync(`${work}/${seed}-${side}.bin`));
  const { hue } = JSON.parse(after.subarray(0, after.indexOf(10)));
  caves[hue.toLowerCase()] = { before: gzipSync(before, { level: 9 }).toString('base64'), after: gzipSync(after, { level: 9 }).toString('base64') };
}
rmSync(work, { recursive: true });

const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const parts = { '/*DATA*/null': JSON.stringify({ tiles, models, caves, sloth: packed('crystal_sloth', '../mods/deepwild/mod/'), scolopendra: ['head', 'ring', 'tail'].map((part) => packed('scolopendra_' + part, '../mods/deepwild/mod/')) }), '/*ENGINE*/': text('../../hot-springs/view/engine.js') + text('caves.js') + text('scolopendra.js'), '/*MAIN*/': text('main.js') };
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, Object.entries(parts).reduce((html, [mark, part]) => html.replace(mark, () => part), text('page.html')));
console.log(file, (readFileSync(file).length / 1e6).toFixed(1) + ' MB');
