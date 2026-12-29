// node export.mjs: writes the blocks of Mushroom Halls, with their models, textures, loot, recipes and names, into the mod.
import assert from 'node:assert';
import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
import { put } from '../../../../shared/mobs/rig.mjs';
import { FUNGI } from './fungi.mjs';
import { DOTS, EDGE, EFFECT, ICONS, ROASTED } from './gifts.mjs';
import { ENDS, FILMS, FUZZY, MATS, MOLD, RIPE } from './mold.mjs';
import { SOLID } from './solid.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/mushroom-halls/assets/deepwild/textures/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
const named = (key) => assert(names.every((all) => all[key]), key + ' has no name');

const model = (name, value) => json(assets, 'models/block/' + name, value);
const texture = (...all) => {
  mkdirSync(new URL('textures/block/', assets), { recursive: true });
  for (const name of all) copyFileSync(new URL(name + '.png', drawn), new URL(`textures/block/${name}.png`, assets));
};
const flat = (id, layer) => {
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: layer } });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: own('item/' + id) } });
};
const shown = [];
/** What a block needs besides its models. `loot` are the entries of what it drops, by itself when it is left out. */
function block(id, definition, states, loot = [{ type: 'minecraft:item', name: own(id) }]) {
  shown.push(id);
  named('block.deepwild.' + id);
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, states);
  json(data, 'loot_table/blocks/' + id, {
    type: 'minecraft:block',
    pools: [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: loot }],
  });
}
const one = (name) => ({ variants: { '': { model: tile(name) } } });
const SIDES = ['north', 'east', 'south', 'west'];
const turned = (name, key = (side) => 'facing=' + side) => ({ variants: Object.fromEntries(SIDES.map((side, i) => [key(side), { model: tile(name), ...(i && { y: 90 * i }) }])) });
/** A model of boxes and cards, from the elements that fungi.mjs and mold.mjs draw. */
const plant = (name, elements, picture = name) => {
  const others = new Set(elements.flatMap((e) => Object.values(e.faces).map((f) => f.texture.slice(1))).filter((t) => t !== 'all'));
  texture(picture, ...others);
  model(name, {
    parent: 'minecraft:block/block',
    ambientocclusion: false,
    render_type: 'minecraft:cutout',
    textures: { all: tile(picture), particle: tile(picture), ...Object.fromEntries([...others].map((t) => [t, tile(t)])) },
    elements,
  });
};
const parts = (boxes) => boxes.map((box) => box.map((v) => v / 16));

/* ---------------------------------------------------- small mushrooms */

const soft = (light = 0) => ({ occludes: false, hardness: 0, sounds: 'minecraft:crimson_fungus', light });
/** Hunger, saturation and seconds to eat. */
const meal = (nutrition, saturation) => ({ 'minecraft:consumable': {}, 'minecraft:food': { nutrition, saturation } });
const icon = (id) => {
  put(assets, `textures/item/${id}.png`, ICONS[id]);
  flat(id, own('item/' + id));
};
for (const [id, light, height] of [['chanterelle', 5, 9], ['inkcap', 0, 13], ['coral_fungus', 0, 11]]) {
  plant(id, FUNGI[id]);
  icon(id);
  block(
    id,
    {
      template: 'minecraft:poppy',
      properties: { ...soft(light), random_ticks: true },
      shapes: { default: parts([[3, 0, 3, 13, height, 13]]) },
      collision_shapes: { default: [] },
      ...(id === 'chanterelle' && { components: meal(1, 0.6) }),
    },
    { variants: { '': [0, 90, 180, 270].map((y) => ({ model: tile(id), ...(y && { y }) })) } },
  );
}
// On a wall, which lies at z 16 when the mushroom looks north.
const spin = ([a, b, c, d, e, f], times) => (times ? spin([16 - f, b, a, 16 - c, e, d], times - 1) : [a, b, c, d, e, f]);
for (const [id, drawing, box] of [['lions_mane', 'lions_mane', [3, 1, 8, 13, 14, 16]], ['oyster_mushroom', 'oyster', [1, 1, 8, 15, 13, 16]]]) {
  plant(id, FUNGI[drawing], drawing);
  icon(id);
  block(
    id,
    {
      template: 'minecraft:moss_carpet',
      properties: { ...soft(), sounds: 'minecraft:shelf_mushroom' },
      shapes: { properties: ['facing'], values: Object.fromEntries(SIDES.map((side, i) => [side, parts([spin(box, i)])])) },
      collision_shapes: { default: [] },
      state_properties: { facing: { type: 'enum', values: SIDES } },
      default_state: { facing: 'north' },
      ...(id === 'oyster_mushroom' && { components: meal(1, 0.6) }),
    },
    turned(id),
  );
}
// The game's own mushrooms get a body from a resource pack in the mod: a mod may not touch their files by itself. See
// src/halls/solid.rs, which turns the pack on.
const pack = new URL('resourcepacks/solid_mushrooms/', assets);
const solid = (id, states) => json(pack, 'assets/minecraft/blockstates/' + id, states);
put(pack, 'pack.mcmeta', JSON.stringify({ pack: { description: { translate: 'pack.deepwild.solid_mushrooms.description' }, min_format: [104, 0], max_format: [104, 0] } }, null, 2) + '\n');
names.forEach((all) => assert(all['pack.deepwild.solid_mushrooms'] && all['pack.deepwild.solid_mushrooms.description']));
for (const [name, elements] of Object.entries(SOLID)) {
  const id = name.replace('potted_', '');
  plant(name, elements, id);
  solid(
    name,
    name === id
      ? { variants: { '': [0, 90, 180, 270].map((y) => ({ model: tile(id), ...(y && { y }) })) } }
      : { multipart: ['minecraft:block/flower_pot', tile(name)].map((model) => ({ apply: { model } })) },
  );
}
const cut = { type: 'minecraft:any_of', terms: ['minecraft:tool/can_shear', 'minecraft:tool/can_silk_touch'] };
const either = (id, condition, rest) => [{ type: 'minecraft:alternatives', children: [{ type: 'minecraft:item', name: own(id), condition }, ...rest] }];
plant('hanging_hyphae', FUNGI.hanging_hyphae);
flat('hanging_hyphae', tile('hanging_hyphae'));
block(
  'hanging_hyphae',
  { template: 'minecraft:moss_carpet', properties: soft(), shapes: { default: parts([[2, 3, 2, 14, 16, 14]]) }, collision_shapes: { default: [] } },
  one('hanging_hyphae'),
  either('hanging_hyphae', cut, [{ type: 'minecraft:item', name: 'minecraft:string', modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min: 0, max: 1 } }] }]),
);

/* ---------------------------------------------------- giant mushrooms */

// Like the giant mushrooms of the game: Silk Touch takes the block, anything else sometimes a small mushroom.
const few = (id) => ({
  type: 'minecraft:item',
  name: id.includes(':') ? id : own(id),
  modifier: [
    { type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min: -6, max: 2 } },
    { type: 'minecraft:limit_count', limit: { min: 0 } },
  ],
});
const flags = (on) => ({
  state_properties: Object.fromEntries(Object.keys(on).map((name) => [name, { type: 'boolean' }])),
  default_state: Object.fromEntries(Object.entries(on).map(([name, value]) => [name, String(value)])),
});
// Gills and folds run north and south, or east and west, away from the stem.
const WAYS = [['false', {}], ['true', { y: 90 }]];
const giant = (id, small, { light = 0, gills = false, looks, more, states = one(id) }) => {
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: tile(id) } });
  model(id, looks);
  // Shaders take only so many lamps from one place, so a giant that glows is not all lamps: the hall lights a few of its
  // blocks, which look like the others.
  const lamp = light && {
    ...flags({ lit: true, east_west: false }),
    state_light: { properties: ['lit'], values: { true: light, false: 0 }, default: light },
  };
  const ways = WAYS.flatMap(([way, turn]) => ['false', 'true'].map((lit) => [`east_west=${way},lit=${lit}`, { model: tile(id), ...turn }]));
  const look = gills ? { variants: Object.fromEntries(WAYS.map(([way, turn]) => ['east_west=' + way, { model: tile(id), ...turn }])) } : states;
  block(
    id,
    { template: 'minecraft:shroomlight', properties: { hardness: 0.2, sounds: 'minecraft:mushroom_stem', light }, ...lamp, ...(gills && flags({ east_west: false })), ...more },
    light ? { variants: Object.fromEntries(ways) } : look,
    either(id, 'minecraft:tool/can_silk_touch', [few(small)]),
  );
};
texture('red_mushroom_gills', 'brown_mushroom_gills', 'inkcap_block', 'inkcap_hem', 'inkcap_gills', 'inkcap_gills_wet', 'ink_drips', 'chanterelle_side', 'chanterelle_top', 'glowcap_block', 'glowcap_gills');
const cube = (all) => ({ parent: 'minecraft:block/cube_all', textures: { all: tile(all) } });
giant('inkcap_block', 'inkcap', { looks: cube('inkcap_block') });
const all = [0, 0, 16, 16];
const face = (texture, side) => [side, { uv: all, texture: '#' + texture, cullface: side }];
const box = (...faces) => ({ from: [0, 0, 0], to: [16, 16, 16], faces: Object.fromEntries(faces) });
/** A block whose folds or gills run down its sides and away from the stem below it. */
const folded = (folds, top, more) => ({
  parent: 'minecraft:block/block',
  textures: { folds: tile(folds), top: tile(top), particle: tile(folds) },
  elements: [{ ...box(face('top', 'up'), ...['down', ...SIDES].map((side) => face('folds', side))), ...more }],
});

// The hats are the game's own, but it draws all of them with the same pores below.
for (const kind of ['red_mushroom', 'brown_mushroom']) giant(kind + '_gills', 'minecraft:' + kind, { gills: true, looks: folded(kind + '_gills', kind + '_gills') });

// The edge of an inkcap: skin that melts into ink on the sides that look out, gills below and on the others. Where no
// side looks out it is the roof under the hat.
const hem = (elements) => ({
  parent: 'minecraft:block/block',
  render_type: 'minecraft:cutout',
  textures: { skin: tile('inkcap_block'), melt: tile('inkcap_hem'), drips: tile('ink_drips'), wet: tile('inkcap_gills_wet'), dry: tile('inkcap_gills'), particle: tile('inkcap_hem') },
  elements,
});
/** Ink that runs down below a side which looks out. */
const drip = (side, from, to) => ({
  from,
  to,
  shade_direction_override: 'up',
  faces: Object.fromEntries((from[0] === to[0] ? ['west', 'east'] : ['north', 'south']).map((way) => [way, { uv: all, texture: '#drips', cullface: side }])),
});
const DRIP = {
  north: drip('north', [0, -16, 0.02], [16, 0, 0.02]),
  east: drip('east', [15.98, -16, 0], [15.98, 0, 16]),
  south: drip('south', [0, -16, 15.98], [16, 0, 15.98]),
  west: drip('west', [0.02, -16, 0], [0.02, 0, 16]),
};
const HEM = {
  top: hem([box(face('skin', 'up'))]),
  wet: hem([box(face('wet', 'down'))]),
  dry: hem([box(face('dry', 'down'))]),
  out: hem([box(face('melt', 'north')), DRIP.north]),
  in: hem([box(face('wet', 'north'))]),
};
for (const [part, looks] of Object.entries(HEM)) model('inkcap_hem_' + part, looks);
const part = (name, turn, when) => ({ ...(when && { when }), apply: { model: tile('inkcap_hem_' + name), ...turn } });
giant('inkcap_hem', 'inkcap', {
  looks: hem([box(face('skin', 'up'), face('wet', 'down'), ...SIDES.map((side) => face('melt', side))), ...Object.values(DRIP)]),
  more: flags({ north: true, east: true, south: true, west: true, east_west: false }),
  states: {
    multipart: [
      part('top'),
      ...WAYS.flatMap(([east_west, turn]) => [
        part('wet', turn, { OR: SIDES.map((side) => ({ [side]: 'true', east_west })) }),
        part('dry', turn, { ...Object.fromEntries(SIDES.map((side) => [side, 'false'])), east_west }),
      ]),
      ...SIDES.flatMap((side, i) => [['out', 'true'], ['in', 'false']].map(([name, on]) => part(name, i ? { y: 90 * i } : {}, { [side]: on }))),
    ],
  },
});
giant('chanterelle_block', 'chanterelle', { light: 7, looks: folded('chanterelle_side', 'chanterelle_top') });
giant('glowcap_block', 'glowcap', { looks: cube('glowcap_block') });
giant('glowcap_gills', 'glowcap', { light: 14, looks: folded('glowcap_gills', 'glowcap_gills', { light_emission: 15 }) });

/* --------------------------------------------------------------- mold */

// See halls/mold.rs: a mat, one with fuzz, and one with ripe heads. A mat lies there in four quarters. Each of them knows
// what is beside it: no mold, younger mold, or a wall and mold of the same age. The youngest mat lies below the others, so
// that an older one frays into it.
texture(...MATS.flat(), 'mold_patch');
const CORNERS = [['north', 'east', 8, 0], ['south', 'east', 8, 8], ['south', 'west', 0, 8], ['north', 'west', 0, 0]];
const layers = MATS.flatMap((sheets, age) =>
  CORNERS.flatMap(([upright, across, x, z]) =>
    Object.entries(ENDS).map(([end, [column, row]]) => {
      const looks = sheets.map((sheet) => {
        const name = `${sheet}_${end}_${upright}_${across}`;
        const height = 0.25 + age * 0.1;
        const uv = [column * 8 + x / 2, row * 8 + z / 2];
        model(name, {
          ambientocclusion: false,
          render_type: 'minecraft:cutout',
          textures: { all: tile(sheet), particle: tile('mold_patch') },
          elements: [{ from: [x, height, z], to: [x + 8, height, z + 8], shade_direction_override: 'up', faces: { up: { uv: [...uv, uv[0] + 4, uv[1] + 4], texture: '#all' } } }],
        });
        return { model: tile(name) };
      });
      const beside = (joined) => (age ? (joined ? 'same' : 'none|young') : joined ? 'young|same' : 'none');
      const when = { [upright]: beside(end === 'inside' || end === 'upright'), [across]: beside(end === 'inside' || end === 'across') };
      return { when: age ? { age: String(age), ...when } : when, apply: looks };
    }),
  ),
);
const grown = (age, names) => {
  names.forEach((name) => plant(name, MOLD[name], name.replace(/fuzz_\d/, 'fuzz')));
  return { when: { age }, apply: names.flatMap((name) => [0, 90, 180, 270].map((y) => ({ model: tile(name), ...(y && { y }) }))) };
};
flat('mold', tile('mold_patch'));
const mold = { occludes: false, hardness: 0.1, sounds: 'minecraft:moss_carpet', light: 0, random_ticks: true };
const AGES = ['0', '1', '2'];
const ages = ([low, ...more]) => Object.fromEntries([low, ...more].map((height, i) => [AGES[i], parts([[0, 0, 0, 16, height, 16]])]));
block(
  'mold',
  {
    template: 'minecraft:moss_carpet',
    properties: mold,
    shapes: { properties: ['age'], values: ages([1, 6, 13]) },
    collision_shapes: { default: [] },
    state_properties: { age: { type: 'enum', values: AGES }, ...Object.fromEntries(SIDES.map((side) => [side, { type: 'enum', values: ['none', 'young', 'same'] }])) },
    default_state: { age: '0', ...Object.fromEntries(SIDES.map((side) => [side, 'none'])) },
  },
  { multipart: [...layers, grown('1', FUZZY), grown('2', RIPE)] },
  either('mold', cut, []),
);
texture(...FILMS);
flat('mold_film', tile(FILMS[0]));
// Three pictures, each of them also mirrored, so that a wall of it doesn't look like wallpaper.
const films = FILMS.flatMap((name) =>
  ['', '_mirrored'].map((suffix) => {
    const ways = suffix ? [[0, 0, 16, 16], [16, 0, 0, 16]] : [[16, 0, 0, 16], [0, 0, 16, 16]];
    model(name + suffix, {
      ambientocclusion: false,
      render_type: 'minecraft:cutout',
      textures: { all: tile(name), particle: tile(name) },
      elements: [{ from: [0, 0, 0.1], to: [16, 16, 0.1], faces: { north: { uv: ways[0], texture: '#all' }, south: { uv: ways[1], texture: '#all' } } }],
    });
    return name + suffix;
  }),
);
const faces = { north: {}, east: { y: 90 }, south: { y: 180 }, west: { y: 270 }, up: { x: 270 }, down: { x: 90 } };
block(
  'mold_film',
  { template: 'minecraft:glow_lichen', properties: mold },
  { multipart: Object.entries(faces).map(([side, turn]) => ({ when: { [side]: 'true' }, apply: films.map((film) => ({ model: tile(film), uvlock: true, ...turn })) })) },
  either('mold_film', cut, []),
);

/* ------------------------------------------------- items, effect, air */

for (const [id, png] of Object.entries(ROASTED)) {
  shown.push(id);
  named('item.deepwild.' + id);
  json(data, 'horizon/item/' + id, { template: 'minecraft:feather', components: meal(5, 6) });
  put(assets, `textures/item/${id}.png`, png);
  flat(id, own('item/' + id));
  const raw = own(id.replace('roasted_', ''));
  for (const [fire, cookingtime] of [['campfire_cooking', 600], ['smoking', 100], ['smelting', 200]])
    json(data, `recipe/${id}_from_${fire}`, { type: 'minecraft:' + fire, category: 'food', cookingtime, experience: 0.35, ingredient: raw, result: { id: own(id) } });
}
const shapeless = (id, from, result) => json(data, 'recipe/' + id, { type: 'minecraft:crafting_shapeless', category: 'misc', ingredients: from, result });
shapeless('ink_sac_from_inkcap', [own('inkcap')], { id: 'minecraft:ink_sac' });
shapeless('pink_dye_from_coral_fungus', [own('coral_fungus')], { id: 'minecraft:pink_dye' });
// They go into stews like the mushrooms of the game.
json(mod, 'data/minecraft/tags/item/mushrooms', { values: ['chanterelle', 'oyster_mushroom'].map(own) });
json(mod, 'data/minecraft/tags/block/mineable/axe', { values: ['red_mushroom_gills', 'brown_mushroom_gills', 'inkcap_block', 'inkcap_hem', 'chanterelle_block', 'glowcap_block', 'glowcap_gills'].map(own) });
json(mod, 'data/minecraft/tags/block/mineable/hoe', { values: ['mold', 'mold_film'].map(own) });

named('effect.deepwild.spores');
json(data, 'horizon/mob_effect/spores', { category: 'harmful', color: 0xa3a928 });
put(assets, 'textures/mob_effect/spores.png', EFFECT);
put(assets, 'textures/gui/sprites/spores/edge.png', EDGE);
// halls/spores.rs moves them.
for (const [name, lifetime, size] of [['spore', 90, [0.05, 0.09]], ['gleam', 110, [0.04, 0.07]], ['ink_drop', 40, [0.08, 0.1]]]) {
  DOTS[name].forEach((png, i) => put(assets, `textures/particle/${name}_${i}.png`, png));
  json(assets, 'particles/' + name, { textures: DOTS[name].map((_, i) => own(`${name}_${i}`)), 'horizon:behaviour': { lifetime, size } });
}

// The creative tab is written by design/build.py, which runs before this.
const tab = new URL('horizon/creative_tab/deepwild.json', data);
const items = JSON.parse(readFileSync(tab));
items.items = [...new Set([...items.items, ...shown.map(own)])];
json(data, 'horizon/creative_tab/deepwild', items);
console.log(`Wrote Mushroom Halls: ${shown.length} things in the creative tab.`);
