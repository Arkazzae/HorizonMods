// node view/build.mjs: writes dist/gravity-caves/preview.html. GAME is the folder `assets/minecraft` of the game. Its pictures
// go only into the page in dist, which git ignores.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { packed, picture } from '../../hot-springs/view/shoot.mjs';
import { ICONS, out as dist, TILES } from '../blocks.mjs';
import { during, filmed, wave } from '../film.mjs';
import '../spider.mjs';
import '../shardling.mjs';
import '../tardigrade.mjs';
import '../heart.mjs';

if (!process.env.GAME || !existsSync(process.env.GAME)) throw Error('Set GAME to the folder assets/minecraft of the game');
const game = pathToFileURL(process.env.GAME.replace(/\/*$/, '/'));
const read = (path) => readFileSync(new URL(path, game));

const tiles = Object.fromEntries(Object.entries(TILES).map(([name, png]) => [name, picture(png)]));
for (const [name, png] of Object.entries(ICONS)) tiles['item_' + name] = picture(png);
for (const name of 'bedrock deepslate deepslate_top deepslate_bricks deepslate_tiles polished_deepslate cobbled_deepslate oak_planks oak_log oak_log_top redstone_dust_line0 destroy_stage_2 destroy_stage_5 destroy_stage_8'.split(' ')) tiles[name] = picture(read(`textures/block/${name}.png`));
for (const name of 'iron_pickaxe diamond gold_ingot apple potion splash_potion potion_overlay tipped_arrow_base tipped_arrow_head raw_iron bread'.split(' ')) tiles['item_' + name] = picture(read(`textures/item/${name}.png`));
/** Pictures that the page lays over each other, with a colour for each. */
const LOFT = '#a9c6de';
const blends = { deepslate_loftite: [['deepslate'], ['loftite_lumps']], drink: [['item_potion_overlay', LOFT], ['item_potion']], splash: [['item_potion_overlay', LOFT], ['item_splash_potion']], arrow: [['item_tipped_arrow_head', LOFT], ['item_tipped_arrow_base']] };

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
    return [k, { uv: f.uv, tile, turn: f.rotation }];
  })) }));
};
const models = { ...Object.fromEntries('torch cobweb lever lever_on'.split(' ').map((name) => [name, model(name)])), lantern_hanging: model('lantern_hanging'), rail: model('rail'), post: model('oak_fence_post') };
for (const stage of ['fading', 'turning', 'turned']) models['post_' + stage] = models.post.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([k, f]) => [k, { ...f, tile: stage + '_planks' }])) }));
models.dust = [{ from: [0, 0.25, 0], to: [16, 0.25, 16], faces: { up: { uv: [0, 0, 16, 16], tile: 'redstone_dust_line0' } } }];

/* -------------------------------------------- mobs and things of the game */

/** The six windows of a box in a picture of the game, in the order of the engine: up, down, left, right, front, back. */
const skin = ([u, v], [w, h, d]) => [[u + d, v, w, d], [u + d + w, v, w, d], [u + 2 * d + w, v + d, -d, h], [u, v + d, d, h], [u + d, v + d, w, h], [u + 2 * d + 2 * w, v + d, -w, h]];
/** Chests are drawn upside down in their picture. */
const turned = ([up, down, ...sides]) => [down, up, ...sides].map(([x, y, w, h], i) => (i < 2 ? [x, y, w, h] : [x, y + h, w, -h]));
const cube = (from, to, windows) => ({ from, to, faces: windows.map((window) => ({ tile: 0, glow: null, window })) });
const old = (id, path, [w, h], bones, clips = {}) => {
  for (const c of Object.values(clips)) for (const { target, keyframes } of c.animations) if (target === 'position') for (const k of keyframes) k.target[1] = 0 - k.target[1];
  return { id, bones: bones.map(({ name, parent = -1, pivot = [0, 0, 0], turn = [0, 0, 0], cubes }) => ({ name, parent, pivot, turn, cubes })), clips: { still: { length: 1, loop: true, animations: [] }, ...clips }, skins: ['default'], atlas: [w / 16, h / 16], glowAtlas: null, pictures: [[picture(read(path))]] };
};
const BODY = [
  { name: 'root', cubes: [] },
  { name: 'body', parent: 0, pivot: [0, 24, 0], cubes: [cube([-4, 12, -2], [4, 24, 2], skin([16, 16], [8, 12, 4]))] },
  { name: 'head', parent: 1, pivot: [0, 24, 0], cubes: [cube([-4, 24, -4], [4, 32, 4], skin([0, 0], [8, 8, 8]))] },
  { name: 'arm_r', parent: 1, pivot: [-5, 22, 0], cubes: [cube([-8, 12, -2], [-4, 24, 2], skin([40, 16], [4, 12, 4]))] },
  { name: 'arm_l', parent: 1, pivot: [5, 22, 0], cubes: [cube([4, 12, -2], [8, 24, 2], skin([32, 48], [4, 12, 4]))] },
  { name: 'leg_r', parent: 0, pivot: [-1.9, 12, 0], cubes: [cube([-3.9, 0, -2], [0.1, 12, 2], skin([0, 16], [4, 12, 4]))] },
  { name: 'leg_l', parent: 0, pivot: [1.9, 12, 0], cubes: [cube([-0.1, 0, -2], [3.9, 12, 2], skin([16, 48], [4, 12, 4]))] },
];
const person = filmed(({ t = 0, step = 0, hit = 0, float = 0, reach = 0, throwing = 0, pull = 0, look = 0 }) => ({
  turn: {
    body: [float * 10 * wave(t, 5), 0, float * 8 * wave(t, 4, 0.3)],
    head: [float * -12 + 8 * hit - 10 * look, 14 * look * wave(t, 6), 0],
    arm_r: [-step * 40 * wave(t, 0.8) - hit * (62 + 34 * wave(t, 0.4)) - reach * 84 - throwing * 130 - pull * 96 + float * 40 * wave(t, 2.6), 0, 3 + float * (34 + 12 * wave(t, 2.2))],
    arm_l: [step * 40 * wave(t, 0.8) - reach * 84 - pull * 88 + float * 40 * wave(t, 2.6, 0.4), 0, -3 - float * (34 + 12 * wave(t, 2.5))],
    leg_r: [step * 42 * wave(t, 0.8) + float * (14 + 26 * wave(t, 2.9)), 0, float * 8],
    leg_l: [-step * 42 * wave(t, 0.8) + float * (14 + 26 * wave(t, 2.9, 0.5)), 0, -float * 8],
  },
  size: {},
  move: {},
}));
const rig = { bones: BODY };
const clips = (more) => ({
  idle: person(6, true, (t) => ({ t, look: 1 }))(rig), walk: person(0.8, true, (t) => ({ t, step: 1 }))(rig), float: person(26, true, (t) => ({ t, float: 1 }))(rig), dig: person(0.4, true, (t) => ({ t, hit: 1 }))(rig),
  throw: person(0.6, false, (t) => ({ t, throwing: during(t, 0, 0.3, 0.12) }))(rig), drink: person(1.6, false, (t) => ({ t, reach: 0, hit: 0, throwing: 0.7 * during(t, 0, 1.6, 0.2) }))(rig), tow: person(26, true, (t) => ({ t, float: 0.5, pull: 1 }))(rig), ...more,
});
const explorer = old('explorer', 'textures/entity/player/wide/steve.png', [64, 64], BODY, clips());
const zombie = old('zombie', 'textures/entity/zombie/zombie.png', [64, 64], BODY, clips({ shamble: person(0.8, true, (t) => ({ t, step: 0.6, reach: 1 }))(rig) }));
const chest = old('chest', 'textures/entity/chest/normal.png', [64, 64], [
  { name: 'root', cubes: [cube([-7, 0, -7], [7, 10, 7], turned(skin([0, 19], [14, 10, 14])))] },
  { name: 'lid', parent: 0, pivot: [0, 9, -7], turn: [-34, 0, 0], cubes: [cube([-7, 9, -7], [7, 14, 7], turned(skin([0, 0], [14, 5, 14]))), cube([-1, 7, 7], [1, 11, 8], turned(skin([0, 0], [2, 4, 1])))] },
]);
const [WALL, EDGE] = [[2, 2, 16, 8], [2, 0, 16, 2]];
const cart = old('minecart', 'textures/entity/minecart/minecart.png', [64, 32], [
  { name: 'root', cubes: [
    cube([-10, 0, -8], [10, 2, 8], [[2, 12, 20, 16], [24, 12, 20, 16], EDGE, EDGE, EDGE, EDGE]),
    cube([-10, 2, 6], [10, 10, 8], [EDGE, EDGE, EDGE, EDGE, WALL, WALL]),
    cube([-10, 2, -8], [10, 10, -6], [EDGE, EDGE, EDGE, EDGE, WALL, WALL]),
    cube([8, 2, -6], [10, 10, 6], [EDGE, EDGE, WALL, WALL, EDGE, EDGE]),
    cube([-10, 2, -6], [-8, 10, 6], [EDGE, EDGE, WALL, WALL, EDGE, EDGE]),
  ] },
]);

const data = { tiles, blends, models, mobs: [...['ring_keeper', 'shardling', 'tardigrade', 'ring_heart'].map((id) => packed(id, 'gravity-caves/')), explorer, zombie, chest, cart] };
const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const parts = { '/*DATA*/null': JSON.stringify(data), '/*ENGINE*/': text('../../hot-springs/view/engine.js') + ['world.js', 'air.js', 'keeper.js', 'walker.js'].map(text).join('\n'), '/*MAIN*/': text('main.js') };
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
writeFileSync(file, Object.entries(parts).reduce((html, [mark, part]) => html.replace(mark, () => part), text('page.html')));
console.log(file);
