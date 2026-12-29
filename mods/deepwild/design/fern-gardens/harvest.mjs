// What Fern Gardens give: three ingredients, a skewer for the campfire, and the spawn eggs of the two mobs.
// The dishes made from them belong to Food & Festivities, in design/food/ferns.mjs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { polarTiles } from '../../../foodandfestivities/design/food/polar.mjs';
import { swatch } from '../../../foodandfestivities/design/food/swatches.mjs';
import { artPalette } from '../../../foodandfestivities/design/food/vanilla-art.mjs';
import { vanillaModels } from '../../../foodandfestivities/design/food/export-vanilla.mjs';
import { decodePng, texturePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { put } from '../../../../shared/mobs/rig.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));

const ink = {
  ...artPalette,
  K: '#152a24',
  C: '#136164',
  D: '#258581',
  E: '#55bda3',
  F: '#b4f7cf',
  Z: '#784028',
};
const arts = {
  glowcap: `
.....CCCC.....
...CCFEEEC....
..CEEFEEEDCC..
.CFEEDDEDFFEC.
.CEEDEEEDEEDC.
KDDDDDDDDDDDKK
KCCCDCCCCCCCKK
.CFFFFFFFFFFC.
..CCFEEvFCCC..
....KEFvK.....
....KEFvK.....
....KvvTK.....
....KTTTK.....
.....KKK......
`,
  fern_shoot: `
.......gggg...
.....ggLLllg..
....gLLggGlg..
....glgglgGg..
....glglgGGg..
.....glgggg...
..g...glg...g.
.gLg..gGg.ggLg
.gllg.glggLlg.
..gGlgglgGgg..
...ggGglgg....
.....glGg.....
....gGlg......
....ggg.......
`,
  snatcher_fruit: `
...gg...g.....
..glLg.glgg...
...glggGlLlg..
...gglglgggg..
..rSppSSSRr...
.rSPSssSRRsr..
rSpSsRRsRsSpr.
rSSsRrsRRRsSr.
rSsRRsRrRrRRr.
.rsRrsRRrrRr..
.rRRrRrrrRrr..
..rRrrrRrrr...
...rrrRrrr....
......rr......
`,
  glowcap_skewer: `
............bb
.........bbcdb
........cffbc.
.......cfweec.
.......ceoecb.
.....bbbcocb..
....cfwdbbb...
...cfyeecb....
...ceoecb.....
..bbcccbb.....
.cfwebbb......
cfyeecb.......
ceedbb........
.bbb..........
`,
};
// The same skewer before the fire.
const RAW = { c: 'C', e: 'D', f: 'E', w: 'F', o: 'C' };
arts.raw_glowcap_skewer = arts.glowcap_skewer.replace(/[cefwo]/g, (key) => RAW[key]);

/** Hunger, saturation and seconds to eat. */
const FOODS = {
  glowcap: [2, 0.8, 1.6],
  fern_shoot: [1, 0.6, 0.8],
  snatcher_fruit: [4, 2.4, 1.6],
  raw_glowcap_skewer: [3, 1.8, 1.6],
  glowcap_skewer: [7, 8.4, 1.6],
};
/** Ticks of Night Vision from a skewer. */
const SEES = 1200;
export const HARVEST = Object.keys(FOODS);

const simple = (path) => ({ type: 'minecraft:model', model: 'deepwild:item/' + path });
for (const [id, [nutrition, saturation, seconds]] of Object.entries(FOODS)) {
  assert(names.every((all) => all['item.deepwild.' + id]), id + ' has no name');
  const rows = arts[id].trim().split('\n');
  const wide = Math.max(...rows.map((row) => row.length));
  assert(wide <= 16 && rows.length <= 16, id);
  const pixels = Array(256).fill(null);
  for (const [y, row] of rows.entries())
    for (const [x, key] of [...row].entries()) {
      assert(key === '.' || ink[key], id + ' uses ' + key);
      if (key !== '.') pixels[x + ((16 - wide) >> 1) + (y + ((16 - rows.length) >> 1)) * 16] = ink[key];
    }
  put(assets, `textures/item/${id}.png`, texturePng([pixels]));
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: 'deepwild:item/' + id } });
  json(assets, 'items/' + id, { model: simple(id) });
  const roasted = id === 'glowcap_skewer';
  const sees = { type: 'minecraft:apply_effects', effects: [{ id: 'minecraft:night_vision', duration: SEES, amplifier: 0 }] };
  json(data, 'horizon/item/' + id, {
    template: 'minecraft:feather',
    components: {
      'minecraft:consumable': { consume_seconds: seconds, ...(roasted && { on_consume_effects: [sees] }) },
      'minecraft:food': { nutrition, saturation, can_always_eat: roasted },
      ...(id.endsWith('_skewer') && { 'minecraft:use_remainder': { id: 'minecraft:stick' } }),
    },
  });
}

/* ------------------------------------------------------------ the skewer in the hand */

const skewer = {
  id: 'glowcap_skewer',
  parts: [
    [[7, 0, 7, 9, 16, 9, 'plate']],
    ...[4, 8, 12].map((y, i) => [
      [6, y - 1, 6, 10, y + 1, 10, 'pixel_f'],
      [5, y, 5, 11, y + 2, 11, 'loaf_gold'],
      [6, y + 2, 6, 10, y + 3, 10, 'fried'],
      [5.3, y + 1, 10, 6.3, y + 1.97, 11.02, 'pixel_w'],
      [10, y + 0.05, 6, 11.02, y + 1, 8, 'roll_crust'],
    ]),
  ],
};
const boxes = skewer.parts.flat();
const kitchen = new URL('../../../foodandfestivities/design/food/', import.meta.url);
const material = (name) => {
  const colors = polarTiles[name] || swatch(name);
  return colors ? texturePng([colors]) : readFileSync(new URL(`gear_${name}.png`, kitchen));
};
const held = vanillaModels([skewer], (item) => [item.parts.flat()])[skewer.id];
held.parent = 'minecraft:block/block';
held.display = {
  firstperson_righthand: { rotation: [12, 20, -8], translation: [1, 3, 1], scale: [0.64, 0.64, 0.64] },
  thirdperson_righthand: { rotation: [30, 5, 0], translation: [0, 3, 1], scale: [0.55, 0.55, 0.55] },
};
for (const [i, { faces }] of held.elements.entries()) {
  const key = faces.up.texture.slice(1);
  held.textures[key] = 'deepwild:item/skewer/' + key;
  put(assets, `textures/item/skewer/${key}.png`, material(boxes[i][6]));
  for (const side of ['up', 'down']) {
    const [x, y, X, Y] = faces[side].uv;
    const z = Math.floor(boxes[i][2]);
    faces[side].uv = [x, z, X, z + Y - y];
  }
}
held.textures.particle = held.textures[held.elements[0].faces.up.texture.slice(1)];
json(assets, 'models/item/glowcap_skewer_held', held);
json(assets, 'items/glowcap_skewer', {
  model: {
    type: 'minecraft:select',
    property: 'minecraft:display_context',
    cases: [{ when: ['gui', 'ground', 'fixed'], model: simple('glowcap_skewer') }],
    fallback: simple('glowcap_skewer_held'),
  },
});
json(data, 'recipe/raw_glowcap_skewer', {
  type: 'minecraft:crafting_shapeless',
  category: 'misc',
  ingredients: ['deepwild:glowcap', 'deepwild:glowcap', 'deepwild:glowcap', 'minecraft:stick'],
  result: { id: 'deepwild:raw_glowcap_skewer' },
});
for (const [fire, cookingtime] of [['campfire_cooking', 600], ['smoking', 100], ['smelting', 200]])
  json(data, 'recipe/glowcap_skewer_from_' + fire, {
    type: 'minecraft:' + fire,
    category: 'food',
    cookingtime,
    experience: 0.35,
    ingredient: 'deepwild:raw_glowcap_skewer',
    result: { id: 'deepwild:glowcap_skewer' },
  });

/* ------------------------------------------------------------ spawn eggs */

// Both take the shape of the Icicle Lurker's egg. In turn: rim, shell, light and spots.
const EGG = ['#455b66', '#a5d9f2', '#d3ffff', '#2d6f9f'];
const EGGS = {
  vine_snatcher: ['#101a0e', '#22381a', '#30501f', '#b9508f'],
  moss_snail: ['#2b4636', '#6fa77c', '#9fd0a0', '#2a8f8c'],
};
const shape = decodePng(readFileSync(new URL('textures/item/icicle_lurker_spawn_egg.png', assets)));
for (const [mob, colors] of Object.entries(EGGS)) {
  const pixels = Array.from({ length: 256 }, (_, i) => {
    const color = shape.at(i % 16, i >> 4);
    return colors[EGG.indexOf(color)] ?? color;
  });
  put(assets, `textures/item/${mob}_spawn_egg.png`, texturePng([pixels]));
}
