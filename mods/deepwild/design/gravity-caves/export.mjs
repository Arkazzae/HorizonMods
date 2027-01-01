// node export.mjs: writes the blocks and items of the Gravity Caves, with their models, textures, loot, recipes and names,
// into the mod. Run blocks.mjs first.
import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
import { put } from '../../../../shared/mobs/rig.mjs';
import { DUST, EFFECT, LOFTITE, THREADS } from './gifts.mjs';
import { MOBS } from './mobs.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/gravity-caves/assets/deepwild/textures/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
const named = (key) => assert(names.every((all) => all[key]), key + ' has no name');
const shown = [];

/** Copies a picture of blocks.mjs. */
const texture = (name, from = name) => {
  mkdirSync(new URL('textures/block/', assets), { recursive: true });
  copyFileSync(new URL(from + '.png', drawn), new URL(`textures/block/${name}.png`, assets));
  return tile(name);
};
const model = (name, value) => { json(assets, 'models/block/' + name, value); return tile(name); };
const cube = (name, from = name) => model(name, { parent: 'minecraft:block/cube_all', textures: { all: texture(name, from) } });
const flat = (id, layer) => {
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: layer } });
  return own('item/' + id);
};
const icon = (id, look) => json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: look } });

/* ---------------------------------------------------------------- loot */

const drop = (name, more) => ({ type: 'minecraft:item', name: own(name), ...more });
const silk = (id) => drop(id, { condition: 'minecraft:tool/can_silk_touch' });
const pool = (...entries) => [{ rolls: 1, entries }];
const itself = (id) => [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: [drop(id)] }];
const ore = (id) =>
  pool({
    type: 'minecraft:alternatives',
    children: [silk(id), drop('loftite', { modifier: [{ type: 'minecraft:apply_bonus', enchantment: 'minecraft:fortune', formula: 'minecraft:ore_drops' }, { type: 'minecraft:explosion_decay' }] })],
  });

/* -------------------------------------------------------------- blocks */

/** `looks` are the variants of the block state, `face` the model of its item. */
function block(id, { definition, looks, face, pools = itself(id) }) {
  named('block.deepwild.' + id);
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, { variants: looks });
  icon(id, face);
  json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', pools });
  shown.push(own(id));
}
const WAYS = ['down', 'still', 'up'];
const states = (property, values, first) => ({ state_properties: { [property]: { type: 'enum', values } }, default_state: { [property]: first } });
const rock = (hardness, more) => ({ template: 'minecraft:tuff', properties: { hardness, sounds: 'minecraft:deepslate', requires_tool: true, ...more } });

const noctite = cube('noctite');
block('noctite', { definition: rock(2.5), looks: { '': [{ model: noctite, weight: 3 }, { model: cube('noctite_folds'), weight: 2 }] }, face: noctite });
for (const [id, from] of [['dusty_noctite', 'noctite_dust'], ['deepslate_noctite', 'noctite_edge']]) {
  const look = cube(id, from);
  block(id, { definition: rock(2.5), looks: { '': { model: look } }, face: look });
}

// Ores glow a little, as redstone does. The one in deepslate is a picture of the lumps over the block of the game.
const shining = { light: 6 };
const loftite = cube('loftite_ore');
block('loftite_ore', { definition: rock(4, shining), looks: { '': { model: loftite } }, face: loftite, pools: ore('loftite_ore') });
const SIDES = ['down', 'up', 'north', 'south', 'west', 'east'];
const shell = (key) => ({ from: [0, 0, 0], to: [16, 16, 16], faces: Object.fromEntries(SIDES.map((side) => [side, { texture: key, cullface: side }])) });
const lumps = model('deepslate_loftite_ore', {
  parent: 'minecraft:block/block',
  render_type: 'minecraft:cutout',
  textures: { particle: 'minecraft:block/deepslate', rock: 'minecraft:block/deepslate', lumps: texture('loftite_lumps') },
  elements: [shell('#rock'), shell('#lumps')],
});
block('deepslate_loftite_ore', { definition: rock(5, shining), looks: { '': { model: lumps } }, face: lumps, pools: ore('deepslate_loftite_ore') });
const store = cube('loftite_block');
block('loftite_block', { definition: rock(3, { light: 11, sounds: 'minecraft:amethyst_block' }), looks: { '': { model: store } }, face: store });

// The foreign rock is as hard as it looks.
const HARD = { hardness: 18, explosion_resistance: 1200, sounds: 'minecraft:netherite_block' };
const umbrite = cube('umbrite');
block('umbrite', { definition: rock(18, HARD), looks: { '': [{ model: umbrite }, { model: cube('umbrite_other') }] }, face: umbrite });
const broken = cube('broken_umbrite', 'umbrite_fresh');
block('broken_umbrite', { definition: rock(18, HARD), looks: { '': { model: broken } }, face: broken });
/** A block with a picture for each way that things fall. `ends` is for its top and bottom. */
const leaning = (id, from, ends, more) => {
  const looks = Object.fromEntries(WAYS.map((way) => [way, model(`${id}_${way}`, { parent: 'minecraft:block/cube_column', textures: { end: ends, side: texture(`${id}_${way}`, `${from}_${way}`) } })]));
  block(id, { definition: { ...rock(18, { ...HARD, random_ticks: true }), ...states('way', WAYS, 'down'), ...more }, looks: Object.fromEntries(WAYS.map((way) => ['way=' + way, { model: looks[way] }])), face: looks.down });
};
leaning('hollow_umbrite', 'umbrite_hollow', tile('umbrite'));
leaning('dusty_umbrite', 'umbrite_rift', tile('umbrite'));

// A signal turns the lift around.
const lift = Object.fromEntries(['up', 'down'].map((way) => [way, model('gravity_lift_' + way, {
  parent: 'minecraft:block/cube_bottom_top',
  textures: { top: texture(`gravity_lift_top_${way}`, `lift_top_${way}`), side: texture(`gravity_lift_side_${way}`, `lift_side_${way}`), bottom: tile('umbrite') },
})]));
block('gravity_lift', {
  definition: { ...rock(6, { light: 6, sounds: 'minecraft:netherite_block' }), ...states('way', ['up', 'down'], 'up'), components: { 'minecraft:lore': [{ translate: 'tip.deepwild.gravity_lift', color: 'gray', italic: false }] } },
  looks: { 'way=up': { model: lift.up }, 'way=down': { model: lift.down } },
  face: lift.up,
});
named('tip.deepwild.gravity_lift');

// Eight cubes of the foreign rock around a piece of night. They lie close, drift apart, or hang higher.
const corner = (i) => [i & 1, (i >> 1) & 1, i >> 2].map((v) => (v ? 1 : -1));
const SIZES = [5, 4, 4, 5, 4, 5, 5, 4];
const box = (from, to, key, [u, v] = [0, 0]) => {
  const wide = to[0] - from[0];
  return { from, to, faces: Object.fromEntries(SIDES.map((side) => [side, { texture: key, uv: [u, v, u + wide, v + wide] }])) };
};
const heart = (gap, slide) => ({
  parent: 'minecraft:block/block',
  textures: { particle: tile('umbrite'), rock: tile('umbrite'), core: texture('ring_heart_core') },
  elements: [
    box([4.5, 4.5, 4.5], [11.5, 11.5, 11.5], '#core'),
    ...SIZES.map((size, i) => {
      const at = corner(i).map((s, k) => 8 + s * (5.5 + gap) + (k === 1 ? slide : 0));
      return box(at.map((v) => v - size / 2), at.map((v) => v + size / 2), '#rock', [[0, 1], [6, 8], [11, 2], [1, 9], [8, 0], [2, 4], [10, 9], [5, 12]][i]);
    }),
  ],
});
const beats = { down: heart(0.1, -0.5), still: heart(1.2, 0), up: heart(0.5, 1) };
for (const way of WAYS) model('ring_heart_' + way, beats[way]);
// `wild` is the Heart in its Ring, where the tide of the cave is stronger than it is.
const pulls = states('way', WAYS, 'down');
block('ring_heart', {
  definition: {
    template: 'minecraft:lodestone',
    properties: { hardness: 5, explosion_resistance: 1200, light: 8, occludes: false, random_ticks: true, sounds: 'minecraft:lodestone', requires_tool: true },
    state_properties: { ...pulls.state_properties, wild: { type: 'boolean' } },
    default_state: { way: 'down', wild: 'false' },
    shapes: { default: [[0, 0, 0, 1, 1, 1]] },
    components: { 'minecraft:rarity': 'epic', 'minecraft:lore': [{ translate: 'tip.deepwild.ring_heart', color: 'gray', italic: false }] },
  },
  looks: Object.fromEntries(WAYS.map((way) => ['way=' + way, { model: tile('ring_heart_' + way) }])),
  face: tile('ring_heart_still'),
});
named('tip.deepwild.ring_heart');

// Wood that has been in the cave for long turns to rock, a step at a time.
for (const stage of ['fading', 'turning', 'noctite']) {
  const from = stage === 'noctite' ? 'turned' : stage;
  const wood = stage !== 'noctite';
  const properties = wood ? { hardness: stage === 'fading' ? 2 : 2.5 } : { hardness: 3, sounds: 'minecraft:deepslate', requires_tool: true };
  const planks = cube(stage + '_planks', from + '_planks');
  block(stage + '_planks', { definition: { template: wood ? 'minecraft:oak_planks' : 'minecraft:tuff', properties }, looks: { '': { model: planks } }, face: planks });
  const id = stage + '_log';
  const textures = { end: texture(id + '_top', from + '_log_top'), side: texture(id, from + '_log') };
  const standing = model(id, { parent: 'minecraft:block/cube_column', textures });
  const lying = model(id + '_horizontal', { parent: 'minecraft:block/cube_column_horizontal', textures });
  block(id, {
    definition: { template: wood ? 'minecraft:oak_log' : 'minecraft:basalt', properties },
    looks: { 'axis=x': { model: lying, x: 90, y: 90 }, 'axis=y': { model: standing }, 'axis=z': { model: lying, x: 90 } },
    face: standing,
  });
}

// Threads on the floor and the roof. What is slack on one of them is taut on the other.
for (const [name, png] of Object.entries(THREADS)) {
  put(assets, `textures/block/silver_threads_${name}.png`, png);
  model('silver_threads_' + name, { parent: 'minecraft:block/cross', ambientocclusion: false, render_type: 'minecraft:cutout', textures: { cross: tile('silver_threads_' + name) } });
}
const LEAN = { down: ['slack', 'taut'], still: ['loose', 'loose'], up: ['taut', 'slack'] };
block('silver_threads', {
  definition: {
    template: 'minecraft:spore_blossom',
    properties: { light: 0, random_ticks: true, sounds: 'minecraft:cobweb' },
    shapes: { properties: ['hangs'], values: { false: [[0.1, 0, 0.1, 0.9, 0.8, 0.9]], true: [[0.1, 0.2, 0.1, 0.9, 1, 0.9]] } },
    collision_shapes: { default: [] },
    state_properties: { way: { type: 'enum', values: WAYS }, hangs: { type: 'boolean' } },
    default_state: { way: 'down', hangs: 'false' },
  },
  looks: Object.fromEntries(WAYS.flatMap((way) => [0, 1].map((hangs) => [`hangs=${!!hangs},way=${way}`, { model: tile('silver_threads_' + LEAN[way][hangs]), ...(hangs && { x: 180 }) }]))),
  face: flat('silver_threads', tile('silver_threads_loose')),
  pools: [{ rolls: 1, condition: { type: 'minecraft:any_of', terms: ['minecraft:tool/can_silk_touch', { type: 'minecraft:match_tool', predicate: { items: 'minecraft:shears' } }] }, entries: [drop('silver_threads')] }],
});

/* ------------------------------------------------- items, effect, air */

named('item.deepwild.loftite');
put(assets, 'textures/item/loftite.png', LOFTITE);
json(data, 'horizon/item/loftite', { template: 'minecraft:raw_gold', rarity: 'uncommon' });
icon('loftite', flat('loftite', own('item/loftite')));
shown.push(own('loftite'));

named('effect.deepwild.weightless');
json(data, 'horizon/mob_effect/weightless', { category: 'beneficial', color: 0x85a3c2 });
put(assets, 'textures/mob_effect/weightless.png', EFFECT);
for (const [name, frames] of Object.entries(DUST)) {
  frames.forEach((png, i) => put(assets, `textures/particle/${name}_${i}.png`, png));
  json(assets, 'particles/' + name, { textures: frames.map((_, i) => own(`${name}_${i}`)), 'horizon:behaviour': { lifetime: 160, size: [0.1, 0.16] } });
}

/* ------------------------------------------------------------- recipes */

const recipe = (id, value) => json(data, 'recipe/' + id, value);
const shaped = (id, pattern, key, category = 'building', count = 1) => recipe(id, { type: 'minecraft:crafting_shaped', category, pattern, key, result: { id: own(id), ...(count > 1 && { count }) } });
shaped('loftite_block', ['###', '###', '###'], { '#': own('loftite') });
recipe('loftite_from_block', { type: 'minecraft:crafting_shapeless', category: 'misc', ingredients: [own('loftite_block')], result: { id: own('loftite'), count: 9 } });
shaped('gravity_lift', ['ULU', 'URU', 'UUU'], { U: own('umbrite'), L: own('loftite_block'), R: 'minecraft:redstone' }, 'redstone');
for (const stage of ['fading', 'turning', 'noctite']) recipe(stage + '_planks', { type: 'minecraft:crafting_shapeless', category: 'building', group: 'planks', ingredients: [own(stage + '_log')], result: { id: own(stage + '_planks'), count: 4 } });
// Tipped arrows follow from the lingering potion by themselves.
named('item.minecraft.potion.effect.weightlessness');
const SECONDS = { potion: 45, splash_potion: 45, lingering_potion: 45 };
for (const [item, seconds] of Object.entries(SECONDS)) {
  for (const kind of item === 'potion' ? [''] : [item === 'splash_potion' ? 'splash_' : 'lingering_']) named(`item.minecraft.${kind}potion.effect.weightlessness`);
  recipe(`brewing/${item}_weightless`, {
    type: 'minecraft:brewing',
    input: { item: 'minecraft:' + item, potion_contents: { potions: 'minecraft:awkward' } },
    output: { id: 'minecraft:' + item, components: { 'minecraft:potion_contents': { custom_color: 0x85a3c2, custom_name: 'weightlessness', custom_effects: [{ id: own('weightless'), duration: seconds * 20 }] } } },
    reagent: { item: own('loftite') },
  });
}

/* ----------------------------------------------------- the lost chest */

const some = (min, max) => ({ type: 'minecraft:uniform', min, max });
const loot = (weight, name, count) => ({ type: 'minecraft:item', name, weight, ...(count && { modifier: [{ type: 'minecraft:set_count', count }] }) });
json(data, 'loot_table/chests/drifting_mine', {
  type: 'minecraft:chest',
  pools: [
    { rolls: some(3, 5), entries: [loot(5, 'minecraft:iron_ingot', some(2, 5)), loot(4, 'minecraft:gold_ingot', some(1, 4)), loot(4, 'minecraft:redstone', some(4, 9)), loot(3, own('loftite'), some(2, 5)), loot(2, 'minecraft:diamond', some(1, 3)), loot(1, 'minecraft:golden_apple')] },
    { rolls: some(2, 4), entries: [loot(4, 'minecraft:rail', some(4, 8)), loot(4, 'minecraft:torch', some(3, 10)), loot(3, 'minecraft:bread', some(1, 3)), loot(2, own('noctite_planks'), some(2, 6)), loot(2, 'minecraft:name_tag'), loot(1, 'minecraft:recovery_compass')] },
  ],
});

/* ---------------------------------------------------------------- mobs */

const hears = JSON.parse(readFileSync(new URL('sounds.json', assets)));
/** Names and subtitles in both languages. The other names are written by hand. */
const names2 = {};
for (const [id, m] of Object.entries(MOBS)) {
  names2['entity.deepwild.' + id] = m.name;
  names2[`item.deepwild.${id}_spawn_egg`] = [m.name[0] + ' Spawn Egg', 'Jajo przyzywające: ' + m.name[1]];
  for (const [sound, [heard, ...said]] of Object.entries(m.sounds)) {
    hears[`entity.${id}.${sound}`] = { sounds: [heard], subtitle: `subtitles.deepwild.entity.${id}.${sound}` };
    names2[`subtitles.deepwild.entity.${id}.${sound}`] = said;
  }
  json(data, 'horizon/entity_type/' + id, {
    template: m.monster ? 'minecraft:zombie' : 'minecraft:wolf',
    width: m.size[0],
    height: m.size[1],
    attributes: {
      'minecraft:max_health': m.health,
      'minecraft:movement_speed': 0.2,
      'minecraft:follow_range': 32,
      'minecraft:knockback_resistance': m.stands,
      'minecraft:armor': m.armor,
      'minecraft:attack_damage': 0,
    },
    sounds: { ambient: 'none', hurt: own(`entity.${id}.hurt`), death: own(`entity.${id}.death`), step: 'none' },
    shadow_radius: m.shadow,
    allowed_in_peaceful: !m.monster,
  });
  const egg = id + '_spawn_egg';
  put(assets, `textures/item/${egg}.png`, m.egg);
  icon(egg, flat(egg, own('item/' + egg)));
  json(data, 'horizon/item/' + egg, { template: 'minecraft:pig_spawn_egg', components: { 'minecraft:entity_data': { id: own(id) } } });
  shown.push(own(egg));
}
put(assets, 'sounds.json', JSON.stringify(hears, null, 2) + '\n');
['en_us', 'pl_pl'].forEach((lang, i) => json(assets, 'lang/' + lang, { ...names[i], ...Object.fromEntries(Object.entries(names2).map(([key, said]) => [key, said[i]])) }));
const falls = (id, ...pools) => json(data, 'loot_table/entities/' + id, { type: 'minecraft:entity', pools });
falls('ring_keeper', { rolls: 1, entries: [loot(1, own('loftite'), some(6, 10))] }, { rolls: 1, entries: [loot(1, own('broken_umbrite'), some(4, 7))] });
falls('shardling', { rolls: 1, entries: [loot(1, own('broken_umbrite'), some(0, 1))] });
falls('tardigrade');

// The creative tab is written by design/build.py, which runs before this.
const tab = JSON.parse(readFileSync(new URL('horizon/creative_tab/deepwild.json', data)));
tab.items = [...new Set([...tab.items, ...shown])];
json(data, 'horizon/creative_tab/deepwild', tab);
console.log(`Wrote Gravity Caves: ${shown.length} things in the creative tab.`);
