import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { inflateSync } from 'node:zlib';

const path = (file) => new URL('../mod/' + file, import.meta.url);
const read = (file) => JSON.parse(readFileSync(path(file + '.json'), 'utf8'));
const assets = 'assets/angler/';
const data = 'data/angler/';
const all = (dir) => readdirSync(path(dir)).map((file) => file.replace(/\.json$/, ''));
const tab = read(data + 'horizon/creative_tab/tackle');
const rods = tab.items.filter((id) => id.endsWith('_rod')).concat('minecraft:fishing_rod');

test('each registered item or block has a localized name, icon and creative slot', () => {
  const keys = all(data + 'horizon/item').concat(all(data + 'horizon/block'));
  assert.equal(new Set(keys).size, keys.length);
  assert.deepEqual([...tab.items].sort(), keys.map((id) => 'angler:' + id).sort());
  const en = read(assets + 'lang/en_us');
  const pl = read(assets + 'lang/pl_pl');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(pl).sort());
  for (const id of keys) {
    for (const lang of [en, pl]) assert.ok(lang['block.angler.' + id] || lang['item.angler.' + id], id);
    const view=read(assets+'items/'+id).model;
    if(id.endsWith('_spawn_egg'))assert.equal(view.model,'angler:item/'+id);
    else assert.equal(view.cases[0].when,'gui');
    const icon = readFileSync(path(assets + 'textures/item/' + id + '.png'));
    assert.equal(icon.readUInt32BE(16), 16);
    assert.equal(icon.readUInt32BE(20), 16);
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

test('held models have geometry and all referenced textures exist', () => {
  function verify(node) {
    if (node.cases) {
      node.cases.forEach((v) => verify(v.model));
      return verify(node.fallback);
    }
    if (node.on_true) {
      verify(node.on_true);
      return verify(node.on_false);
    }
    const model = read(assets + 'models/' + node.model.slice(7));
    if (!model.parent) assert.ok(model.elements.length > 0, node.model);
    for (const element of model.elements ?? []) {
      for (const face of Object.values(element.faces))
        assert.ok(model.textures[face.texture.slice(1)], node.model + ' ' + face.texture);
    }
    for (const name of Object.values(model.textures)) {
      if (name.startsWith('angler:')) readFileSync(path(assets + 'textures/' + name.slice(7) + '.png'));
    }
  }
  for (const key of tab.items.concat('minecraft:fishing_rod')) {
    const [ns, id] = key.split(':');
    verify(read('assets/' + ns + '/items/' + id).model);
  }
  for(const id of ['cod','salmon','cooked_cod','cooked_salmon','tropical_fish','pufferfish']){
    const node=read('assets/minecraft/items/'+id).model;
    assert.equal(node.cases[0].model.model,'minecraft:item/'+id);
    verify(node.fallback);
  }
  const bodies = all(assets + 'models/item').filter((id) => id.endsWith('_body'));
  assert.ok(bodies.length);
  for (const id of bodies) {
    const png = readFileSync(path(assets + 'textures/item/' + id + '.png'));
    assert.equal(png.readUInt32BE(16), 64);
    assert.equal(png.readUInt32BE(20), 64);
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

test('all rods put the last guide on one hand-space anchor in either hand', () => {
  function turn(x, y, degrees) {
    const radians = (degrees * Math.PI) / 180;
    return [x * Math.cos(radians) - y * Math.sin(radians), x * Math.sin(radians) + y * Math.cos(radians)];
  }
  for (const key of rods) {
    const id = key === 'minecraft:fishing_rod' ? 'cast' : key.slice(7) + '_hand';
    const { elements, display } = read(assets + 'models/item/' + id);
    const guide = elements.at(-1);
    const { origin, angle } = guide.rotation;
    const cord = elements.at(id === 'cast' ? -4 : -2);
    for (const [view, line, target] of [
      ['firstperson', guide, [0, 7, -7]],
      ['thirdperson', cord, [1.08, 18.75, 2.1]],
    ]) {
      for (const side of [1, -1]) {
        const { rotation, translation, scale } = display[view + (side === 1 ? '_righthand' : '_lefthand')];
        let [x, y, z] = [line, guide, line].map((el, i) => (el.from[i] + el.to[i]) / 2 - origin[i]);
        [x, y] = turn(x, y, angle);
        [x, y, z] = [x, y, z].map((v, i) => (v + origin[i] - 8) * scale[i]);
        [x, y] = turn(x, y, rotation[2] * side);
        [z, x] = turn(z, x, rotation[1] * side);
        const actual = [x + side * translation[0], y + translation[1], z + translation[2]];
        assert.ok(
          actual.every((v, i) => Math.abs(v - target[i] * (i === 0 ? side : 1)) < 1e-5),
          id + ' ' + view + ' ' + actual,
        );
      }
    }
  }
});

test('each rod has a separate textured bobber in first person', () => {
  for (const i of rods.keys()) {
    const { textures, elements } = read(assets + 'models/gear/float_' + i);
    assert.ok(elements.length);
    for (const { from, to, faces } of elements) {
      assert.ok(from.every((n, axis) => n >= 0 && n < to[axis]));
      for (const { texture } of Object.values(faces)) assert.ok(textures[texture.slice(1)]);
    }
  }
  // In first person every rod is drawn without the bobber of its model.
  const { cases } = read('assets/minecraft/items/fishing_rod').model;
  assert.equal(cases[1].model.model, 'angler:item/cast');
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

test('the line along the rod is white all over, so that the game can tint it', () => {
  const { textures } = read(assets + 'models/gear/rod_line');
  const png = readFileSync(path(assets + 'textures/' + textures.line.slice(7) + '.png'));
  const pixels = inflateSync(png.subarray(41, -16));
  for (let y = 0; y < 16; y++) assert.ok(pixels.subarray(65 * y + 1, 65 * (y + 1)).every((v) => v === 255));
});

test('animated rod parts have valid geometry, UVs and textures', () => {
  const parts = ['butt', 'reel', 'spool', 'crank', 'crank_left'];
  const links = ['thick_eye', 'thick', 'thin_eye', 'thin', 'tip'];
  for (const i of rods.keys()) {
    const segments = i === 6 ? Array.from({ length: 8 }, (_, k) => 'link_' + k) : links;
    for (const name of [...parts, ...segments]) {
      const { textures, elements } = read(assets + 'models/gear/rod_' + i + '_' + name);
      assert.ok(elements.length > 0, i + ' ' + name);
      for (const { from, to, faces } of elements) {
        assert.ok(from.every((n, axis) => n < to[axis]), i + ' ' + name);
        for (const { texture, uv } of Object.values(faces)) {
          assert.ok(textures[texture.slice(1)]);
          assert.ok(uv.every((n) => n >= 0 && n <= 16));
        }
      }
    }
  }
});
