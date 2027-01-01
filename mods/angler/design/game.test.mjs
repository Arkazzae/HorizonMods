import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const path = (file) => new URL('../mod/' + file, import.meta.url);
const read = (file) => JSON.parse(readFileSync(path(file + '.json'), 'utf8'));
const assets = 'assets/angler/';
const data = 'data/angler/';
const all = (dir) => readdirSync(path(dir)).map((file) => file.replace(/\.json$/, ''));
const tab = read(data + 'horizon/creative_tab/tackle');
const rods = tab.items.filter((id) => id.endsWith('_rod')).concat('minecraft:fishing_rod');

/** Every model an item can show. */
const shown = (node) => node.model && typeof node.model === 'string' ? [node.model] :
  [...(node.cases ?? []).map((c) => c.model), node.fallback, node.on_true, node.on_false].filter(Boolean).flatMap(shown);

test('each registered item or block has a localized name, icon and creative slot', () => {
  const keys = all(data + 'horizon/item').concat(all(data + 'horizon/block'));
  assert.equal(new Set(keys).size, keys.length);
  assert.deepEqual([...tab.items].sort(), keys.map((id) => 'angler:' + id).sort());
  const en = read(assets + 'lang/en_us');
  const pl = read(assets + 'lang/pl_pl');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(pl).sort());
  for (const id of keys) {
    for (const lang of [en, pl]) assert.ok(lang['block.angler.' + id] || lang['item.angler.' + id], id);
    for (const name of shown(read(assets + 'items/' + id).model)) {
      const { parent, textures, elements } = read(assets + 'models/' + name.slice(7));
      if (elements) continue;
      assert.match(parent, /^minecraft:item\/(generated|handheld|handheld_rod)$/);
      const icon = readFileSync(path(assets + 'textures/' + textures.layer0.slice(7) + '.png'));
      assert.deepEqual([icon.readUInt32BE(16), icon.readUInt32BE(20)], [16, 16]);
    }
  }
});

test('a rod loses its bobber when the line is out', () => {
  for (const id of rods.filter((id) => id.startsWith('angler:')).map((id) => id.slice(7))) {
    const { property, on_true, on_false } = read(assets + 'items/' + id).model;
    assert.equal(property, 'minecraft:fishing_rod/cast');
    const [out, idle] = [on_true, on_false].map(({ model }) => readFileSync(path(assets + 'textures/' + model.slice(7) + '.png')));
    assert.notDeepEqual(out, idle);
  }
});

test('both enchantments support the complete rod family and exclude each other', () => {
  for (const [a, b] of [
    ['collector', 'trophy'],
    ['trophy', 'collector'],
  ]) {
    const definition = read(data + 'enchantment/' + a);
    assert.deepEqual(definition.supported_items.sort(), [...rods].sort());
    assert.deepEqual(definition.exclusive_set, ['angler:' + b]);
  }
  const recipes = all(data + 'recipe');
  assert.ok(recipes.length);
  for (const id of recipes) {
    const recipe = read(data + 'recipe/' + id);
    assert.ok(recipe.ingredients.length > 0 && recipe.ingredients.length <= 9);
    assert.ok(tab.items.includes(recipe.result.id));
  }
});

test('workbench bills and durability match the generated rod recipes and items', () => {
  const catalog = readFileSync(path('src/catalog.rs'), 'utf8').split('\n');
  for (const id of rods.filter((id) => id.startsWith('angler:'))) {
    const key = id.split(':')[1];
    const row = catalog.find((line) => line.startsWith(`Pole{id:"${id}"`));
    const item = read(data + 'horizon/item/' + key);
    assert.ok(row.includes(`durability:${item.components['minecraft:max_damage']},`), id);
    const bill = [...row.matchAll(/\("([^"]+)",(\d+)\)/g)];
    assert.ok(bill.filter(([, item]) => item !== 'minecraft:fishing_rod').length <= 3, id);
    const items = bill.flatMap(([, item, n]) => Array(Number(n)).fill(item));
    assert.deepEqual(items.sort(), read(data + 'recipe/' + key).ingredients.sort(), id);
  }
});

test('the album has textures for each part and an opening sound', () => {
  for (const id of ['body', 'cover', 'leaf', 'line', 'bobber']) {
    const { textures, elements } = read(assets + 'models/gear/album_' + id);
    for (const { faces } of elements)
      for (const { texture } of Object.values(faces)) assert.ok(textures[texture.slice(1)], id);
  }
  const { sounds } = read(assets + 'sounds')['item.album.open'];
  for (const { name } of sounds) readFileSync(path(assets + 'sounds/' + name.slice(7) + '.ogg'));
});

test('a diver pick keeps iron tool properties and two teeth pay for one upgrade', () => {
  const pick = read(data + 'horizon/item/diver_pickaxe');
  assert.equal(pick.template, 'minecraft:iron_pickaxe');
  assert.equal(pick.components['minecraft:repairable'].items, 'angler:shark_tooth');
  assert.deepEqual(read(data + 'recipe/diver_pickaxe').ingredients, [
    'minecraft:iron_pickaxe', 'angler:shark_tooth', 'angler:shark_tooth', 'minecraft:prismarine_shard',
  ]);
  assert.equal(read(data + 'horizon/item/glow_fish_bucket').max_stack_size, 1);
});

test('every catch counts as a fish and other mods feed animals all the raw ones', () => {
  const tag = (name) => read('data/minecraft/tags/' + name).values;
  const fishes = tag('item/fishes');
  const caught = [...readFileSync(path('src/catalog.rs'), 'utf8').matchAll(/Species\{id:"([^"]+)"/g)].map((m) => m[1]);
  const swimmers = tab.items.filter((id) => id.endsWith('_spawn_egg')).map((id) => id.replace('_spawn_egg', ''));
  const acid = ['pickled_carp', 'spinefish', 'mothers_leech'].map((id) => 'angler:' + id);
  assert.deepEqual([...fishes].sort(), [...caught, ...swimmers, ...acid].sort());
  const shared = readFileSync(new URL('../../../shared/raw_fish.rs', import.meta.url), 'utf8');
  const raw = [...shared.matchAll(/"angler:([a-z_]+)"/g)].map((m) => 'angler:' + m[1]);
  assert.deepEqual(raw.sort(), fishes.filter((id) => !['angler:precooked_trout', 'angler:pickled_carp', 'angler:mothers_leech'].includes(id)).sort());
  assert.deepEqual(tag('item/pickaxes'), ['angler:diver_pickaxe']);
  assert.deepEqual(tag('block/mineable/axe'), ['angler:bench', 'angler:board']);
});
