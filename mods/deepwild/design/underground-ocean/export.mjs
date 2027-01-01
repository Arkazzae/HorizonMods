// node export.mjs: writes the blocks, plants, things and animals of the Underground Ocean, with their models, textures,
// loot, recipes and names, into the mod. design/build.py has to run before it.
import { existsSync, readFileSync } from 'node:fs';
import { put } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { EFFECT, ITEMS, TILES } from './blocks.mjs';
import { MOBS } from './mobs.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const shown = [];
/** Names in English and Polish. */
const names = {};
const named = (key, en, pl) => { names[key] = [en, pl]; };
const texture = (name) => { put(assets, `textures/block/${name}.png`, TILES[name]); return tile(name); };
const model = (name, value) => { json(assets, 'models/block/' + name, value); return tile(name); };
const icon = (id, look) => json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: look } });
const flat = (id, layer) => { json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: layer } }); return own('item/' + id); };
const picture = (id, name = id) => { put(assets, `textures/item/${id}.png`, ITEMS[name]); return own('item/' + id); };

/* ---------------------------------------------------------------- loot */

const some = (min, max) => ({ type: 'minecraft:uniform', min, max });
const drop = (name, more) => ({ type: 'minecraft:item', name: name.includes(':') ? name : own(name), ...more });
const itself = (id) => [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: [drop(id)] }];
const sheared = (id) => [{ rolls: 1, condition: 'minecraft:tool/can_shear', entries: [drop(id)] }];

/* -------------------------------------------------------------- blocks */

/** `looks` are the variants of the block state, `face` the model of its item. */
function block(id, [en, pl], { definition, looks, face, pools = itself(id), item = id }) {
  named('block.deepwild.' + id, en, pl);
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, { variants: looks });
  json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', pools });
  if (face) { icon(item, face); shown.push(own(id)); }
}
const states = (properties, first) => ({
  state_properties: Object.fromEntries(Object.entries(properties).map(([name, values]) => [name, values === 'boolean' ? { type: 'boolean' } : { type: 'enum', values }])),
  default_state: first,
});
const cube = (name) => model(name, { parent: 'minecraft:block/cube_all', textures: { all: texture(name) } });

const stone = cube('river_stone');
block('river_stone', ['River Stone', 'Kamień rzeczny'], { definition: { template: 'minecraft:cobblestone', properties: { hardness: 1.5, requires_tool: true } }, looks: { '': { model: stone } }, face: stone });
const silt = cube('silt');
block('silt', ['Silt', 'Muł'], { definition: { template: 'minecraft:mud', properties: { hardness: 0.5 }, shapes: { default: [[0, 0, 0, 1, 1, 1]] }, collision_shapes: { default: [[0, 0, 0, 1, 1, 1]] } }, looks: { '': { model: silt } }, face: silt });

// Prismarine in a wall is a picture of the lumps over the rock of the game.
const SIDES = ['down', 'up', 'north', 'south', 'west', 'east'];
const shell = (key) => ({ from: [0, 0, 0], to: [16, 16, 16], faces: Object.fromEntries(SIDES.map((side) => [side, { texture: key, cullface: side }])) });
for (const [rock, id, hardness, said] of [
  ['stone', 'stone_prismarine_ore', 3, ['Prismarine in Stone', 'Pryzmaryn w kamieniu']],
  ['deepslate', 'deepslate_prismarine_ore', 4.5, ['Prismarine in Deepslate', 'Pryzmaryn w łupku']],
]) {
  const looks = [0, 1, 2].map((i) => model(`${id}_${i}`, {
    parent: 'minecraft:block/block', render_type: 'minecraft:cutout',
    textures: { particle: 'minecraft:block/' + rock, rock: 'minecraft:block/' + rock, lumps: texture(`vein_${rock}_${i}`) },
    elements: [shell('#rock'), shell('#lumps')],
  }));
  const shards = { type: 'minecraft:alternatives', children: [
    drop(id, { condition: 'minecraft:tool/can_silk_touch' }),
    drop('minecraft:prismarine_shard', { modifier: [{ type: 'minecraft:set_count', count: some(1, 2) }, { type: 'minecraft:apply_bonus', enchantment: 'minecraft:fortune', formula: 'minecraft:ore_drops' }, { type: 'minecraft:explosion_decay' }] }),
  ] };
  block(id, said, { definition: { template: 'minecraft:' + (rock === 'stone' ? 'andesite' : 'tuff'), properties: { hardness, requires_tool: true, sounds: 'minecraft:' + rock } }, looks: { '': looks.map((look) => ({ model: look })) }, face: looks[0], pools: [{ rolls: 1, entries: [shards] }] });
}

// A chimney on the bottom of the sea. The mouth of it is open, and bubbles rise from there.
const [side, top] = [texture('vent_side'), texture('vent_top')];
const vent = [false, true].map((open) => model(open ? 'vent_open' : 'vent', { parent: 'minecraft:block/cube_bottom_top', textures: { side, bottom: side, top: open ? top : side } }));
block('vent', ['Black Smoker', 'Dymnik'], {
  definition: { template: 'minecraft:basalt', properties: { hardness: 2, requires_tool: true, sounds: 'minecraft:basalt', random_ticks: true }, ...states({ open: 'boolean' }, { open: 'false', axis: 'y' }), state_light: { properties: ['open'], values: { true: 5, false: 0 }, default: 0 } },
  looks: { 'open=false': { model: vent[0] }, 'open=true': { model: vent[1] } }, face: vent[1],
});

/* -------------------------------------------------------------- plants */

/** Plants share their block with water. */
const plant = (more = {}, properties = {}) => ({ template: 'minecraft:dead_tube_coral_fan', properties: { occludes: false, hardness: 0, requires_tool: false, sounds: 'minecraft:seagrass', ...properties }, collision_shapes: { default: [] }, ...more });
const cross = (name) => model(name, { parent: 'minecraft:block/cross', ambientocclusion: false, render_type: 'minecraft:cutout', textures: { cross: texture(name) } });
const turned = (look, all = [0, 90]) => all.map((y) => ({ model: look, ...(y && { y }) }));
const quad = (from, to, faces, rotation) => ({ from, to, shade: false, faces: Object.fromEntries(Object.entries(faces).map(([face, [texture, uv]]) => [face, { texture, uv }])), ...(rotation && { rotation }) });
const ROUND = ['south', 'north', 'east', 'west'];

const [root, stem] = [cross('star_root'), cross('star_stem')];
block('star_kelp', ['Star Kelp', 'Gwiezdna listownica'], {
  definition: { ...plant({ shapes: { default: [[0.2, 0, 0.2, 0.8, 1, 0.8]] }, ...states({ root: 'boolean' }, { root: 'false' }) }), item: false, pick_item: own('star_bud') },
  looks: { 'root=true': turned(root), 'root=false': turned(stem) }, pools: [],
});
// A bud as thick as a fist, with four leaves around it. It goes dark when somebody has taken its breath.
texture('star_bud');
const bud = (lit) => model(lit ? 'star_bud' : 'star_bud_dark', {
  parent: 'minecraft:block/block', ambientocclusion: false, render_type: 'minecraft:cutout', textures: { particle: tile('star_bud'), bud: tile('star_bud'), stem },
  elements: [
    { from: [5, 6, 5], to: [11, 12, 11], ...(lit && { light_emission: 14 }), shade: !lit, faces: Object.fromEntries(SIDES.map((face) => [face, { texture: '#bud', uv: lit ? [0, 0, 6, 6] : [0, 8, 6, 14] }])) },
    ...[['z', 1, 'south', 'north'], ['z', -1, 'north', 'south'], ['x', 1, 'east', 'west'], ['x', -1, 'west', 'east']].map(([axis, way, front, back]) => {
      const at = 8 + way * 3.4, flatways = axis === 'z';
      const [from, to] = flatways ? [[4, 4, at], [12, 14, at]] : [[at, 4, 4], [at, 14, 12]];
      return quad(from, to, { [front]: ['#bud', [8, 0, 16, 10]], [back]: ['#bud', [16, 0, 8, 10]] }, { origin: [flatways ? 8 : at, 4, flatways ? at : 8], axis: flatways ? 'x' : 'z', angle: way * (flatways ? 1 : -1) * 22.5 });
    }),
    ...[45, -45].map((angle) => quad([0.8, 0, 8], [15.2, 7, 8], { south: ['#stem', [0, 9, 16, 16]], north: ['#stem', [16, 9, 0, 16]] }, { origin: [8, 8, 8], axis: 'y', angle })),
  ],
});
const buds = [bud(false), bud(true)];
picture('star_bud');
block('star_bud', ['Star Bud', 'Gwiezdny pąk'], {
  definition: {
    ...plant({ shapes: { default: [[0.2, 0, 0.2, 0.8, 0.9, 0.8]] }, ...states({ lit: 'boolean' }, { lit: 'true' }), state_light: { properties: ['lit'], values: { true: 11, false: 0 }, default: 0 } }, { random_ticks: true }),
    components: { 'minecraft:food': { nutrition: 1, saturation: 0.6, can_always_eat: true }, 'minecraft:consumable': { consume_seconds: 0.8 } },
  },
  looks: { 'lit=false': turned(buds[0]), 'lit=true': turned(buds[1]) }, face: flat('star_bud', own('item/star_bud')),
});

// Ribbons lie over in a current.
const WAYS = ['none', 'south', 'west', 'north', 'east'];
const ribbon = (half, leans) => {
  const low = half === 'low' ? 0 : -16, key = texture('ribbon_' + half);
  const rotation = (angle) => (leans ? { origin: [8, low, 8], axis: 'x', angle } : undefined);
  return model(`ribbon_${half}${leans ? '_leaning' : ''}`, {
    parent: 'minecraft:block/block', ambientocclusion: false, render_type: 'minecraft:cutout', textures: { particle: key, leaf: key },
    elements: [
      quad([0, 0, 8], [16, 16, 8], { south: ['#leaf', [0, 0, 16, 16]], north: ['#leaf', [16, 0, 0, 16]] }, rotation(36)),
      quad([8, 0, 0], [8, 16, 16], { east: ['#leaf', [0, 0, 16, 16]], west: ['#leaf', [16, 0, 0, 16]] }, rotation(36)),
    ],
  });
};
const ribbons = ['low', 'top'].map((half) => [ribbon(half, false), ribbon(half, true)]);
block('ribbon_weed', ['Ribbon Weed', 'Wstęgowiec'], {
  definition: plant({ shapes: { default: [[0.1, 0, 0.1, 0.9, 0.9, 0.9]] }, ...states({ half: ['lower', 'upper'], flow: WAYS }, { half: 'lower', flow: 'none' }) }),
  looks: Object.fromEntries(['lower', 'upper'].flatMap((half, i) => WAYS.map((flow, n) => [`flow=${flow},half=${half}`, n ? { model: ribbons[i][1], ...(n > 1 && { y: (n - 1) * 90 }) } : { model: ribbons[i][0] }]))),
  face: flat('ribbon_weed', tile('ribbon_low')), pools: [{ rolls: 1, condition: { type: 'minecraft:all_of', terms: ['minecraft:tool/can_shear', { type: 'minecraft:block_state_property', block: own('ribbon_weed'), properties: { half: 'lower' } }] }, entries: [drop('ribbon_weed')] }],
});

const worms = cross('tube_worm');
block('tube_worms', ['Tube Worms', 'Rurkowce'], { definition: plant({ shapes: { default: [[0.1, 0, 0.1, 0.9, 0.9, 0.9]] } }), looks: { '': turned(worms) }, face: flat('tube_worms', worms), pools: sheared('tube_worms') });

// The bell is hollow: four walls with an inside, and four petals that turn outwards. A mirror inside is the air it holds.
for (const name of ['bell', 'bell_air', 'bell_buds', 'bell_stem']) texture(name);
const wall = (from, to, [front, back], outside, inside, rotation) => quad(from, to, { [front]: ['#bell', outside], [back]: ['#bell', inside] }, rotation);
const all = (uv, key = '#bell') => Object.fromEntries(ROUND.map((face) => [face, [key, uv]]));
const OUT = [0, 0, 8, 7], IN = [8, 0, 16, 7], PETAL = [0, 7, 8, 10], LINING = [8, 7, 16, 10];
const turn = (axis, angle, origin) => ({ axis, angle, origin });
const bell = (air) => model('bell_' + air, {
  parent: 'minecraft:block/block', ambientocclusion: false, render_type: 'minecraft:cutout', textures: { particle: tile('bell'), bell: tile('bell'), stem: tile('bell_stem'), air: tile('bell_air') },
  elements: [
    quad([7, 12, 7], [9, 16, 9], all([7, 7, 9, 11], '#stem')),
    quad([5, 11, 5], [11, 12, 11], { up: ['#bell', [0, 10, 6, 16]], ...all([0, 15, 6, 16]) }),
    quad([4, 11, 4], [12, 11, 12], { up: ['#bell', [0, 0, 8, 1]], down: ['#bell', [8, 0, 16, 1]] }),
    { ...quad([7, 6, 7], [9, 11, 9], { ...all([6, 10, 8, 15]), down: ['#bell', [6, 12, 8, 14]] }), ...(air && { light_emission: 9 }) },
    wall([4, 4, 12], [12, 11, 12], ['south', 'north'], OUT, IN), wall([4, 4, 4], [12, 11, 4], ['north', 'south'], OUT, IN),
    wall([12, 4, 4], [12, 11, 12], ['east', 'west'], OUT, IN), wall([4, 4, 4], [4, 11, 12], ['west', 'east'], OUT, IN),
    wall([4, 1, 12], [12, 4, 12], ['south', 'north'], PETAL, LINING, turn('x', -35, [8, 4, 12])), wall([4, 1, 4], [12, 4, 4], ['north', 'south'], PETAL, LINING, turn('x', 35, [8, 4, 4])),
    wall([12, 1, 4], [12, 4, 12], ['east', 'west'], PETAL, LINING, turn('z', 35, [12, 4, 8])), wall([4, 1, 4], [4, 4, 12], ['west', 'east'], PETAL, LINING, turn('z', -35, [4, 4, 8])),
    ...(air ? [quad([4, 4 + (3 - air) * 1.6, 4], [12, 4 + (3 - air) * 1.6, 12], { down: ['#air', [0, 0, 8, 8]], up: ['#air', [0, 0, 8, 8]] })] : []),
  ],
});
const bells = [0, 1, 2, 3].map(bell);
picture('air_bell', 'bell');
block('air_bell', ['Air Bell', 'Dzwonnica'], {
  definition: plant({ shapes: { default: [[0.2, 0, 0.2, 0.8, 1, 0.8]] }, ...states({ air: ['0', '1', '2', '3'] }, { air: '3' }), state_light: { properties: ['air'], values: { 0: 2, 1: 4, 2: 5, 3: 6 }, default: 0 } }, { random_ticks: true }),
  looks: Object.fromEntries(bells.map((look, air) => ['air=' + air, { model: look }])), face: flat('air_bell', own('item/air_bell')), pools: sheared('air_bell'),
});
const [bare, budding] = [cross('bell_stem'), cross('bell_buds')];
block('air_bell_stem', ['Air Bell', 'Dzwonnica'], {
  definition: { ...plant({ shapes: { default: [[0.3, 0, 0.3, 0.7, 1, 0.7]] }, ...states({ buds: 'boolean' }, { buds: 'false' }) }), item: false, pick_item: own('air_bell') },
  looks: { 'buds=false': turned(bare), 'buds=true': turned(budding) }, pools: [],
});

/* -------------------------------------------------------------- things */

function item(id, said, name, { template = 'minecraft:leather', components = {}, ...more } = {}) {
  named('item.deepwild.' + id, ...said);
  icon(id, flat(id, picture(id, name)));
  json(data, 'horizon/item/' + id, { template, components, ...more });
  shown.push(own(id));
}
const food = (nutrition, saturation) => ({ 'minecraft:food': { nutrition, saturation }, 'minecraft:consumable': {} });
item('blind_fish', ['Blind Fish', 'Ślepa ryba'], 'blind_fish', { components: food(1, 0.2) });
item('glass_fish', ['Glass Fish', 'Szklanka'], 'glass_fish', { components: food(1, 0.2) });
item('raw_eel', ['Raw Eel', 'Surowy węgorz'], 'eel', { components: food(2, 0.4) });
item('cooked_eel', ['Cooked Eel', 'Pieczony węgorz'], 'cooked_eel', { components: food(6, 7.2) });
item('raw_catfish', ['Raw Catfish', 'Surowy wąsacz'], 'catfish', { components: food(3, 1.8) });
item('cooked_catfish', ['Cooked Catfish', 'Pieczony wąsacz'], 'cooked_catfish', { components: food(8, 12.8) });
for (const fish of ['blind_fish', 'glass_fish']) item(fish + '_bucket', fish === 'blind_fish' ? ['Bucket of Blind Fish', 'Wiadro ze ślepą rybą'] : ['Bucket of Glass Fish', 'Wiadro ze Szklanką'], fish + '_bucket', { max_stack_size: 1 });
item('lanternfish_light', ['Lanternfish Light', 'Światło Latarnika'], 'lure', { rarity: 'uncommon', components: { 'minecraft:lore': [{ translate: 'tip.deepwild.lanternfish_light', color: 'gray', italic: false }] } });
named('tip.deepwild.lanternfish_light', 'Something in the deep follows it', 'W głębinie coś za nim podąża');
item('leviathan_scale', ['Leviathan Scale', 'Łuska Lewiatana'], 'scale', { rarity: 'rare' });
item('abyssal_helmet', ['Abyssal Helmet', 'Hełm głębinowy'], 'helmet', {
  max_stack_size: 1, rarity: 'rare',
  components: {
    'minecraft:equippable': { slot: 'head', equip_sound: 'minecraft:item.armor.equip_turtle' },
    'minecraft:enchantable': { value: 10 },
    'minecraft:attribute_modifiers': [{ id: own('armor'), type: 'minecraft:armor', amount: 3, operation: 'add_value', slot: 'head' }],
    'minecraft:max_damage': 407, 'minecraft:damage': 0, 'minecraft:repairable': { items: own('leviathan_scale') },
    'minecraft:lore': [{ translate: 'tip.deepwild.abyssal_helmet', color: 'gray', italic: false }],
  },
});
named('tip.deepwild.abyssal_helmet', 'Withstands Pressure', 'Znosi Ciśnienie');
// On a head it is a shell of scales with the light on its brow. The pixels come from the pictures of the two things.
const plain = (name) => ({ type: 'minecraft:model', model: own('item/' + name) });
const plate = (from, to, shade = [5, 5]) => ({ from, to, faces: Object.fromEntries(SIDES.map((face) => [face, { texture: '#scale', uv: [shade[0], shade[1], shade[0] + 5, shade[1] + 5] }])) });
json(assets, 'models/item/abyssal_helmet_worn', {
  textures: { scale: own('item/leviathan_scale'), light: own('item/lanternfish_light'), particle: own('item/leviathan_scale') },
  display: { head: { scale: [1.6, 1.6, 1.6] } },
  elements: [
    plate([5, 12.6, 5], [11, 13.6, 11], [4, 4]), plate([4.6, 12.9, 7], [11.4, 14, 9], [3, 6]),
    plate([4.7, 9.4, 4.7], [5.3, 13, 11.3], [6, 7]), plate([10.7, 9.4, 4.7], [11.3, 13, 11.3], [6, 7]), plate([5.3, 8.6, 10.7], [10.7, 13, 11.3], [5, 8]),
    plate([5.3, 11.4, 4.7], [10.7, 13, 5.3], [4, 5]),
    { from: [7.2, 12, 3.9], to: [8.8, 13.6, 4.9], light_emission: 12, faces: Object.fromEntries(SIDES.map((face) => [face, { texture: '#light', uv: [7, 5, 10, 8] }])) },
  ],
});
json(assets, 'items/abyssal_helmet', { model: { type: 'minecraft:select', property: 'minecraft:display_context', cases: [{ when: 'head', model: plain('abyssal_helmet_worn') }], fallback: plain('abyssal_helmet') } });

named('effect.deepwild.pressure', 'Pressure', 'Ciśnienie');
json(data, 'horizon/mob_effect/pressure', { category: 'harmful', color: 0x2450a0 });
put(assets, 'textures/mob_effect/pressure.png', EFFECT);
named('biome.deepwild.underground_ocean', 'Underground Ocean', 'Podziemny Ocean');
named('biome.deepwild.flooded_caves', 'Flooded Caves', 'Zalane Jaskinie');

/* ------------------------------------------------------------- recipes */

const recipe = (id, value) => json(data, 'recipe/' + id, value);
for (const [raw, done] of [['raw_eel', 'cooked_eel'], ['raw_catfish', 'cooked_catfish']]) for (const [type, name, time] of [['smelting', '', 200], ['smoking', '_from_smoking', 100], ['campfire_cooking', '_from_campfire_cooking', 600]]) {
  recipe(done + name, { type: 'minecraft:' + type, category: 'food', cookingtime: time, experience: 0.35, ingredient: own(raw), result: { id: own(done) } });
}
recipe('abyssal_helmet', { type: 'minecraft:crafting_shaped', category: 'equipment', pattern: ['SSS', 'SLS'], key: { S: own('leviathan_scale'), L: own('lanternfish_light') }, result: { id: own('abyssal_helmet') } });

/* ---------------------------------------------------------------- mobs */

const hears = JSON.parse(readFileSync(new URL('sounds.json', assets)));
for (const [id, m] of Object.entries(MOBS)) {
  named('entity.deepwild.' + id, ...m.name);
  named(`item.deepwild.${id}_spawn_egg`, m.name[0] + ' Spawn Egg', 'Jajo przyzywające: ' + m.name[1]);
  for (const [sound, [heard, ...said]] of Object.entries(m.sounds)) {
    hears[`entity.${id}.${sound}`] = { sounds: [heard], subtitle: `subtitles.deepwild.entity.${id}.${sound}` };
    named(`subtitles.deepwild.entity.${id}.${sound}`, ...said);
  }
  json(data, 'horizon/entity_type/' + id, {
    template: 'minecraft:drowned', width: m.size[0], height: m.size[1],
    attributes: {
      'minecraft:max_health': m.health, 'minecraft:movement_speed': 0.5, 'minecraft:follow_range': 32,
      'minecraft:knockback_resistance': id === 'leviathan' ? 1 : id === 'catfish' ? 0.7 : 0, 'minecraft:armor': m.armor ?? 0, 'minecraft:attack_damage': 0,
    },
    sounds: { ambient: 'none', hurt: own(`entity.${id}.hurt`), death: own(`entity.${id}.death`), step: 'none' },
    shadow_radius: 0, allowed_in_peaceful: !m.monster,
  });
  const egg = id + '_spawn_egg';
  spawnEgg(id, m.egg);
  icon(egg, flat(egg, own('item/' + egg)));
  json(data, 'horizon/item/' + egg, { template: 'minecraft:pig_spawn_egg', components: { 'minecraft:entity_data': { id: own(id) } } });
  shown.push(own(egg));
}
// What lies along the back of the Leviathan and takes the blows there. Nobody sees or hears it, and it has no egg.
named('entity.deepwild.leviathan_back', ...MOBS.leviathan.name);
json(data, 'horizon/entity_type/leviathan_back', {
  template: 'minecraft:drowned', width: 6.6, height: 5.6,
  attributes: { 'minecraft:max_health': 400, 'minecraft:movement_speed': 0, 'minecraft:knockback_resistance': 1, 'minecraft:attack_damage': 0 },
  sounds: { ambient: 'none', hurt: 'none', death: 'none', step: 'none' },
  shadow_radius: 0, allowed_in_peaceful: true,
});
put(assets, 'sounds.json', JSON.stringify(hears, null, 2) + '\n');
const roast = { type: 'minecraft:furnace_smelt', condition: { type: 'minecraft:any_of', terms: [
  { type: 'minecraft:entity_properties', entity: 'this', predicate: { 'minecraft:flags': { is_on_fire: true } } },
  { type: 'minecraft:entity_properties', entity: 'direct_attacker', predicate: { 'minecraft:equipment': { mainhand: { predicates: { 'minecraft:enchantments': [{ enchantments: '#minecraft:smelts_loot' }] } } } } },
] } };
const looting = { type: 'minecraft:enchanted_count_increase', enchantment: 'minecraft:looting', count: some(0, 1) };
const falls = (id, ...pools) => json(data, 'loot_table/entities/' + id, { type: 'minecraft:entity', pools });
const bones = { rolls: 1, condition: { type: 'minecraft:random_chance', chance: 0.05 }, entries: [drop('minecraft:bone_meal')] };
falls('blind_fish', { rolls: 1, entries: [drop('blind_fish')] }, bones);
falls('glass_fish', { rolls: 1, entries: [drop('glass_fish')] }, bones);
falls('crevice_eel', { rolls: 1, entries: [drop('raw_eel', { modifier: [{ type: 'minecraft:set_count', count: some(1, 2) }, roast, looting] })] });
falls('catfish', { rolls: 1, entries: [drop('raw_catfish', { modifier: [{ type: 'minecraft:set_count', count: some(2, 3) }, roast, looting] })] });
falls('lantern_fish', { rolls: 1, condition: { type: 'minecraft:random_chance', chance: 0.5 }, entries: [drop('lanternfish_light')] });
falls('leviathan', { rolls: 1, entries: [drop('leviathan_scale', { modifier: [{ type: 'minecraft:set_count', count: some(6, 10) }, looting] })] });

/* ---------------------------------------------------------- tags, names */

const union = (path, values) => {
  const file = new URL(`data/minecraft/tags/${path}.json`, mod);
  const all = existsSync(file) ? JSON.parse(readFileSync(file)) : { replace: false, values: [] };
  json(mod, `data/minecraft/tags/${path}`, { ...all, values: [...new Set([...all.values, ...values.map(own)])] });
};
union('block/mineable/pickaxe', ['river_stone', 'stone_prismarine_ore', 'deepslate_prismarine_ore', 'vent']);
union('block/mineable/shovel', ['silt']);
union('block/enables_bubble_column_push_up', ['vent']);
union('item/fishes', ['blind_fish', 'glass_fish', 'raw_eel', 'raw_catfish', 'cooked_eel', 'cooked_catfish']);
for (const tag of ['cat_food', 'ocelot_food']) union('item/' + tag, ['blind_fish', 'glass_fish', 'raw_eel', 'raw_catfish']);
for (const tag of ['head_armor', 'equippable', 'durability']) union('item/enchantable/' + tag, ['abyssal_helmet']);
for (const tag of ['is_cave', 'is_overworld']) union('worldgen/biome/' + tag, ['underground_ocean', 'flooded_caves']);

['en_us', 'pl_pl'].forEach((lang, i) => {
  const old = JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets)));
  json(assets, 'lang/' + lang, { ...old, ...Object.fromEntries(Object.entries(names).map(([key, said]) => [key, said[i]])) });
});
// The creative tab is written by design/build.py, which runs before this.
const tab = JSON.parse(readFileSync(new URL('horizon/creative_tab/deepwild.json', data)));
tab.items = [...new Set([...tab.items, ...shown])];
json(data, 'horizon/creative_tab/deepwild', tab);
console.log(`Wrote the Underground Ocean: ${shown.length} things in the creative tab.`);
