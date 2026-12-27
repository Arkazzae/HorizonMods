import { test } from 'node:test';
import assert from 'node:assert/strict';
import models from './assets/models.json' with { type: 'json' };
import textures from './assets/textures.json' with { type: 'json' };
import { items, extra } from './items.mjs';
import { concepts } from './concepts.mjs';
import { buildModel, source } from './models.mjs';

test('Each catalog ID has one source and new concepts stay separate', () => {
  assert.equal(new Set(items.map((item) => item.id)).size, 44);
  assert.equal(items.filter((item) => item.group === 'Pomysły').length, 4);
  assert.equal(items.filter((item) => source(item.id) === 'Ikona 2D').length, 9);
  for (const item of items) {
    assert.equal(!!concepts[item.id], item.group === 'Pomysły');
    assert.equal(!!models[item.id], item.group !== 'Pomysły');
  }
  for (const id of extra) assert.ok(models[id].boxes.length, id);
});

test('All faces and sprites have embedded PNG data', () => {
  const blocks = {
    ...models,
    ...Object.fromEntries(Object.entries(concepts).map(([k, boxes]) => [k, { boxes }])),
  };
  for (const [id, m] of Object.entries(blocks)) {
    if (m.sprite) {
      assert.ok(textures[m.sprite], id);
      continue;
    }
    for (const [start, end, , faces] of m.boxes) {
      assert.ok([...start, ...end].every(Number.isFinite), id);
      assert.equal(faces.length, 6);
      for (const [name, uv, turn] of faces.filter(Boolean)) {
        assert.ok(textures[name]?.startsWith('iVBOR'), id + ' ' + name);
        assert.ok(uv.length === 4 && uv.every(Number.isFinite));
        assert.equal(turn % 90, 0);
      }
    }
  }
});

test('Animated model transforms stay finite and return to the same rest pose', () => {
  for (const item of items.filter((i) => !models[i.id]?.sprite)) {
    const model = buildModel(item);
    function frame(t) {
      model.run(t);
      model.root.updateMatrixWorld(true);
      const coords = [];
      model.root.traverseVisible((o) => coords.push(...o.matrixWorld.elements));
      assert.ok(coords.every(Number.isFinite), item.id);
      return coords;
    }
    const rest = frame(0);
    for (let n = 1; n < 40; n++) frame(n / 40);
    assert.deepEqual(frame(0), rest, item.id);
  }
});

test('Each hook casts, pays out its own line and reels back in', () => {
  for (const item of items.slice(0, 2)) {
    const { offset, run } = buildModel(item);
    const [launcher, line] = offset.children;
    const [head, drum] = launcher.children.slice(-2);
    assert.equal(line.visible, false);
    run(0.42);
    assert.equal(line.visible, true);
    assert.ok(head.position.z < -25);
    assert.ok(drum.rotation.x < 0);
    const links = line.children.filter((o) => o.visible);
    assert.ok(links.length > 10);
    if (item.motion === 'chain') assert.ok(links[0].quaternion.angleTo(links[1].quaternion) > 1);
    run(0.96);
    assert.equal(line.visible, false);
    assert.equal(head.position.z, -3);
  }
});
