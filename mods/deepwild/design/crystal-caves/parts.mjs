// What the scripts of the Crystal Caves share: writing blocks, items and loot into the mod.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { put } from '../../../../shared/mobs/rig.mjs';

const mod = new URL('../../mod/', import.meta.url);
export const assets = new URL('assets/deepwild/', mod);
export const data = new URL('data/deepwild/', mod);
export const tags = new URL('data/minecraft/tags/block/', mod);
export const own = (path) => 'deepwild:' + path;
export const tile = (name) => own('block/' + name);
export const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
export const named = (key) => assert(names.every((all) => all[key]), key + ' has no name');

export const HUES = ['violet', 'rose', 'honey'];
// Faces between two blocks of one colour are left out, as with glass.
export const GLASS = { violet: 'purple', rose: 'pink', honey: 'orange' };
/** What the creative tab shows, in this order. */
export const shown = [];

/* ---------------------------------------------------------------- loot */

export const item = (name, count, more = []) => ({
  type: 'minecraft:item',
  name,
  ...((count !== 1 || more.length) && { modifier: [...(count !== 1 ? [{ type: 'minecraft:set_count', count }] : []), ...more] }),
});
export const some = (min, max) => ({ type: 'minecraft:uniform', min, max });
export const silk = (name) => ({ ...item(own(name), 1), condition: 'minecraft:tool/can_silk_touch' });
const blockLoot = (id, pools) => json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', pools });
export const itself = (id) => [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: [item(own(id), 1)] }];
/** Shards, more of them with Fortune, or the block itself with Silk Touch. */
export const shards = (id, hue, count, most) => ({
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

export function block(id, definition, variants, pools = itself(id), icon = tile(id)) {
  named('block.deepwild.' + id);
  json(data, 'horizon/block/' + id, definition);
  json(assets, 'blockstates/' + id, { variants });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: icon } });
  blockLoot(id, pools);
  shown.push(own(id));
}
export const flat = (id, layer) => {
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: layer } });
  return own('item/' + id);
};
/** Every crystal shines when a player places it. In a cave only some do: see `Kindling` in room.rs and `kindle` in geodes.rs. */
export const shining = (light) => ({
  state_properties: { lit: { type: 'boolean' } },
  default_state: { lit: 'true' },
  state_light: { properties: ['lit'], values: { true: light, false: 0 }, default: light },
});

/* ------------------------------------------------- tags and creative tab */

/** Adds what this script has shown to the tools that mine it and to the creative tab, which design/build.py writes before. */
export function finish() {
  const blocks = shown.filter((id) => !id.endsWith('_shard') && !id.endsWith('_sapling'));
  const mined = JSON.parse(readFileSync(new URL('mineable/pickaxe.json', tags)));
  mined.values = [...new Set([...mined.values, ...blocks])];
  json(tags, 'mineable/pickaxe', mined);
  const tab = JSON.parse(readFileSync(new URL('horizon/creative_tab/deepwild.json', data)));
  tab.items = [...new Set([...tab.items, ...shown])];
  json(data, 'horizon/creative_tab/deepwild', tab);
}
