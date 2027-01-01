// node view/build.mjs: writes dist/fern-gardens/preview.html, a walk through the same gardens as they are and with zones.
// The gardens come from the generator of the mod, compiled without the game. GAME is the folder `assets/minecraft` of the
// game. Its textures go only into the page in dist, which git ignores.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { gzipSync } from 'node:zlib';
import { picture } from '../../hot-springs/view/shoot.mjs';
import '../tree-fern.mjs';

const SEEDS = (process.env.SEEDS ?? '1 2 3').split(' ');
const root = new URL('../../../../../', import.meta.url);
const dist = new URL('dist/fern-gardens/', root);
if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));
const mod = new URL('mods/deepwild/mod/assets/deepwild/', root);

const tiles = {};
const git = (...args) => execFileSync('git', args, { cwd: fileURLToPath(root), maxBuffer: 1 << 26 });
const main = git('merge-base', 'HEAD', 'main').toString().trim();
/** A texture of the mod that this branch draws anew is kept twice: as it was goes under `old_…`. */
const add = (name, base) => {
  if (tiles[name]) return;
  const file = new URL(`textures/block/${name}.png`, base);
  tiles[name] = picture(readFileSync(file));
  if (base !== mod) return;
  const path = fileURLToPath(file).slice(fileURLToPath(root).length);
  if (!git('ls-tree', main, path).length) return;
  const was = picture(git('show', `${main}:${path}`));
  if (was !== tiles[name]) tiles['old_' + name] = was;
};
for (const name of 'stone tuff mossy_cobblestone moss_block mud clay azalea_leaves flowering_azalea_leaves mangrove_leaves dark_oak_log dark_oak_log_top oak_log oak_log_top water_still water_flow'.split(' ')) add(name, game);
for (const name of ['blooming_azalea_leaves', 'blooming_azalea_leaves_2', 'tree_fern_log', 'tree_fern_log_top', 'tree_fern_leaves']) add(name, mod);

/** What is left of a model: boxes, and for each face its window, its tile and whether the biome tints it. */
const plain = ({ textures, elements }, base) => {
  const find = (t) => (typeof t === 'object' ? find(t.sprite) : t[0] === '#' ? find(textures[t.slice(1)]) : t.split('/').at(-1));
  return elements.map(({ from, to, rotation: r, faces, shade_direction_override: up }) => {
    const turn = r && { at: r.origin, by: r.axis ? ['x', 'y', 'z'].map((a) => (a === r.axis ? r.angle : 0)) : [r.x ?? 0, r.y ?? 0, r.z ?? 0], ...(r.rescale && { wide: Math.SQRT2 }) };
    // A card shows the same picture on both sides, so one of them is enough.
    const card = from.findIndex((v, i) => Math.abs(v - to[i]) < 0.02);
    const kept = Object.entries(faces).filter(([side]) => card < 0 || !['down', 'north', 'west'].includes(side) || !faces[{ down: 'up', north: 'south', west: 'east' }[side]]);
    return { from, to, ...(turn && { turn }), ...(up && { up: 1 }), faces: Object.fromEntries(kept.map(([side, f]) => {
      const tile = find(f.texture);
      if (base) add(tile, base);
      return [side, { uv: f.uv ?? [0, 0, 16, 16], tile, ...(f.tintindex !== undefined && { tint: 1 }), ...(f.light_emission && { glow: f.light_emission }) }];
    })) };
  });
};
const load = (name, base) => {
  let [textures, elements, parent] = [{}, null, name];
  while (parent) {
    const m = JSON.parse(readFileSync(new URL(`models/block/${parent.split('/').at(-1).replace('minecraft:', '')}.json`, base)));
    textures = { ...m.textures, ...textures };
    elements ??= m.elements;
    parent = elements ? null : m.parent;
  }
  return plain({ textures, elements }, base);
};
const models = {};
for (const name of 'fern short_grass moss_carpet flowering_azalea lily_pad cave_vines cave_vines_lit cave_vines_plant cave_vines_plant_lit large_fern_bottom large_fern_top warped_fungus brown_mushroom sweet_berry_bush_stage3 pale_hanging_moss pale_hanging_moss_tip'.split(' ')) models[name] = load(name, game);
for (const name of 'river_fern_short_bottom river_fern_short_top river_fern_tall_bottom river_fern_tall_middle river_fern_tall_top glowcaps_1 glowcaps_2 glowcaps_3 lamp_plant_1 lamp_plant_2 glowing_vines_1 glowing_vines_2 glowing_vines_tip willow_fronds_1 willow_fronds_2 willow_fronds_tip_1 willow_fronds_tip_2 willow_leaves tree_fern_fronds fiddleheads rock_fern'.split(' ')) models[name] = load(name, mod);

const work = mkdtempSync(tmpdir() + '/fern-gardens-');
execFileSync('rustc', ['--edition', '2024', '-O', fileURLToPath(new URL('dump.rs', import.meta.url)), '-o', work + '/dump'], { stdio: 'inherit' });
execFileSync(work + '/dump', [work, ...SEEDS]);
const gardens = Object.fromEntries(SEEDS.map((seed) => [seed, Object.fromEntries(['before', 'after'].map((side) => [side, gzipSync(readFileSync(`${work}/${seed}-${side}.bin`), { level: 9 }).toString('base64')]))]));
rmSync(work, { recursive: true });

const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const parts = { '/*DATA*/null': JSON.stringify({ tiles, models, gardens }), '/*ENGINE*/': text('../../hot-springs/view/engine.js') + text('garden.js'), '/*MAIN*/': text('main.js') };
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, Object.entries(parts).reduce((html, [mark, part]) => html.replace(mark, () => part), text('page.html')));
console.log(file, (readFileSync(file).length / 1e6).toFixed(1) + ' MB');
