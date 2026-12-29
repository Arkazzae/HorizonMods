// node blocks.mjs: writes the blocks and items of the Crystal Caves, with their models, textures, loot, recipes and the
// loot of the hidden barrels, into the mod.
import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { fromRows, ink, put, ramps } from '../../../../shared/mobs/rig.mjs';
import { MODELS } from './crystals.mjs';
import { COLOURS } from './palette.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/crystal-caves/assets/deepwild/textures/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
const named = (key) => assert(names.every((all) => all[key]), key + ' has no name');
const INK = ramps({ ...COLOURS, clear: '6d6f9c 9a9cc4 bfc2e0 dcdff2 f1f3fc ffffff' });

const HUES = ['violet', 'rose', 'honey'];
/** What the creative tab shows, in this order. */
const shown = [];

const texture = (name) => {
  mkdirSync(new URL('textures/block/', assets), { recursive: true });
  copyFileSync(new URL(name + '.png', drawn), new URL(`textures/block/${name}.png`, assets));
};
const picture = (folder, name, rows, colours, alpha = () => 255) => {
  const at = fromRows(rows, colours);
  const px = Buffer.alloc(16 * 16 * 4);
  for (let v = 0; v < 16; v++)
    for (let u = 0; u < 16; u++) {
      const c = at(u, v);
      if (c) px.writeUInt32BE(INK[c.ramp][c.step] * 256 + alpha(c), (v * 16 + u) * 4);
    }
  put(assets, `textures/${folder}/${name}.png`, encodePng(16, 16, px));
};
const digits = (ramp) => Object.fromEntries([...'01234567'].map((d) => [d, ink(ramp, +d)]));

/* ---------------------------------------------------------------- loot */

const item = (name, count, more = []) => ({
  type: 'minecraft:item',
  name,
  ...((count !== 1 || more.length) && { modifier: [...(count !== 1 ? [{ type: 'minecraft:set_count', count }] : []), ...more] }),
});
const some = (min, max) => ({ type: 'minecraft:uniform', min, max });
const silk = (name) => ({ ...item(own(name), 1), condition: 'minecraft:tool/can_silk_touch' });
const blockLoot = (id, pools) => json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', pools });
const itself = (id) => [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: [item(own(id), 1)] }];
/** Shards, more of them with Fortune, or the block itself with Silk Touch. */
const shards = (id, hue, count, most) => ({
  rolls: 1,
  entries: [
    {
      type: 'minecraft:alternatives',
      children: [
        silk(id),
        item(own(hue + '_shard'), count, [
          { type: 'minecraft:apply_bonus', enchantment: 'minecraft:fortune', formula: 'minecraft:uniform_bonus_count', parameters: { bonusMultiplier: 1 } },
          { type: 'minecraft:limit_count', limit: { min: 1, max: most } },
          { type: 'minecraft:explosion_decay' },
        ]),
      ],
    },
  ],
});

/* -------------------------------------------------------------- blocks */

function block(id, definition, variants, pools = itself(id), icon = tile(id)) {
  named('block.deepwild.' + id);
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, { variants });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: icon } });
  blockLoot(id, pools);
  shown.push(own(id));
}
const flat = (id, layer) => {
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: layer } });
  return own('item/' + id);
};
const SIDES = ['down', 'up', 'north', 'south', 'west', 'east'];
/** A cube that looks the same with and without its light. */
const cube = (name) =>
  json(assets, 'models/block/' + name, {
    parent: 'minecraft:block/block',
    render_type: 'minecraft:translucent',
    textures: { particle: tile(name), all: tile(name) },
    elements: [{ from: [0, 0, 0], to: [16, 16, 16], light_emission: 8, faces: Object.fromEntries(SIDES.map((side) => [side, { texture: '#all', cullface: side }])) }],
  });
/** Every crystal shines when a player places it. In a cave only some do: see `Kindling` in room.rs. */
const shining = (light) => ({
  state_properties: { lit: { type: 'boolean' } },
  default_state: { lit: 'true' },
  state_light: { properties: ['lit'], values: { true: light, false: 0 }, default: light },
});

// Faces between two blocks of one colour are left out, as with glass.
const GLASS = { violet: 'purple', rose: 'pink', honey: 'orange' };
for (const hue of HUES) {
  const id = hue + '_crystal';
  for (const name of [id, id + '_flash']) {
    texture(name);
    cube(name);
  }
  const sapling = hue + '_crystal_sapling';
  block(
    id,
    { template: `minecraft:${GLASS[hue]}_stained_glass`, properties: { hardness: 0.6, light: 10, sounds: 'minecraft:amethyst_block', requires_tool: false }, ...shining(10) },
    { '': [{ model: tile(id), weight: 11 }, { model: tile(id + '_flash') }] },
    [
      shards(id, hue, some(2, 3), 4),
      // As leaves do, but without shears.
      {
        rolls: 1,
        condition: { type: 'minecraft:all_of', terms: [{ type: 'minecraft:inverted', term: 'minecraft:tool/can_silk_touch' }, { type: 'minecraft:random_chance', chance: 0.02 }] },
        entries: [item(own(sapling), 1)],
      },
    ],
  );
}

for (const hue of HUES) {
  const id = hue + '_crystal_log';
  const drawing = hue + '_log';
  for (const part of ['', '_split', '_top']) texture(drawing + part);
  const looks = [['', 5], ['_split', 1]];
  for (const [look] of looks) {
    const textures = { end: tile(drawing + '_top'), side: tile(drawing + look) };
    json(assets, `models/block/${id}${look}`, { parent: 'minecraft:block/cube_column', textures });
    json(assets, `models/block/${id}${look}_horizontal`, { parent: 'minecraft:block/cube_column_horizontal', textures });
  }
  const lying = (turn) => looks.map(([look, weight]) => ({ model: tile(`${id}${look}_horizontal`), ...turn, weight }));
  block(
    id,
    { template: 'minecraft:basalt', properties: { hardness: 1.4, sounds: 'minecraft:deepslate' } },
    { 'axis=x': lying({ x: 90, y: 90 }), 'axis=y': looks.map(([look, weight]) => ({ model: tile(id + look), weight })), 'axis=z': lying({ x: 90 }) },
  );
}

// The crystals point up. A state turns them to a wall or a ceiling.
const TURNS = { up: {}, down: { x: 180 }, north: { x: 90 }, east: { x: 90, y: 90 }, south: { x: 90, y: 180 }, west: { x: 90, y: 270 } };
const KINDS = {
  cluster: { template: 'minecraft:amethyst_cluster', light: 10, drops: [some(2, 3), 5], scale: 0.7, down: 1 },
  bud: { template: 'minecraft:medium_amethyst_bud', light: 5, drops: [1, 2], scale: 1.05, down: 4 },
  drops: { template: 'minecraft:amethyst_cluster', light: 10, drops: [some(1, 2), 4], scale: 0.6, down: -0.5 },
  spear: { template: 'minecraft:amethyst_cluster', light: 10, drops: [some(2, 4), 6], scale: 0.45, down: -2 },
};
for (const hue of HUES) {
  texture(hue + '_prism');
  for (const [kind, { template, light, drops, scale, down }] of Object.entries(KINDS)) {
    const id = `${hue}_crystal_${kind}`;
    json(assets, 'models/block/' + id, {
      parent: 'minecraft:block/block',
      ambientocclusion: false,
      render_type: 'minecraft:cutout',
      textures: { particle: tile(hue + '_prism'), all: tile(hue + '_prism') },
      elements: MODELS[`${hue}_${kind}`],
    });
    json(assets, 'models/item/' + id, {
      parent: tile(id),
      display: { gui: { rotation: [30, 225, 0], translation: [0, down, 0], scale: [scale, scale, scale] } },
    });
    block(
      id,
      { template, properties: { light, sounds: 'minecraft:amethyst_cluster' }, ...shining(light) },
      Object.fromEntries(Object.entries(TURNS).map(([facing, turn]) => ['facing=' + facing, { model: tile(id), ...turn }])),
      [shards(id, hue, ...drops)],
      own('item/' + id),
    );
  }
}

for (const hue of HUES) {
  const id = hue + '_crystal_sapling';
  texture(hue + '_sapling');
  json(assets, 'models/block/' + id, { parent: 'minecraft:block/cross', render_type: 'minecraft:cutout', textures: { cross: tile(hue + '_sapling') } });
  block(
    id,
    {
      template: 'minecraft:spore_blossom',
      properties: { random_ticks: true, light: 6, sounds: 'minecraft:amethyst_cluster' },
      shapes: { default: [[0.125, 0.125, 0.125, 0.875, 1, 0.875]] },
    },
    { '': { model: tile(id) } },
    itself(id),
    flat(id, tile(hue + '_sapling')),
  );
}

// A clear octahedron in a square: the light goes in at the top and leaves in all colours below.
const PRISM = [
  '1222222112222221',
  '2433333223333342',
  '2343332442333432',
  '2334324554233432',
  '2333245554423332',
  '2332455554442332',
  '2324555554444232',
  '1245555554444421',
  '1vvxxrrr33333331',
  '2vvvxxrrrhh33332',
  '23vvvxxrrrhhy332',
  '233vvvxxrrrhhy32',
  '2333vvvxxrrrhhy2',
  '23333vvvxxrrrhh2',
  '233333vvvxxrrrh2',
  '1222222112222221',
];
picture(
  'block',
  'sun_prism',
  PRISM,
  { ...Object.fromEntries([...'012345'].map((d) => [d, ink('clear', +d)])), v: ink('violet', 3), x: ink('violet', 5), r: ink('rose', 4), h: ink('honey', 4), y: ink('honey', 6) },
  (c) => (c.ramp === 'clear' && c.step < 4 ? 190 : 245),
);
cube('sun_prism');
block(
  'sun_prism',
  {
    template: 'minecraft:white_stained_glass',
    properties: { hardness: 0.8, light: 10, sounds: 'minecraft:amethyst_block', requires_tool: false },
    components: { 'minecraft:lore': [{ translate: 'tip.deepwild.sun_prism', color: 'gray', italic: false }] },
  },
  { '': { model: tile('sun_prism') } },
);
named('tip.deepwild.sun_prism');

/* --------------------------------------------------------------- items */

// Each shard is broken off the way its crystals end: a needle, a stump and a slant.
const SHARDS = {
  violet: [
    '..............0.',
    '............016.',
    '...........0671.',
    '..........06741.',
    '.........067431.',
    '........0674321.',
    '.......0674321..',
    '......0674321...',
    '.....0674332....',
    '....06654321....',
    '...06654321.....',
    '..06554321......',
    '..0544321.......',
    '..043321........',
    '..01210.........',
    '...00...........',
  ],
  rose: [
    '................',
    '..........000...',
    '.........07770..',
    '........0777760.',
    '.......057777620',
    '......0556776220',
    '.....05554442210',
    '....05564443210.',
    '...05554443210..',
    '..05564443210...',
    '.05554443210....',
    '.0554444210.....',
    '..04443210......',
    '...043210.......',
    '....0110........',
    '.....00.........',
  ],
  honey: [
    '................',
    '..........7.....',
    '.........576....',
    '........55764...',
    '.......555643...',
    '...6...55643....',
    '..576.555643....',
    '..5644556432....',
    '..564355643.....',
    '..56432643......',
    '..5643264321....',
    '...543254321....',
    '...443243210....',
    '....32143210....',
    '.....103210.....',
    '................',
  ],
};
for (const hue of HUES) {
  const id = hue + '_shard';
  named('item.deepwild.' + id);
  picture('item', id, SHARDS[hue], digits(hue));
  json(data, 'horizon/item/' + id, { template: 'minecraft:amethyst_shard' });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: flat(id, own('item/' + id)) } });
  shown.push(own(id));
}

/* ------------------------------------------------------------- recipes */

const shaped = (id, pattern, key, category = 'building') =>
  json(data, 'recipe/' + id, { type: 'minecraft:crafting_shaped', category, pattern, key, result: { id: own(id) } });
for (const hue of HUES) shaped(hue + '_crystal', ['##', '##'], { '#': own(hue + '_shard') });
shaped('sun_prism', ['VRH', ' D '], { V: own('violet_crystal'), R: own('rose_crystal'), H: own('honey_crystal'), D: 'minecraft:diamond' });

/* ----------------------------------------------------- the hidden stash */

const stash = (weight, name, count = 1) => ({ ...item(name, count), weight });
json(data, 'loot_table/chests/crystal_stash', {
  type: 'minecraft:chest',
  pools: [
    {
      rolls: some(2, 4),
      entries: [
        ...HUES.map((hue) => stash(3, own(hue + '_shard'), some(3, 8))),
        stash(4, 'minecraft:gold_ingot', some(2, 5)),
        stash(3, 'minecraft:emerald', some(1, 4)),
        stash(1, 'minecraft:diamond', some(1, 2)),
      ],
    },
    {
      rolls: some(2, 4),
      entries: [
        stash(4, 'minecraft:torch', some(4, 12)),
        stash(3, 'minecraft:bread', some(1, 3)),
        stash(2, 'minecraft:brush'),
        stash(2, 'minecraft:name_tag'),
        stash(2, 'minecraft:spyglass'),
        ...HUES.map((hue) => stash(1, own(hue + '_crystal_sapling'))),
      ],
    },
  ],
});

/* ---------------------------------------------------------------- tags */

const tags = new URL('data/minecraft/tags/block/', mod);
const blocks = shown.filter((id) => !id.endsWith('_shard') && !id.endsWith('_sapling'));
json(tags, 'crystal_sound_blocks', { values: HUES.map((hue) => own(hue + '_crystal')) });
const mined = JSON.parse(readFileSync(new URL('mineable/pickaxe.json', tags)));
mined.values = [...new Set([...mined.values, ...blocks])];
json(tags, 'mineable/pickaxe', mined);

// The creative tab is written by design/build.py, which runs before this.
const tab = JSON.parse(readFileSync(new URL('horizon/creative_tab/deepwild.json', data)));
tab.items = [...new Set([...tab.items, ...shown])];
json(data, 'horizon/creative_tab/deepwild', tab);
console.log(`Wrote the Crystal Caves: ${shown.length} things in the creative tab.`);
