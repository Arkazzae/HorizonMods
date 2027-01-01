import test from 'node:test';
import assert from 'node:assert/strict';
import { inflateSync } from 'node:zlib';
import { heldTackle, rodIds, thirdPersonTip } from './hands.mjs';

const files = new Map();
heldTackle({
  put: (path, bytes) => files.set(path, Buffer.from(bytes)),
  json: (path, value) => files.set(path, structuredClone(value)),
});
const assets = 'assets/angler/';
const read = (path) => files.get(path + '.json') ?? assert.fail(path);
const texture = (name) => files.get(assets + 'textures/' + name.slice(7) + '.png') ?? assert.fail(name);

test('each held model has geometry and all its textures', () => {
  const shown = (node) => typeof node.model === 'string' ? [node.model] :
    [...(node.cases ?? []).map((c) => c.model), node.fallback, node.on_true, node.on_false].filter(Boolean).flatMap(shown);
  const items = [...files.keys()].filter((path) => path.includes('/items/'));
  assert.ok(items.includes('assets/minecraft/items/fishing_rod.json') && items.includes('assets/minecraft/items/cooked_cod.json'));
  for (const path of items) {
    const id = path.split('/').pop().slice(0, -5);
    const { model } = files.get(path);
    assert.deepEqual(model.cases[0].model.model.split('/').pop(), id);
    for (const name of shown({ ...model, cases: model.cases.slice(1) })) {
      const { elements, textures } = read(assets + 'models/' + name.slice(7));
      assert.ok(elements.length > 0, name);
      for (const { faces } of elements)
        for (const face of Object.values(faces)) assert.ok(textures[face.texture.slice(1)], name + ' ' + face.texture);
      for (const value of Object.values(textures)) if (!value.startsWith('#')) texture(value);
    }
  }
});

test('all rods put the last guide on one hand-space anchor in either hand', () => {
  function turn(x, y, degrees) {
    const radians = (degrees * Math.PI) / 180;
    return [x * Math.cos(radians) - y * Math.sin(radians), x * Math.sin(radians) + y * Math.cos(radians)];
  }
  for (const key of rodIds) {
    const id = key === 'fishing_rod' ? 'cast' : key + '_hand';
    const { elements, display } = read(assets + 'models/item/' + id);
    const guide = elements.at(-1);
    const { origin, angle } = guide.rotation;
    const cord = elements.at(id === 'cast' ? -4 : -2);
    for (const [view, line, target] of [
      ['firstperson', guide, [0, 7, -7]],
      ['thirdperson', cord, thirdPersonTip],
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
  for (const i of rodIds.keys()) {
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

test('the line along the rod is white all over, so that the game can tint it', () => {
  const { textures } = read(assets + 'models/gear/rod_line');
  const png = texture(textures.line);
  const pixels = inflateSync(png.subarray(41, -16));
  for (let y = 0; y < 16; y++) assert.ok(pixels.subarray(65 * y + 1, 65 * (y + 1)).every((v) => v === 255));
});

test('animated rod parts have valid geometry, UVs and textures', () => {
  const parts = ['butt', 'reel', 'spool', 'crank', 'crank_left'];
  const links = ['thick_eye', 'thick', 'thin_eye', 'thin', 'tip'];
  for (const i of rodIds.keys()) {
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
