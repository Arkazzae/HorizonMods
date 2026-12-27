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

test('each registered item or block has a localized name, icon and creative slot', () => {
  const keys = all(data + 'horizon/item').concat(all(data + 'horizon/block'));
  assert.equal(keys.length, 52);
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
  assert.equal(recipes.length, 18);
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
  assert.equal(bodies.length, 39);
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

test('each custom rod switches from a hanging float to a bare tip after casting', () => {
  for (const id of rods.filter((key) => key.startsWith('angler:'))) {
    const hand = read(assets + 'items/' + id.slice(7)).model.fallback;
    assert.deepEqual(
      hand.cases.map((c) => c.when),
      ['firstperson_righthand', 'firstperson_lefthand'],
    );
    const sides = hand.cases.map(({ model }) => {
      assert.equal(model.property, 'angler:line_out');
      const elements = (node) => read(assets + 'models/' + node.model.slice(7)).elements;
      const cast = elements(model.on_true),
        idle = elements(model.on_false);
      assert.deepEqual(idle.slice(0, cast.length), cast);
      const hanging = idle.slice(cast.length);
      assert.ok(hanging.length >= 8);
      assert.ok(hanging.every((box) => box.faces.up.texture === '#float'));
      return hanging;
    });
    const swap = ([x, y, z]) => [y, x, z];
    for (const [i, piece] of sides[0].entries()) {
      const other = sides[1][i];
      assert.deepEqual(swap(piece.from), other.from);
      assert.deepEqual(swap(piece.to), other.to);
      assert.equal(piece.rotation.angle, -other.rotation.angle);
    }
  }
});
