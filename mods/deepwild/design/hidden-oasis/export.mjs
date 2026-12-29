// node export.mjs: writes the blocks of the Hidden Oasis, with their models, textures, loot, recipes and names, into the mod.
import assert from 'node:assert';
import { readFileSync } from 'node:fs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { put } from '../../../../shared/mobs/rig.mjs';
import { FLORA, PIXELS } from './flora.mjs';
import { ICONS } from './gifts.mjs';
import { BEAM, COMMON, GLOW } from './palette.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/hidden-oasis/assets/deepwild/models/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
const named = (key) => assert(names.every((all) => all[key]), key + ' has no name');

const model = (name, value) => json(assets, 'models/block/' + name, value);
const picture = (name, px, frames = 1) => put(assets, `textures/block/${name}.png`, encodePng(16, 16 * frames, px));
const texture = (...all) => all.forEach((name) => picture(name, PIXELS[name]));
const texturesOf = (name) => JSON.parse(readFileSync(new URL(name + '.json', drawn))).textures;
/** A model that flora.mjs draws. */
const plant = (name, more) => ({ parent: 'minecraft:block/block', ambientocclusion: false, render_type: 'minecraft:cutout', textures: texturesOf(name), elements: FLORA[name], ...more });
const flat = (id, layer) => {
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: layer } });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: own('item/' + id) } });
};
const solid = (id, shows = id) => json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: tile(shows) } });
const shown = [];
const thing = (id, more) => ({ type: 'minecraft:item', name: id.includes(':') ? id : own(id), ...more });
/** What a block needs besides its models. `loot` are the entries of what it drops, by itself when it is left out. */
function block(id, definition, states, loot = [thing(id)]) {
  if (definition.item !== false) shown.push(id);
  named('block.deepwild.' + id);
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, states);
  const pools = [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: loot }];
  json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', ...(loot.length && { pools }) });
}
const one = (name) => ({ variants: { '': { model: tile(name) } } });
const turned = (name) => ({ variants: { '': [0, 90, 180, 270].map((y) => ({ model: tile(name), ...(y && { y }) })) } });
const parts = (boxes) => boxes.map((box) => box.map((v) => v / 16));
const either = (...entries) => [{ type: 'minecraft:alternatives', children: entries }];
const count = (min, max) => ({ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } });
const kept = (id) => thing(id, { condition: 'minecraft:tool/can_silk_touch' });
const flag = { type: 'boolean' };
const values = (...all) => ({ type: 'enum', values: all });

/* ---------------------------------------------------------- fulgurite */

// See oasis/light.rs. The crust and the dull glass are one model, and over it lies one with only the glass, which glows
// in the colour of the hour.
const hex = (list) => list.split(' ').map((h) => parseInt(h, 16));
const glass = hex(COMMON.glass);
const HOURS = Object.keys(GLOW);
texture('fulgurite', 'fulgurite_glass', 'fulgurite_mouth', 'fulgurite_seam');
for (const [glow, { ramp }] of Object.entries(GLOW))
  for (const name of ['fulgurite', 'fulgurite_glass']) {
    const to = hex(ramp);
    const px = Buffer.alloc(1024);
    for (let i = 0; i < 256; i++) {
      const step = glass.indexOf(PIXELS[name].readUInt32BE(i * 4) >>> 8);
      if (step >= 0) px.writeUInt32BE(to[step] * 256 + 255, i * 4);
    }
    picture(`${name}_${glow}`, px);
  }
const WAYS = ['up', 'down', 'north', 'south', 'east', 'west'];
const only = (side) => Object.fromEntries(WAYS.map((way) => [way, String(way === side)]));
const grown = (at, by) => at.map((v) => v + by);
const tubes = [];
for (const part of ['core', ...WAYS, 'tip', 'stub']) {
  const name = 'fulgurite_' + part;
  // A tube that only goes up or down is an open end.
  const when = part === 'core' ? null : part === 'tip' ? only('up') : part === 'stub' ? only('down') : { [part]: 'true' };
  const base = plant(name);
  model(name, base);
  tubes.push({ ...(when && { when }), apply: { model: tile(name) } });
  for (const [glow, { emission }] of Object.entries(GLOW)) {
    model(`${name}_${glow}`, {
      ...base,
      textures: Object.fromEntries(Object.entries(base.textures).map(([key, picture]) => [key, `${picture}_${glow}`])),
      elements: base.elements.map((e) => ({ ...e, from: grown(e.from, -0.02), to: grown(e.to, 0.02), light_emission: emission, shade_direction_override: 'up' })),
    });
    tubes.push({ when: { ...when, glow }, apply: { model: tile(`${name}_${glow}`) } });
  }
}
const joined = Object.fromEntries([...WAYS, 'torn'].map((way) => [way, flag]));
const glow = values('dark', ...HOURS);
const ARM = { up: [5, 12, 5, 11, 16, 11], down: [5, 0, 5, 11, 4, 11], north: [5, 5, 0, 11, 11, 4], south: [5, 5, 12, 11, 11, 16], east: [12, 5, 5, 16, 11, 11], west: [0, 5, 5, 4, 11, 11] };
const SORTED = [...WAYS].sort();
const tubeShapes = Object.fromEntries(
  Array.from({ length: 64 }, (_, bits) => SORTED.map((_, i) => Boolean((bits >> i) & 1))).map((on) => [on.join(','), parts([[4, 4, 4, 12, 12, 12], ...SORTED.filter((_, i) => on[i]).map((way) => ARM[way])])]),
);
const broken = [
  count(1, 3),
  { type: 'minecraft:apply_bonus', enchantment: 'minecraft:fortune', formula: 'minecraft:uniform_bonus_count', parameters: { bonusMultiplier: 1 } },
  { type: 'minecraft:limit_count', limit: { max: 4, min: 1 } },
];
const shards = thing('fulgurite_shard', { modifier: broken });
const LIT = ['down', 'east', 'glow', 'north', 'south', 'up', 'west'];
block(
  'fulgurite',
  {
    template: 'minecraft:glass',
    properties: { occludes: false, hardness: 0.3, sounds: 'minecraft:amethyst_block', random_ticks: true },
    shapes: { properties: SORTED, values: tubeShapes },
    state_properties: { ...joined, glow },
    default_state: { glow: 'dark' },
    // Only the open ends are lamps. The rest lies in the rock, and shaders take only so many lamps from one place.
    state_light: {
      properties: LIT,
      values: Object.fromEntries(WAYS.filter((way) => way !== 'down').flatMap((way) => HOURS.map((hour) => [LIT.map((key) => (key === 'glow' ? hour : String(key === way))).join(','), GLOW[hour].light]))),
      default: 0,
    },
  },
  { multipart: tubes },
  either(kept('fulgurite'), shards),
);
model('fulgurite_item', plant('fulgurite_core', { elements: ['core', 'up', 'down'].flatMap((part) => FLORA['fulgurite_' + part]) }));
solid('fulgurite', 'fulgurite_item');

// In the ground it lies inside a whole block of what is there, one block for every kind of rock, like an ore.
for (const way of WAYS) for (const part of ['mouth', 'seam']) model(`fulgurite_${part}_${way}`, plant(`fulgurite_${part}_${way}`));
const SOFT = ['sand', 'red_sand'];
const HARD = ['sandstone', 'smooth_sandstone', 'red_sandstone', 'smooth_red_sandstone', 'terracotta', 'orange_terracotta', 'white_terracotta', 'yellow_terracotta', 'stone', 'granite', 'deepslate'];
for (const rock of [...SOFT, ...HARD]) {
  const id = 'fulgurite_' + rock;
  const soft = SOFT.includes(rock);
  const part = (name, when) => ({ when, apply: { model: tile(name) } });
  block(
    id,
    {
      template: 'minecraft:' + (soft ? 'dirt' : rock),
      properties: { random_ticks: true, hardness: soft ? 0.5 : rock === 'deepslate' ? 3 : 1.2, ...(soft && { sounds: 'minecraft:sand' }) },
      state_properties: joined,
    },
    {
      multipart: [
        { apply: { model: 'minecraft:block/' + rock } },
        ...WAYS.flatMap((way, i) => [
          part('fulgurite_seam_' + way, { [way]: 'true' }),
          part('fulgurite_mouth_' + way, { [way]: 'true' }),
          // A dead end shows as a mouth on the side that it points to.
          part('fulgurite_mouth_' + WAYS[i ^ 1], only(way)),
        ]),
      ],
    },
    either(kept(id), shards),
  );
  const mouth = plant('fulgurite_mouth_up');
  model(id + '_item', {
    parent: 'minecraft:block/block',
    render_type: 'minecraft:cutout',
    textures: { ...mouth.textures, rock: 'minecraft:block/' + (rock.startsWith('smooth_') ? rock.slice(7) + '_top' : rock), particle: 'minecraft:block/' + (rock.startsWith('smooth_') ? rock.slice(7) + '_top' : rock) },
    elements: [
      { from: [0, 0, 0], to: [16, 16, 16], faces: Object.fromEntries(WAYS.map((way) => [way, { uv: [0, 0, 16, 16], texture: '#rock' }])) },
      ...['up', 'south', 'east'].flatMap((way) => FLORA['fulgurite_mouth_' + way]),
    ],
  });
  solid(id, id + '_item');
}

// The light under an open end, block by block.
const beams = { 'glow=dark': { model: 'minecraft:block/air' } };
for (const [hour, [colour, alpha]] of Object.entries(BEAM)) {
  const px = Buffer.alloc(1024);
  for (let v = 0; v < 16; v++)
    for (let u = 0; u < 16; u++) {
      const near = 1 - Math.abs(u - 7.5) / 8;
      px.writeUInt32BE(colour * 256 + Math.round(alpha * near ** 1.2 * (0.86 + 0.14 * (((u * 5) % 3) / 2))), (v * 16 + u) * 4);
    }
  const name = 'shaft_' + hour;
  picture(name, px);
  const face = { uv: [0, 0, 16, 16], texture: '#all' };
  const sheet = { from: [0, 0, 8], to: [16, 16, 8], shade: false, light_emission: 15, faces: { north: face, south: face } };
  model(name, {
    render_type: 'minecraft:translucent',
    ambientocclusion: false,
    textures: { all: tile(name), particle: tile(name) },
    elements: [0, 45, 90, -45].map((angle) => ({ ...sheet, ...(angle && { rotation: { origin: [8, 8, 8], x: 0, y: angle, z: 0 } }) })),
  });
  beams['glow=' + hour] = { model: tile(name) };
}
block(
  'shaft',
  {
    template: 'minecraft:glass',
    item: false,
    properties: { occludes: false, hardness: 0, sounds: 'minecraft:amethyst_block', replaceable: true },
    shapes: { default: [] },
    collision_shapes: { default: [] },
    state_properties: { glow, lamp: flag },
    state_light: { properties: ['glow', 'lamp'], values: Object.fromEntries(HOURS.map((hour) => [hour + ',true', GLOW[hour].light])), default: 0 },
  },
  { variants: beams },
  [],
);

model('fulgurite_shard', plant('fulgurite_stub'));
put(assets, 'textures/item/fulgurite_shard.png', ICONS.fulgurite_shard);
flat('fulgurite_shard', own('item/fulgurite_shard'));
block(
  'fulgurite_shard',
  {
    template: 'minecraft:moss_carpet',
    properties: { occludes: false, hardness: 0.1, sounds: 'minecraft:amethyst_cluster' },
    shapes: { default: parts([[4, 0, 4, 12, 13, 12]]) },
    collision_shapes: { default: [] },
  },
  turned('fulgurite_shard'),
);

/* -------------------------------------------------------------- sands */

texture('wet_sand', 'sprouting_sand', 'loose_sand', 'poured_sand');
model('wet_sand', { parent: 'minecraft:block/cube_all', textures: { all: tile('wet_sand') } });
model('sprouting_sand', { parent: 'minecraft:block/cube_bottom_top', textures: { top: tile('sprouting_sand'), side: tile('wet_sand'), bottom: tile('wet_sand') } });
const SAND = { template: 'minecraft:dirt', properties: { hardness: 0.5, sounds: 'minecraft:sand' } };
block('wet_sand', SAND, turned('wet_sand'));
solid('wet_sand');
block('sprouting_sand', SAND, turned('sprouting_sand'), either(kept('sprouting_sand'), thing('wet_sand')));
solid('sprouting_sand');
const LAYERS = [1, 2, 3, 4, 5, 6, 7, 8];
for (const n of LAYERS) {
  const side = { uv: [0, 16 - n * 2, 16, 16], texture: '#all' };
  const top = { uv: [0, 0, 16, 16], texture: '#all' };
  model('loose_sand_' + n, {
    parent: 'minecraft:block/block',
    textures: { all: tile('loose_sand'), particle: tile('loose_sand') },
    elements: [{ from: [0, 0, 0], to: [16, n * 2, 16], faces: { up: { ...top, ...(n === 8 && { cullface: 'up' }) }, down: { ...top, cullface: 'down' }, ...Object.fromEntries(WAYS.slice(2).map((way) => [way, { ...side, cullface: way }])) } }],
  });
}
const layers = (of) => Object.fromEntries(LAYERS.map((n) => ['l' + n, of(n)]));
const piled = { properties: ['layers'], values: layers((n) => [[0, 0, 0, 1, n / 8, 1]]) };
block(
  'loose_sand',
  {
    ...SAND,
    properties: { ...SAND.properties, occludes: false },
    shapes: piled,
    collision_shapes: piled,
    state_properties: { layers: values(...Object.keys(layers(String))) },
    default_state: { layers: 'l8' },
  },
  { variants: Object.fromEntries(LAYERS.map((n) => ['layers=l' + n, { model: tile('loose_sand_' + n) }])) },
  [thing('loose_sand', { condition: { type: 'minecraft:match_block', blocks: own('loose_sand'), state: { layers: 'l8' } } })],
);
solid('loose_sand', 'loose_sand_8');

// Falling sand moves five pixels a tick, and the grains around it seven.
const FRAMES = 16;
for (const [name, speed] of [['sandfall', 5], ['sandspray', 7]]) {
  const px = Buffer.alloc(1024 * FRAMES);
  for (let frame = 0; frame < FRAMES; frame++)
    for (let v = 0; v < 16; v++) {
      const row = (v - frame * speed + 160) % 16;
      PIXELS[name].copy(px, (frame * 16 + v) * 64, row * 64, row * 64 + 64);
    }
  picture(name, px, FRAMES);
  put(assets, `textures/block/${name}.png.mcmeta`, JSON.stringify({ animation: { frametime: 1 } }, null, 2) + '\n');
}
const rope = (y) => ({ from: [6, y, 6], to: [10, 16, 10], faces: Object.fromEntries(['north', 'east', 'south', 'west'].map((way, i) => [way, { uv: [i * 4, 0, i * 4 + 4, 16 - y], texture: '#rope' }])) });
const spray = (y, r) => [45, -45].map((angle) => ({ from: [8 - r, y, 8], to: [8 + r, 16, 8], rotation: { origin: [8, 8, 8], x: 0, y: angle, z: 0 }, shade: false, faces: Object.fromEntries(['north', 'south'].map((way) => [way, { uv: [0, 0, 16, 16 - y], texture: '#spray' }])) }));
const pour = (elements) => ({ parent: 'minecraft:block/block', render_type: 'minecraft:cutout', ambientocclusion: false, textures: { rope: tile('sandfall'), spray: tile('sandspray'), particle: tile('poured_sand'), all: tile('poured_sand') }, elements });
model('sandfall_body', pour([rope(0), ...spray(0, 6)]));
model('sandfall_foot', pour([rope(5), ...spray(5, 8), ...FLORA.sand_heap]));
const plantlike = (more) => ({ occludes: false, hardness: 0, sounds: 'minecraft:azalea', ...more });
// Nobody can carry falling sand, but builders find it in the creative tab.
block(
  'sandfall',
  {
    template: 'minecraft:moss_carpet',
    properties: plantlike({ sounds: 'minecraft:sand' }),
    shapes: { default: parts([[4, 0, 4, 12, 16, 12]]) },
    collision_shapes: { default: [] },
    state_properties: { part: values('body', 'foot') },
    default_state: { part: 'foot' },
  },
  { variants: { 'part=body': { model: tile('sandfall_body') }, 'part=foot': { model: tile('sandfall_foot') } } },
  [],
);
solid('sandfall', 'sandfall_foot');

/* ------------------------------------------------------------- plants */

// See oasis/plants.rs.
const wild = (box, more) => ({ template: 'minecraft:moss_carpet', properties: plantlike({ random_ticks: true }), shapes: { default: parts([box]) }, collision_shapes: { default: [] }, ...more });
texture('papyrus', 'papyrus_stalk', 'prickly_pear', 'night_queen');
for (const name of ['papyrus', 'papyrus_stalk']) model(name, plant(name));
block('papyrus', wild([2, 0, 2, 14, 15, 14]), one('papyrus'));
flat('papyrus', tile('papyrus'));
block('papyrus_stalk', wild([5, 0, 5, 11, 16, 11], { item: false }), one('papyrus_stalk'), [thing('papyrus')]);
// The four fruits are the last elements of the drawing.
const pear = FLORA.prickly_pear;
model('prickly_pear', plant('prickly_pear'));
model('prickly_pear_bare', plant('prickly_pear', { elements: pear.slice(0, -4) }));
block(
  'prickly_pear',
  wild([2, 0, 5, 14, 15, 11], { state_properties: { ripe: flag }, default_state: { ripe: 'false' } }),
  { variants: Object.fromEntries([['false', 'prickly_pear_bare'], ['true', 'prickly_pear']].flatMap(([ripe, name]) => [[`ripe=${ripe}`, [0, 90, 180, 270].map((y) => ({ model: tile(name), ...(y && { y }) }))]])) },
);
solid('prickly_pear');
for (const name of ['night_queen_open', 'night_queen_shut']) model(name, plant(name));
block(
  'night_queen',
  wild([3, 0, 3, 13, 16, 13], { state_properties: { open: flag }, default_state: { open: 'false' }, state_light: { properties: ['open'], values: { true: 9 }, default: 0 } }),
  { variants: { 'open=false': { model: tile('night_queen_shut') }, 'open=true': { model: tile('night_queen_open') } } },
);
solid('night_queen', 'night_queen_open');

shown.push('prickly_pear_fruit');
named('item.deepwild.prickly_pear_fruit');
json(data, 'horizon/item/prickly_pear_fruit', { template: 'minecraft:feather', components: { 'minecraft:consumable': {}, 'minecraft:food': { nutrition: 3, saturation: 3.6 } } });
put(assets, 'textures/item/prickly_pear_fruit.png', ICONS.prickly_pear_fruit);
flat('prickly_pear_fruit', own('item/prickly_pear_fruit'));

/* ----------------------------------------------- recipes, tags, loot */

const recipe = (id, type, more) => json(data, 'recipe/' + id, { type: 'minecraft:' + type, ...more });
recipe('fulgurite', 'crafting_shaped', { category: 'building', key: { '#': own('fulgurite_shard') }, pattern: ['##', '##'], result: { id: own('fulgurite') } });
recipe('paper_from_papyrus', 'crafting_shaped', { category: 'misc', key: { '#': own('papyrus') }, pattern: ['###'], result: { count: 3, id: 'minecraft:paper' } });
recipe('magenta_dye_from_prickly_pear_fruit', 'crafting_shapeless', { category: 'misc', ingredients: [own('prickly_pear_fruit')], result: { id: 'minecraft:magenta_dye' } });

const tag = (path, all) => json(mod, 'data/minecraft/tags/block/' + path, { values: all.map(own) });
const hosts = (rocks) => rocks.map((rock) => 'fulgurite_' + rock);
const sands = ['wet_sand', 'sprouting_sand', 'loose_sand'];
tag('mineable/shovel', [...sands, ...hosts(SOFT)]);
tag('sand', sands);
tag('supports_vegetation', ['wet_sand', 'sprouting_sand']);
const pickaxe = 'data/minecraft/tags/block/mineable/pickaxe';
const tools = JSON.parse(readFileSync(new URL(pickaxe + '.json', mod)));
json(mod, pickaxe, { ...tools, values: [...new Set([...tools.values, ...['fulgurite', 'fulgurite_shard', ...hosts(HARD)].map(own)])] });

// What is left of a caravan that broke through the sand: water, food for the way, and what it was going to sell.
const some = (id, weight, min = 1, max = min) => thing(id.includes(':') ? id : 'minecraft:' + id, { weight, ...(max > 1 && { modifier: count(min, max) }) });
json(data, 'loot_table/chests/lost_caravan', {
  type: 'minecraft:chest',
  pools: [
    { rolls: { type: 'minecraft:uniform', min: 2, max: 4 }, entries: [some('gold_ingot', 12, 1, 5), some('emerald', 12, 1, 4), some('lapis_lazuli', 10, 3, 8), some('copper_ingot', 10, 2, 7), some('amethyst_shard', 8, 2, 5), some('diamond', 3, 1, 2), some('golden_apple', 3), some('golden_horse_armor', 5), some('saddle', 6), some('name_tag', 5)] },
    { rolls: { type: 'minecraft:uniform', min: 3, max: 6 }, entries: [some('leather', 12, 1, 4), some('string', 12, 2, 6), some('paper', 10, 2, 7), some('bone', 12, 1, 5), some('white_wool', 8, 1, 4), some('lead', 6), some('glass_bottle', 8, 1, 3), some('dried_kelp', 8, 2, 6), some('deepwild:fulgurite_shard', 10, 2, 5)] },
  ],
});
json(data, 'loot_table/archaeology/lost_caravan', {
  type: 'minecraft:archaeology',
  pools: [{ rolls: 1, entries: [some('explorer_pottery_sherd', 2), some('prize_pottery_sherd', 2), some('friend_pottery_sherd', 1), some('gold_nugget', 3), some('emerald', 2), some('stick', 3), some('bone', 3), some('bowl', 2), some('deepwild:fulgurite_shard', 3)] }],
});

// What a jerboa digs up for seeds. See oasis/fauna/jerboa.rs.
json(data, 'loot_table/gameplay/jerboa_digging', {
  type: 'minecraft:gift',
  pools: [{ rolls: 1, entries: [some('deepwild:fulgurite_shard', 10, 1, 2), some('gold_nugget', 10, 2, 5), some('bone', 8), some('flint', 8), some('deepwild:prickly_pear_fruit', 8, 1, 2), some('beetroot_seeds', 5), some('emerald', 2), some('explorer_pottery_sherd', 1)] }],
});

// The creative tab is written by design/build.py, which runs before this.
const tab = 'horizon/creative_tab/deepwild';
const items = JSON.parse(readFileSync(new URL(tab + '.json', data)));
json(data, tab, { ...items, items: [...new Set([...items.items, ...shown.map(own)])] });
console.log(`Wrote the Hidden Oasis: ${shown.length} things in the creative tab.`);
