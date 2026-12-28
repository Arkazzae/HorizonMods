import { test } from 'node:test';
import assert from 'node:assert/strict';
import models from './assets/models.json' with { type: 'json' };
import textures from './assets/textures.json' with { type: 'json' };
import { items, footwear } from './items.mjs';
import { pair } from './boots.mjs';

const geometry = { ...models };
for (const id of footwear) geometry[id] = { boxes: pair(id === 'slime_boots') };

test('Every gadget has geometry with valid UVs and embedded PNG textures', () => {
  for (const { id } of items) {
    const m = geometry[id];
    assert.ok(m.boxes.length, id);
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
