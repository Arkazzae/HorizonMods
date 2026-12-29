// node export.mjs: writes the blocks of Hot Springs, with their models, textures, loot and names, into the mod.
import assert from 'node:assert';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { hash, put, ramps } from '../../../../shared/mobs/rig.mjs';
import { POINTED } from './blocks.mjs';
import { EFFECT, ITEMS, PUFFS, SPOUTS } from './items.mjs';
import { COMMON } from './palette.mjs';
import { EMBERCUP, HORSETAIL, LILY } from './plants.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/hot-springs/assets/deepwild/textures/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));

const model = (name, value) => json(assets, 'models/block/' + name, value);
const texture = (name) => {
  mkdirSync(new URL('textures/block/', assets), { recursive: true });
  copyFileSync(new URL(name + '.png', drawn), new URL(`textures/block/${name}.png`, assets));
};
const shown = [];
/** What a block needs besides its models. `item` is the block model that its item shows. */
function block(id, definition, states, { item = id, drops = id } = {}) {
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, states);
  json(data, 'loot_table/blocks/' + id, {
    type: 'minecraft:block',
    pools: [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: [{ type: 'minecraft:item', name: own(drops) }] }],
  });
  if (!item) return;
  shown.push(id);
  assert(names.every((all) => all['block.deepwild.' + id]), id + ' has no name');
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: tile(item) } });
}
const one = (name) => ({ variants: { '': { model: tile(name) } } });
const turned = (name) => ({ variants: { '': [0, 90, 180, 270].map((y) => ({ model: tile(name), ...(y && { y }) })) } });

/* -------------------------------------------------------------- ground */

const STONE = { template: 'minecraft:calcite', properties: { hardness: 1, requires_tool: true } };
for (const name of ['travertine', 'travertine_side', 'travertine_drips']) texture(name);
model('travertine', { parent: 'minecraft:block/cube_column', textures: { end: tile('travertine'), side: tile('travertine_side') } });
block('travertine', STONE, one('travertine'));

for (const name of ['rust_mat', 'ochre_mat', 'algae_mat', 'sinter']) {
  texture(name);
  model(name, { parent: 'minecraft:block/cube_bottom_top', textures: { top: tile(name), side: tile('travertine_side'), bottom: tile('travertine') } });
  block(name, name === 'sinter' ? STONE : { template: 'minecraft:moss_block', properties: { hardness: 0.4 } }, one(name));
}

// The lip of a pool: a small overhang with drips under it on every open side, and water that runs over a wet one.
const FRAMES = 8;
const WATER = ramps({ water: COMMON.water }).water;
const spill = Buffer.alloc(16 * 16 * FRAMES * 4);
for (let v = 0; v < 16 * FRAMES; v++)
  for (let u = 0; u < 16; u++) {
    // Streaks two pixels wide that move down by two pixels a frame.
    const row = (((v % 16) - 2 * Math.floor(v / 16)) % 16 + 16) % 16;
    const n = hash(u >> 1, row >> 2, 95) * 0.7 + hash(u, row >> 1, 96) * 0.3;
    // Mostly the pool's own water, with a few bright threads.
    spill.writeUInt32BE(WATER[n > 0.8 ? 4 : n > 0.5 ? 3 : 2] * 256 + (n > 0.8 ? 190 : n > 0.5 ? 140 : 110), (v * 16 + u) * 4);
  }
put(assets, 'textures/block/travertine_spill.png', encodePng(16, 16 * FRAMES, spill));
put(assets, 'textures/block/travertine_spill.png.mcmeta', JSON.stringify({ animation: { frametime: 2 } }, null, 2) + '\n');
const face = (uv, texture = '#all') => ({ uv, texture });
model('travertine_rim_lip', {
  render_type: 'minecraft:cutout',
  textures: { all: tile('travertine'), drips: tile('travertine_drips'), particle: tile('travertine') },
  elements: [
    {
      from: [0, 14, -1.2],
      to: [16, 16, 0],
      faces: { north: face([0, 0, 16, 2]), up: face([0, 0, 16, 1.2]), down: face([0, 0, 16, 1.2]), east: face([0, 0, 1.2, 2]), west: face([0, 0, 1.2, 2]) },
    },
    { from: [0, 0, -0.4], to: [16, 16, -0.4], faces: { north: face([0, 0, 16, 16], '#drips') } },
  ],
});
const WET = { render_type: 'minecraft:translucent', textures: { all: tile('travertine_spill'), particle: tile('travertine_spill') } };
model('travertine_rim_spill', {
  ...WET,
  elements: [
    { from: [0, 0, -1.7], to: [16, 16.6, -1.7], faces: { north: face([0, 0, 16, 16]) } },
    { from: [0, -2, -1.7], to: [16, 0, -1.7], faces: { north: face([0, 0, 16, 2]) } },
    { from: [0, 16.6, -1.7], to: [16, 16.6, 0], faces: { up: face([0, 0, 16, 1.7]) } },
  ],
});
model('travertine_rim_top', { ...WET, elements: [{ from: [0, 16.6, 0], to: [16, 16.6, 16], faces: { up: face([0, 0, 16, 16]) } }] });
const SIDES = ['north', 'east', 'south', 'west'];
const flag = { type: 'boolean' };
block(
  'travertine_rim',
  { ...STONE, item: false, pick_item: own('travertine'), state_properties: { ...Object.fromEntries(SIDES.map((s) => [s, flag])), wet: flag } },
  {
    multipart: [
      { apply: { model: tile('travertine') } },
      { when: { wet: 'true' }, apply: { model: tile('travertine_rim_top') } },
      ...SIDES.flatMap((side, i) => [
        { when: { [side]: 'true' }, apply: { model: tile('travertine_rim_lip'), ...(i && { y: 90 * i }) } },
        { when: { [side]: 'true', wet: 'true' }, apply: { model: tile('travertine_rim_spill'), ...(i && { y: 90 * i }) } },
      ]),
    ],
  },
  { item: null, drops: 'travertine' },
);

// Pointed travertine is pointed dripstone in another stone: the template and the tag bring its shapes, its drips and falls.
for (const way of ['down', 'up'])
  for (const part of POINTED) {
    const name = `pointed_travertine_${way}_${part}`;
    texture(name);
    model(name, { parent: 'minecraft:block/pointed_dripstone', render_type: 'minecraft:cutout', textures: { cross: tile(name) } });
  }
json(assets, 'models/item/pointed_travertine', { parent: 'minecraft:item/pointed_dripstone', textures: { layer0: tile('pointed_travertine_down_frustum') } });
block(
  'pointed_travertine',
  { template: 'minecraft:pointed_dripstone' },
  {
    variants: Object.fromEntries(
      ['down', 'up'].flatMap((way) => POINTED.map((part) => [`thickness=${part},vertical_direction=${way}`, { model: tile(`pointed_travertine_${way}_${part}`) }])),
    ),
  },
  { item: null },
);
shown.push('pointed_travertine');
json(assets, 'items/pointed_travertine', { model: { type: 'minecraft:model', model: own('item/pointed_travertine') } });

const cut = { bottom: tile('travertine'), top: tile('travertine'), side: tile('travertine_side') };
for (const [name, parent] of Object.entries({ slab: 'slab', slab_top: 'slab_top', stairs: 'stairs', stairs_inner: 'inner_stairs', stairs_outer: 'outer_stairs' }))
  model('travertine_' + name, { parent: 'minecraft:block/' + parent, textures: cut });
block('travertine_slab', { ...STONE, template: 'minecraft:stone_slab' }, {
  variants: { 'type=bottom': { model: tile('travertine_slab') }, 'type=double': { model: tile('travertine') }, 'type=top': { model: tile('travertine_slab_top') } },
});
const stairs = {};
for (const [i, facing] of ['east', 'south', 'west', 'north'].entries())
  for (const half of ['bottom', 'top'])
    for (const shape of ['straight', 'inner_left', 'inner_right', 'outer_left', 'outer_right']) {
      // Upside down, left and right swap.
      const more = shape === 'straight' ? 0 : half === 'top' ? (shape.endsWith('right') ? 1 : 0) : shape.endsWith('left') ? 3 : 0;
      const y = ((i + more) % 4) * 90;
      const name = shape === 'straight' ? 'travertine_stairs' : 'travertine_stairs_' + shape.split('_')[0];
      const x = half === 'top' ? 180 : 0;
      stairs[`facing=${facing},half=${half},shape=${shape}`] = { model: tile(name), ...(x && { x }), ...(y && { y }), ...((x || y) && { uvlock: true }) };
    }
block('travertine_stairs', { ...STONE, template: 'minecraft:stone_stairs' }, { variants: stairs });

// The geyser rises from the middle of the spring. It ticks on its own, see springs/geyser.rs.
texture('geyser');
model('geyser', { parent: 'minecraft:block/cube_bottom_top', textures: { top: tile('geyser'), side: tile('travertine_side'), bottom: tile('travertine') } });
block('geyser', { ...STONE, properties: { ...STONE.properties, hardness: 2, light: 4 } }, one('geyser'));

/* ------------------------------------------------------- in the water */

// These share their block with water, so they float at its surface and it can't freeze. A dead coral fan does the same.
// Hanging roots do too, but the game shifts them at random, and then the flakes of two blocks overlap.
const floating = (light, box) => ({
  template: 'minecraft:dead_tube_coral_fan',
  properties: { occludes: false, hardness: 0, requires_tool: false, sounds: 'minecraft:lily_pad', light },
  shapes: { default: [box.map((v) => v / 16)] },
  collision_shapes: { default: [] },
});
for (const [name, light] of Object.entries({ rust_film: 5, ochre_film: 6, algae_film: 7, azure_film: 10 })) {
  texture(name);
  const lie = face([0, 0, 16, 16]);
  model(name, {
    ambientocclusion: false,
    render_type: 'minecraft:cutout',
    textures: { all: tile(name), particle: tile(name) },
    elements: [{ from: [0, 14.4, 0], to: [16, 14.4, 16], shade_direction_override: 'up', light_emission: light, faces: { up: lie, down: lie } }],
  });
  model(name + '_item', { parent: 'minecraft:item/generated', textures: { layer0: tile(name) } });
  block(name, floating(light, [0, 13, 0, 16, 15, 16]), turned(name), { item: name + '_item' });
}

/* -------------------------------------------------------------- plants */

const plant = (name, elements, lift = 0, picture = name) => {
  if (picture === name) texture(name);
  const up = ([x, y, z]) => [x, +(y + lift).toFixed(3), z];
  model(name, {
    parent: 'minecraft:block/block',
    ambientocclusion: false,
    render_type: 'minecraft:cutout',
    textures: { all: tile(picture), particle: tile(picture) },
    elements: elements.map((e) => ({ ...e, from: up(e.from), to: up(e.to), ...(e.rotation && { rotation: { ...e.rotation, origin: up(e.rotation.origin) } }) })),
  });
};
const standing = (light, height) => ({
  template: 'minecraft:moss_carpet',
  properties: { occludes: false, hardness: 0, sounds: 'minecraft:azalea', light },
  shapes: { default: [[0.15, 0, 0.15, 0.85, height, 0.85]] },
  collision_shapes: { default: [] },
});
// Horsetails stand on each other, so all the blocks of one share its shift, which the template of a flower brings.
for (const models of Object.values(HORSETAIL)) for (const [name, elements] of Object.entries(models)) plant(name, elements, 0, 'whistling_horsetail');
const pick = (models, turns = [0]) => Object.keys(models).flatMap((name) => turns.map((y) => ({ model: tile(name), ...(y && { y }) })));
block(
  'whistling_horsetail',
  { ...standing(0, 1), template: 'minecraft:poppy', state_properties: { above: flag, below: flag } },
  {
    variants: {
      'above=false,below=false': pick(HORSETAIL.alone, [0, 90, 180, 270]),
      'above=true,below=false': pick(HORSETAIL.foot),
      'above=true,below=true': pick(HORSETAIL.middle),
      'above=false,below=true': pick(HORSETAIL.top),
    },
  },
);
plant('embercup', EMBERCUP);
const warm = standing(11, 0.6);
warm.properties.random_ticks = true;
block('embercup', warm, turned('embercup'));
plant('snowmelt_lily', LILY, 14.6);
block('snowmelt_lily', floating(7, [2, 13, 2, 14, 16, 14]), turned('snowmelt_lily'));

/* ------------------------------------------------- items, effect, steam */

const item = (id, definition) => {
  shown.push(id);
  assert(names.every((all) => all['item.deepwild.' + id]), id + ' has no name');
  json(data, 'horizon/item/' + id, { template: 'minecraft:feather', ...definition });
  put(assets, `textures/item/${id}.png`, ITEMS[id]);
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: own('item/' + id) } });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: own('item/' + id) } });
};
// Both warm whoever eats or drinks them, see WARMED in springs/bath.rs.
item('hot_water_bottle', {
  max_stack_size: 16,
  components: {
    'minecraft:consumable': { consume_seconds: 1.6, animation: 'drink', sound: 'minecraft:entity.generic.drink', has_consume_particles: false },
    'minecraft:use_remainder': { id: 'minecraft:glass_bottle' },
  },
});
item('spring_egg', { components: { 'minecraft:consumable': {}, 'minecraft:food': { nutrition: 6, saturation: 7.2 } } });
assert(names.every((all) => all['effect.deepwild.warmed']));
json(data, 'horizon/mob_effect/warmed', { category: 'beneficial', color: 0xe4843f });
put(assets, 'textures/mob_effect/warmed.png', EFFECT);
PUFFS.forEach((png, i) => put(assets, `textures/particle/steam_${i}.png`, png));
SPOUTS.forEach((png, i) => put(assets, `textures/particle/spout_${i}.png`, png));
const particle = (name, sprites, lifetime, size) =>
  json(assets, 'particles/' + name, { textures: sprites.map((_, i) => own(`${sprites === SPOUTS ? 'spout' : 'steam'}_${i}`)), 'horizon:behaviour': { lifetime, size } });
// Over a pool, in the plume of a geyser, and its water. springs/steam.rs moves them.
particle('steam', PUFFS, 100, [0.3, 0.55]);
particle('plume', PUFFS, 70, [0.8, 1.5]);
particle('spout', SPOUTS, 18, [0.5, 0.95]);

/* -------------------------------------------------------------- recipes */

const dye = (from, to, count = 1) =>
  json(data, `recipe/${to}_dye_from_${from}`, { type: 'minecraft:crafting_shapeless', group: to + '_dye', ingredients: [own(from)], result: { id: `minecraft:${to}_dye`, ...(count > 1 && { count }) } });
for (const [from, to] of [['rust', 'orange'], ['ochre', 'yellow'], ['algae', 'green']]) {
  dye(from + '_mat', to, 2);
  dye(from + '_film', to);
}
dye('azure_film', 'cyan');
const shaped = (id, pattern, count) => json(data, 'recipe/' + id, { type: 'minecraft:crafting_shaped', category: 'building', key: { '#': own('travertine') }, pattern, result: { id: own(id), count } });
const carved = (id, count) => json(data, `recipe/${id}_from_travertine_stonecutting`, { type: 'minecraft:stonecutting', ingredient: own('travertine'), result: { id: own(id), ...(count > 1 && { count }) } });
shaped('travertine_slab', ['###'], 6);
shaped('travertine_stairs', ['#  ', '## ', '###'], 4);
carved('travertine_slab', 2);
carved('travertine_stairs', 1);

const tag = (name, values) => json(new URL('data/minecraft/tags/', mod), 'block/' + name, { values: values.map(own) });
tag('speleothems', ['pointed_travertine']);
tag('enables_bubble_column_push_up', ['geyser']);
tag('stairs', ['travertine_stairs']);
tag('slabs', ['travertine_slab']);
const pickaxe = new URL('data/minecraft/tags/block/mineable/pickaxe.json', mod);
const mined = JSON.parse(readFileSync(pickaxe));
const stones = ['travertine', 'travertine_rim', 'travertine_slab', 'travertine_stairs', 'pointed_travertine', 'geyser', 'sinter'].map(own);
mined.values = [...new Set([...mined.values, ...stones])];
writeFileSync(pickaxe, JSON.stringify(mined, null, 2) + '\n');

// The creative tab is written by design/build.py, which runs before this.
const tab = new URL('horizon/creative_tab/deepwild.json', data);
const all = JSON.parse(readFileSync(tab));
all.items = [...new Set([...all.items, ...shown.map(own)])];
writeFileSync(tab, JSON.stringify(all, null, 2) + '\n');
console.log(`Wrote Hot Springs: ${shown.length} things in the creative tab.`);
