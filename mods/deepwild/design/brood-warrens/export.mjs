// node export.mjs: writes the blocks and the acid of the Brood Warrens into the mod.
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { put } from '../../../../shared/mobs/rig.mjs';
import { MASK, MASK_BOXES, MEMBRANE, SHIELD, SHIELD_BOXES } from './gear.mjs';
import { BUBBLES, DROPS, FLECKS, ITEMS, SCYTHE } from './items.mjs';
import { EGGS, MOBS, SCENT, SOUNDS } from './mobs.mjs';
import { PROPS, ROOTS } from './props.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/brood-warrens/assets/deepwild/textures/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const model = (name, value) => json(assets, 'models/block/' + name, value);
const texture = (...names) => {
  mkdirSync(new URL('textures/block/', assets), { recursive: true });
  for (const name of names)
    for (const end of ['.png', '.png.mcmeta']) {
      const from = new URL(name + end, drawn);
      if (existsSync(from)) copyFileSync(from, new URL('textures/block/' + name + end, assets));
    }
};

/* --------------------------------------------------------------- names */

const NAMES = {
  'block.deepwild.brood_flesh': ['Brood Flesh', 'Mięso gniazda'],
  'block.deepwild.brood_bumps': ['Swollen Brood Flesh', 'Nabrzmiałe mięso gniazda'],
  'block.deepwild.brood_flesh_vein': ['Veined Brood Flesh', 'Żyłkowane mięso gniazda'],
  'block.deepwild.gizzard_stone': ['Gizzard Stone', 'Kamień żołądkowy'],
  'block.deepwild.brood_slime': ['Brood Slime', 'Śluz gniazda'],
  'block.deepwild.chitin': ['Chitin Block', 'Blok chityny'],
  'block.deepwild.chitin_rib': ['Chitin Rib', 'Żebro z chityny'],
  'block.deepwild.chitin_bricks': ['Chitin Bricks', 'Cegły z chityny'],
  'block.deepwild.acid': ['Acid', 'Kwas'],
  'block.deepwild.acid_gland': ['Acid Gland', 'Gruczoł kwasu'],
  'block.deepwild.cocoon': ['Cocoon', 'Kokon'],
  'block.deepwild.brood_feelers': ['Brood Feelers', 'Czułki'],
  'block.deepwild.brood_fringe': ['Brood Fringe', 'Frędzle gniazda'],
  'block.deepwild.brood_sinew': ['Brood Sinew', 'Ścięgno gniazda'],
  'block.deepwild.brood_eggs': ['Brood Eggs', 'Jaja robali'],
  'block.deepwild.brood_membrane': ['Brood Membrane', 'Błona gniazda'],
  'item.deepwild.acid_bucket': ['Acid Bucket', 'Wiadro kwasu'],
  'item.deepwild.chitin_plate': ['Brood Chitin Plate', 'Płytka chityny z Wylęgarni'],
  'item.deepwild.raw_larva': ['Raw Larva', 'Surowa larwa'],
  'item.deepwild.burrower_claw': ['Burrower Claw', 'Szpon ryjca'],
  'item.deepwild.royal_jelly': ['Royal Jelly', 'Mleczko matki'],
  'item.deepwild.chitin_mask': ['Chitin Mask', 'Maska z chityny'],
  'item.deepwild.chitin_shield': ['Chitin Shield', 'Tarcza z chityny'],
  'item.deepwild.mother_scythe': ["Mother's Scythe", 'Kosa Matki'],
  'effect.deepwild.scent': ['Scent', 'Trop'],
  'biome.deepwild.brood_warrens': ['Brood Warrens', 'Wylęgarnia'],
  'death.attack.deepwild.acid': ['%1$s dissolved in acid', '%1$s rozpuszcza się w kwasie'],
  'death.attack.deepwild.acid.player': ['%1$s dissolved in acid while trying to escape %2$s', '%1$s rozpuszcza się w kwasie, uciekając przed %2$s'],
};
for (const [id, { name, sounds, egg = true }] of Object.entries(MOBS)) {
  NAMES['entity.deepwild.' + id] = name;
  if (egg) NAMES[`item.deepwild.${id}_spawn_egg`] = [name[0] + ' Spawn Egg', 'Jajo przyzywające: ' + name[1]];
  for (const [sound, [, ...said]] of Object.entries(sounds)) NAMES[`subtitles.deepwild.entity.${id}.${sound}`] = said;
}
for (const [sound, [, ...said]] of Object.entries(SOUNDS)) NAMES['subtitles.deepwild.' + sound] = said;
for (const [i, lang] of ['en_us', 'pl_pl'].entries()) {
  const file = new URL(`lang/${lang}.json`, assets);
  const all = JSON.parse(readFileSync(file));
  for (const [key, name] of Object.entries(NAMES)) all[key] = name[i];
  writeFileSync(file, JSON.stringify(all, null, 2) + '\n');
}

/* -------------------------------------------------------------- blocks */

const shown = [];
const survives = { condition: { type: 'minecraft:survives_explosion' } };
/** What a block needs besides its models. `loot` is a list of pools; the block drops itself without one. */
function block(id, definition, states, { item = id, loot } = {}) {
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, states);
  json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', pools: loot ?? [{ rolls: 1, ...survives, entries: [{ type: 'minecraft:item', name: own(id) }] }] });
  shown.push(id);
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: tile(item) } });
}
const cube = (name) => (texture(name), model(name, { parent: 'minecraft:block/cube_all', textures: { all: tile(name) } }));
/** Turned at random like netherrack, so that a wall of it shows no pattern. */
const tossed = (name) => ({ variants: { '': [0, 90, 180, 270].flatMap((x) => [0, 90, 180, 270].map((y) => ({ model: tile(name), ...(x && { x }), ...(y && { y }) }))) } });
const one = (name) => ({ variants: { '': { model: tile(name) } } });
const FLESH = { template: 'minecraft:moss_block', properties: { hardness: 0.6, sounds: 'minecraft:honey_block' } };

for (const name of ['brood_flesh', 'brood_bumps', 'brood_flesh_vein', 'gizzard_stone']) cube(name);
block('brood_flesh', FLESH, tossed('brood_flesh'));
block('brood_bumps', FLESH, tossed('brood_bumps'));
block('brood_flesh_vein', { ...FLESH, properties: { ...FLESH.properties, light: 4 } }, tossed('brood_flesh_vein'));
const silk = 'minecraft:tool/can_silk_touch';
const some = (name, weight, min, max) => ({ type: 'minecraft:item', name: 'minecraft:' + name, weight, modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }] });
block('gizzard_stone', { template: 'minecraft:calcite', properties: { hardness: 2.5, requires_tool: true } }, tossed('gizzard_stone'), {
  loot: [{ rolls: 1, entries: [some('raw_iron', 30, 1, 3), some('raw_copper', 25, 2, 5), some('raw_gold', 20, 1, 3), some('redstone', 12, 3, 6), some('lapis_lazuli', 8, 3, 6), some('diamond', 5, 1, 1)] }],
});
// Whoever walks on it sticks to it a little: `warrens::Slime` in the mod.
texture('slime');
model('brood_slime', { parent: 'minecraft:block/cube_all', textures: { all: tile('slime') } });
block('brood_slime', FLESH, tossed('brood_slime'));

const SHELL = { template: 'minecraft:bone_block', properties: { hardness: 1.6, requires_tool: true } };
cube('chitin');
cube('chitin_bricks');
block('chitin', { ...SHELL, template: 'minecraft:calcite' }, one('chitin'));
block('chitin_bricks', { ...SHELL, template: 'minecraft:calcite' }, one('chitin_bricks'));
texture('chitin_rib', 'chitin_rib_top');
const pillar = { end: tile('chitin_rib_top'), side: tile('chitin_rib') };
model('chitin_rib', { parent: 'minecraft:block/cube_column', textures: pillar });
model('chitin_rib_horizontal', { parent: 'minecraft:block/cube_column_horizontal', textures: pillar });
block('chitin_rib', SHELL, {
  variants: { 'axis=x': { model: tile('chitin_rib_horizontal'), x: 90, y: 90 }, 'axis=y': { model: tile('chitin_rib') }, 'axis=z': { model: tile('chitin_rib_horizontal'), x: 90 } },
});

/* ------------------------------------------------- what grows and hangs */

const PICTURES = { acid_gland: 'acid_gland', cocoon: 'cocoon', feelers: 'feelers', feeler_roots: 'feelers' };
for (const [name, elements] of Object.entries(PROPS)) {
  const picture = PICTURES[name] ?? /^brood_(fringe|sinew)/.exec(name)?.[0] ?? 'brood_egg';
  texture(picture);
  const others = elements.flatMap((e) => Object.values(e.faces).map((f) => f.texture.slice(1))).filter((t) => t !== 'all');
  // Skyreach knows a block by the picture of its first face, so what makes it special comes before the skin it grows from.
  const own = (e) => Object.values(e.faces).some((f) => f.texture === '#all');
  elements.sort((a, b) => own(b) - own(a));
  model(name, { parent: 'minecraft:block/block', ambientocclusion: false, render_type: 'minecraft:cutout', textures: { all: tile(picture), particle: tile(picture), ...Object.fromEntries(others.map((t) => [t, tile(t)])) }, elements });
}
const turns = (name) => [0, 90, 180, 270].map((y) => ({ model: tile(name), ...(y && { y }) }));
const thing = (light, [x, y, z, a, b, c], more = {}) => ({
  template: 'minecraft:glass',
  properties: { occludes: false, hardness: 0.3, sounds: 'minecraft:honey_block', light },
  shapes: { default: [[x, y, z, a, b, c].map((v) => v / 16)] },
  ...more,
});
const soft = { collision_shapes: { default: [] } };
block('acid_gland', thing(14, [4, 3, 4, 12, 16, 12]), { variants: { '': turns('acid_gland') } });
// Whatever the brood has caught is still in there. Silk Touch keeps it closed.
block('cocoon', thing(0, [3, 0, 3, 13, 15, 13]), { variants: { '': turns('cocoon') } }, {
  loot: [
    { rolls: 1, condition: silk, entries: [{ type: 'minecraft:item', name: own('cocoon') }] },
    { rolls: 1, condition: { type: 'minecraft:inverted', term: silk }, entries: [some('string', 1, 2, 4)] },
    { rolls: { type: 'minecraft:uniform', min: 1, max: 2 }, condition: { type: 'minecraft:inverted', term: silk }, entries: [some('bone', 24, 1, 3), some('leather', 16, 1, 2), some('iron_nugget', 16, 3, 9), some('gold_nugget', 12, 3, 9), some('arrow', 10, 2, 6), some('emerald', 6, 1, 3), some('experience_bottle', 5, 1, 2), some('name_tag', 3, 1, 1), some('diamond', 2, 1, 1), some('golden_apple', 1, 1, 1)] },
  ],
});
// Both states keep their roots in the terrain. The block entity draws the moving parts.
const rows = ROOTS.map((row) => '    [' + row.map((v) => v.toFixed(1)).join(', ') + '],');
put(mod, 'src/warrens/feeler_roots.rs', 'const ROOTS: &[[f32; 5]] = &[\n' + rows.join('\n') + '\n];\n');
block('brood_feelers', thing(2, [2, 0, 2, 14, 12, 14], { ...soft, state_properties: { hidden: { type: 'boolean' } }, default_state: { hidden: 'false' } }), one('feeler_roots'), { item: 'feelers' });
block('brood_fringe', thing(0, [1, 2, 1, 15, 16, 15], soft), { variants: { '': ['', '_1', '_2'].flatMap((n) => turns('brood_fringe' + n)) } });
const WIDE = { thick: 6, middle: 4, thin: 2.5 };
block('brood_sinew', {
  template: 'minecraft:moss_block',
  properties: { occludes: false, hardness: 0.6, sounds: 'minecraft:honey_block' },
  state_properties: { thickness: { type: 'enum', values: Object.keys(WIDE) } },
  default_state: { thickness: 'middle' },
  shapes: { properties: ['thickness'], values: Object.fromEntries(Object.entries(WIDE).map(([name, r]) => [name, [[8 - r, 0, 8 - r, 8 + r, 16, 8 + r].map((v) => v / 16)]])) },
}, { variants: Object.fromEntries(Object.keys(WIDE).map((name) => ['thickness=' + name, turns('brood_sinew' + (name === 'middle' ? '' : '_' + name))])) });
block('brood_eggs', thing(5, [1, 0, 1, 15, 12, 15], { state_properties: { eggs: { type: 'enum', values: ['1', '2', '4', 'empty'] } }, default_state: { eggs: '1' } }), {
  variants: Object.fromEntries(['1', '2', '4', 'empty'].map((n) => [`eggs=${n}`, turns('brood_eggs_' + n)])),
}, { item: 'brood_eggs_1', loot: [{ rolls: 1, condition: silk, entries: [{ type: 'minecraft:item', name: own('brood_eggs') }] }] });

// Cut from a wall with shears: `warrens::gear` in the mod. Living things but players run into it, and nobody else.
const full = [[0, 0, 0, 1, 1, 1]];
put(assets, 'textures/block/brood_membrane.png', MEMBRANE);
model('brood_membrane', { parent: 'minecraft:block/cube_all', render_type: 'minecraft:translucent', textures: { all: tile('brood_membrane') } });
block('brood_membrane', {
  template: 'minecraft:glass',
  properties: { occludes: false, hardness: 0.3, sounds: 'minecraft:honey_block' },
  shapes: { default: full },
  collision_shapes: { default: [] },
  collision_context_shapes: { living: { default: full } },
}, one('brood_membrane'));

/* ---------------------------------------------------------------- acid */

// It flows like water, a little slower, and in no fluid tag of the game: what it does to whoever stands in it is our own.
texture('acid_still', 'acid_flow');
json(data, 'horizon/fluid/acid', { sprite: tile('acid_still'), tint: 0xffffffff, light_level: 11, world: { tick_delay: 8 } });
const particle = (name, sprites, lifetime, size) => {
  sprites.forEach((png, i) => put(assets, `textures/particle/${name}_${i}.png`, png));
  json(assets, 'particles/' + name, { textures: sprites.map((_, i) => own(`${name}_${i}`)), 'horizon:behaviour': { lifetime, size } });
};
particle('acid_bubble', BUBBLES, 26, [0.07, 0.13]);
particle('acid_drop', DROPS, 60, [0.08, 0.1]);
particle('acid_fleck', FLECKS, 22, [0.035, 0.08]);
put(assets, 'textures/item/acid_bucket.png', ITEMS.acid_bucket);
json(assets, 'models/item/acid_bucket', { parent: 'minecraft:item/generated', textures: { layer0: 'minecraft:item/bucket', layer1: own('item/acid_bucket') } });
json(assets, 'items/acid_bucket', { model: { type: 'minecraft:model', model: own('item/acid_bucket') } });
shown.push('acid_bucket');

/* --------------------------------------------------------------- things */

/** A thing with a flat picture. `components` say what it can do. */
const item = (id, picture, { template = 'minecraft:leather', components = {}, ...more } = {}) => {
  put(assets, `textures/item/${id}.png`, picture);
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: own('item/' + id) } });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: own('item/' + id) } });
  json(data, 'horizon/item/' + id, { template, components, ...more });
  shown.push(id);
};
const food = (nutrition, saturation, more = {}) => ({ 'minecraft:food': { nutrition, saturation, ...more }, 'minecraft:consumable': {} });
item('chitin_plate', ITEMS.chitin_plate);
item('burrower_claw', ITEMS.burrower_claw);
item('raw_larva', ITEMS.raw_larva, { components: food(2, 0.4) });
item('royal_jelly', ITEMS.royal_jelly, { rarity: 'rare' });

/* ------------------------------------------------------ worn and wielded */

const plain = (name) => ({ type: 'minecraft:model', model: own('item/' + name) });
const adds = (type, amount, slot, id = own(type.split(':')[1])) => ({ id, type, amount, operation: 'add_value', slot });
const lasts = (uses) => ({ 'minecraft:max_damage': uses, 'minecraft:damage': 0, 'minecraft:repairable': { items: own('chitin_plate') } });
/** Boxes with a sheet of their own. */
const solid = (name, picture, elements, more) => {
  put(assets, `textures/item/${picture}.png`, { chitin_mask_worn: MASK, chitin_shield: SHIELD }[picture]);
  json(assets, 'models/item/' + name, { ...more, textures: { all: own('item/' + picture), particle: own('item/' + picture) }, elements });
};

// Nobody but the bugs of the nest cares who wears it: `warrens::scent` in the mod.
item('chitin_mask', ITEMS.chitin_mask, {
  max_stack_size: 1,
  components: {
    'minecraft:equippable': { slot: 'head', equip_sound: 'minecraft:item.armor.equip_turtle' },
    'minecraft:enchantable': { value: 9 },
    'minecraft:attribute_modifiers': [adds('minecraft:armor', 2, 'head')],
    ...lasts(220),
  },
});
solid('chitin_mask_worn', 'chitin_mask_worn', MASK_BOXES, { display: { head: { scale: [1.6, 1.6, 1.6] } } });
json(assets, 'items/chitin_mask', { model: { type: 'minecraft:select', property: 'minecraft:display_context', cases: [{ when: 'head', model: plain('chitin_mask_worn') }], fallback: plain('chitin_mask') } });

// It is held like the shield of the game, and whoever holds it stands firm.
const hands = ['mainhand', 'offhand'];
json(data, 'horizon/item/chitin_shield', {
  template: 'minecraft:shield',
  components: { 'minecraft:attribute_modifiers': hands.map((slot) => adds('minecraft:knockback_resistance', 0.6, slot, own('stands_firm_' + slot))), ...lasts(520) },
});
solid('chitin_shield', 'chitin_shield', SHIELD_BOXES, { parent: 'minecraft:item/shield' });
// The game turns everything but its own shield across the body when it blocks, like a sword. This turns it back.
const back = (translation) => ({ rotation: [-50.49, 71.07, 123.38], translation, scale: [1.25, 1.25, 1.25] });
solid('chitin_shield_blocking', 'chitin_shield', SHIELD_BOXES, {
  parent: 'minecraft:item/shield_blocking',
  display: { firstperson_righthand: back([9.48, 15.79, 1.67]), firstperson_lefthand: back([13.06, -2.93, 7.95]) },
});
json(assets, 'items/chitin_shield', { model: { type: 'minecraft:condition', property: 'minecraft:using_item', on_false: plain('chitin_shield'), on_true: plain('chitin_shield_blocking') } });
shown.push('chitin_shield');

// It cuts everything around, and ripe crops: `warrens::gear` in the mod.
item('mother_scythe', ITEMS.mother_scythe, {
  template: 'minecraft:netherite_hoe',
  rarity: 'epic',
  components: {
    'minecraft:attribute_modifiers': [
      adds('minecraft:attack_damage', 8, 'mainhand', 'minecraft:base_attack_damage'),
      adds('minecraft:attack_speed', -3, 'mainhand', 'minecraft:base_attack_speed'),
      adds('minecraft:entity_interaction_range', 0.5, 'mainhand'),
    ],
    ...lasts(1400),
  },
});
put(assets, 'textures/item/mother_scythe_in_hand.png', SCYTHE);
// Twice as big as a sword, and held in the middle of its shaft.
const held = (way, [y, tilt], translation, scale) => ({ rotation: [0, way * y, way * tilt], translation, scale });
json(assets, 'models/item/mother_scythe_in_hand', {
  parent: 'minecraft:item/generated',
  textures: { layer0: own('item/mother_scythe_in_hand') },
  display: Object.fromEntries([['right', 1], ['left', -1]].flatMap(([side, way]) => [
    [`thirdperson_${side}hand`, held(way, [-90, 55], [0, 2.85, 0], [1.6, 1.6, 0.9])],
    [`firstperson_${side}hand`, held(way, [-90, 25], [0.4, 2.6, 0.15], [0.78, 0.78, 0.6])],
  ])),
});
json(assets, 'items/mother_scythe', { model: { type: 'minecraft:select', property: 'minecraft:display_context', cases: [{ when: ['gui', 'ground', 'fixed', 'on_shelf'], model: plain('mother_scythe') }], fallback: plain('mother_scythe_in_hand') } });

const shaped = (id, category, key, pattern, count = 1) => json(data, 'recipe/' + id, { type: 'minecraft:crafting_shaped', category, key: Object.fromEntries(Object.entries(key).map(([k, name]) => [k, own(name)])), pattern, result: { id: own(id), ...(count > 1 && { count }) } });
shaped('chitin_mask', 'equipment', { F: 'brood_feelers', P: 'chitin_plate' }, ['F F', 'PPP', 'P P']);
shaped('chitin_shield', 'equipment', { C: 'burrower_claw', P: 'chitin_plate' }, ['PCP', 'PPP', ' P ']);
shaped('chitin_bricks', 'building', { '#': 'chitin' }, ['##', '##'], 4);
json(data, 'recipe/chitin_bricks_from_chitin_stonecutting', { type: 'minecraft:stonecutting', ingredient: own('chitin'), result: { id: own('chitin_bricks') } });

/* ---------------------------------------------------------------- bugs */

const sounds = JSON.parse(readFileSync(new URL('sounds.json', assets)));
const hear = (name, [sound]) => (sounds[name] = { sounds: [sound], subtitle: 'subtitles.deepwild.' + name });
for (const [name, sound] of Object.entries(SOUNDS)) hear(name, sound);
for (const [id, m] of Object.entries(MOBS)) {
  for (const [name, sound] of Object.entries(m.sounds)) hear(`entity.${id}.${name}`, sound);
  json(data, 'horizon/entity_type/' + id, {
    // A tame one is no monster to golems, villagers and sleepers.
    template: m.egg === false ? 'minecraft:wolf' : 'minecraft:zombie',
    width: m.width,
    height: m.height,
    attributes: {
      'minecraft:max_health': m.health,
      'minecraft:movement_speed': m.speed,
      'minecraft:follow_range': 32,
      'minecraft:knockback_resistance': m.stands,
      'minecraft:armor': m.armor,
      'minecraft:attack_damage': 3,
    },
    sounds: { ambient: 'none', hurt: own(`entity.${id}.hurt`), death: own(`entity.${id}.death`), step: own(`entity.${id}.step`) },
    shadow_radius: m.shadow,
    allowed_in_peaceful: m.peaceful,
  });
  if (m.egg !== false) item(id + '_spawn_egg', EGGS[id], { template: 'minecraft:pig_spawn_egg', components: { 'minecraft:entity_data': { id: own(id) } } });
}
writeFileSync(new URL('sounds.json', assets), JSON.stringify(sounds, null, 2) + '\n');
json(data, 'horizon/mob_effect/scent', { category: 'harmful', color: 0xbfcb2c });
put(assets, 'textures/mob_effect/scent.png', SCENT);

const pool = (...entries) => ({ rolls: 1, entries });
const left = (name, min, max) => ({ type: 'minecraft:item', name, modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }] });
const leaves = (id, ...pools) => json(data, 'loot_table/entities/' + id, { type: 'minecraft:entity', pools });
leaves('brood_larva', pool(left(own('raw_larva'), 0, 1)));
leaves('brood_pet');
leaves('brood_spitter', pool(left(own('acid_gland'), 0, 1)), pool(left('minecraft:slime_ball', 0, 2)));
leaves('brood_burrower', pool(left(own('burrower_claw'), 0, 2)), pool(left(own('chitin_plate'), 0, 1)));
leaves('brood_keeper', pool(left(own('chitin_plate'), 6, 9)));
leaves('brood_mother', pool({ type: 'minecraft:item', name: own('mother_scythe') }), pool(left(own('royal_jelly'), 2, 3)), pool(left(own('chitin_plate'), 8, 12)));

// What a tame larva finds in a stone, when it finds something: `warrens::bugs::pet` in the mod.
const chance = (weight, name, min, max) => ({ ...left('minecraft:' + name, min, max), weight });
json(data, 'loot_table/gameplay/larva_stones', { type: 'minecraft:generic', pools: [pool(chance(50, 'iron_nugget', 1, 4), chance(35, 'coal', 1, 1), chance(30, 'raw_copper', 1, 1), chance(20, 'gold_nugget', 1, 4), chance(18, 'redstone', 1, 2), chance(12, 'raw_iron', 1, 1), chance(8, 'lapis_lazuli', 1, 2), chance(5, 'raw_gold', 1, 1), chance(2, 'diamond', 1, 1))] });

/* ---------------------------------------------------------------- tags */

const union = (path, values) => {
  const file = new URL('data/minecraft/tags/' + path + '.json', mod);
  const all = existsSync(file) ? JSON.parse(readFileSync(file)) : { replace: false, values: [] };
  all.values = [...new Set([...all.values, ...values.map(own)])];
  put(mod, 'data/minecraft/tags/' + path + '.json', JSON.stringify(all, null, 2) + '\n');
};
union('block/mineable/pickaxe', ['gizzard_stone', 'chitin', 'chitin_rib', 'chitin_bricks']);
union('block/mineable/hoe', ['brood_flesh', 'brood_bumps', 'brood_flesh_vein', 'brood_slime']);
union('worldgen/biome/is_cave', ['brood_warrens']);
union('worldgen/biome/is_overworld', ['brood_warrens']);

for (const [tag, ...ids] of [
  ['head_armor', 'chitin_mask'],
  ['equippable', 'chitin_mask'],
  ['durability', 'chitin_mask', 'chitin_shield', 'mother_scythe'],
  ['melee_weapon', 'mother_scythe'],
]) union('item/enchantable/' + tag, ids);

const tab = new URL('horizon/creative_tab/deepwild.json', data);
const all = JSON.parse(readFileSync(tab));
all.items = [...new Set([...all.items, ...shown.map(own)])];
writeFileSync(tab, JSON.stringify(all, null, 2) + '\n');
console.log(`Wrote the Brood Warrens: ${shown.length} things in the creative tab.`);
