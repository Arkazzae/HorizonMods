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
  assert.equal(keys.length, 56);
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
  assert.equal(rods.length, 12);
  for (const [a, b] of [
    ['collector', 'trophy'],
    ['trophy', 'collector'],
  ]) {
    const definition = read(data + 'enchantment/' + a);
    assert.deepEqual(definition.supported_items.sort(), [...rods].sort());
    assert.deepEqual(definition.exclusive_set, ['angler:' + b]);
  }
  const recipes = all(data + 'recipe');
  assert.equal(recipes.length, 19);
  for (const id of recipes) {
    const recipe = read(data + 'recipe/' + id);
    assert.ok(recipe.ingredients.length > 0 && recipe.ingredients.length <= 9);
    assert.ok(tab.items.includes(recipe.result.id));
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
  assert.equal(bodies.length, 43);
  for (const id of bodies) {
    const png = readFileSync(path(assets + 'textures/item/' + id + '.png'));
    assert.equal(png.readUInt32BE(16), 64);
    assert.equal(png.readUInt32BE(20), 64);
  }
});

test('the parts of the open album make up the closed one', () => {
  const boxes = (id) => read(assets + 'models/' + id).elements.length;
  for (const id of ['body', 'cover', 'leaf', 'line', 'bobber']) {
    const { textures, elements } = read(assets + 'models/gear/album_' + id);
    for (const { faces } of elements)
      for (const { texture } of Object.values(faces)) assert.ok(textures[texture.slice(1)], id);
  }
  // The closed model also has three boxes of the hanging bobber.
  assert.equal(boxes('item/album_hand'), boxes('gear/album_body') + boxes('gear/album_cover') + 3);
  const { sounds } = read(assets + 'sounds')['item.album.open'];
  for (const { name } of sounds) readFileSync(path(assets + 'sounds/' + name.slice(7) + '.ogg'));
});

test('all twelve rods put the last guide on one hand-space anchor in either hand', () => {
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

test('each rod has a loose bobber that hangs from the middle of its block', () => {
  for (const i of rods.keys()) {
    const { textures, elements } = read(assets + 'models/gear/float_' + i);
    assert.ok(elements.length >= 8);
    const top = Math.max(...elements.map((el) => el.to[1]));
    assert.ok(Math.abs(top - 16) < 1e-6);
    const cord = elements.find((el) => Math.abs(el.to[1] - top) < 1e-6);
    for (const axis of [0, 2]) assert.ok(Math.abs((cord.from[axis] + cord.to[axis]) / 2 - 8) < 1e-6);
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

test('the line along the rod is white all over, so that the game can tint it', () => {
  const { textures } = read(assets + 'models/gear/rod_line');
  const png = readFileSync(path(assets + 'textures/' + textures.line.slice(7) + '.png'));
  const pixels = inflateSync(png.subarray(41, -16));
  for (let y = 0; y < 16; y++) assert.ok(pixels.subarray(65 * y + 1, 65 * (y + 1)).every((v) => v === 255));
});

test('each rod has every part that bends or turns, and its links meet', () => {
  const chain = ['thick_eye', 'thick', 'thin_eye', 'thin', 'thin_eye', 'thin', 'thin_eye', 'tip'];
  const span = (elements, axis) => [
    Math.min(...elements.map((el) => el.from[axis])),
    Math.max(...elements.map((el) => el.to[axis])),
  ];
  for (const i of rods.keys()) {
    const part = (name) => {
      const { textures, elements } = read(assets + 'models/gear/rod_' + i + '_' + name);
      assert.ok(elements.length > 0, i + ' ' + name);
      for (const { from, to, faces } of elements) {
        assert.ok(from.every((n, axis) => n < to[axis]), i + ' ' + name);
        for (const { texture, uv } of Object.values(faces)) {
          assert.ok(textures[texture.slice(1)]);
          assert.ok(uv.every((n) => n >= 0 && n <= 16));
        }
      }
      return elements;
    };
    assert.ok(span(part('butt'), 1)[1] >= 11 - 1e-6);
    for (const name of ['reel', 'spool']) assert.ok(span(part(name), 2)[1] > 10);
    const [right, left] = ['crank', 'crank_left'].map((name) => span(part(name), 0));
    assert.deepEqual(left, [16 - right[1], 16 - right[0]]);
    for (const [k, name] of chain.entries()) {
      const [low, high] = span(part(i === 6 ? 'link_' + k : name), 1);
      assert.ok(low <= 1e-6 && high >= 3 - 1e-6, i + ' link ' + k);
    }
  }
});
