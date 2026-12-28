import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as glider from './glider.mjs';
import imported from './assets/models.json' with { type: 'json' };
import palette from './assets/textures.json' with { type: 'json' };
import { items, footwear } from './items.mjs';
import { pair } from './boots.mjs';

const textures = { ...palette, ...glider.textures };
const geometry = { ...imported, ...glider.models };
for (const id of footwear) geometry[id] = { boxes: pair(id === 'slime_boots') };

test('Every gadget and moving part has geometry with valid UVs and embedded PNG textures', () => {
  for (const { id } of items) assert.ok(geometry[id], id);
  for (const [id, m] of Object.entries(geometry)) {
    assert.ok(m.boxes.length, id);
    for (const [start, end, , faces] of m.boxes) {
      assert.ok([...start, ...end].every((v) => v >= -16 && v <= 32), id);
      assert.ok(start.every((v, i) => v <= end[i]), id);
      assert.equal(faces.length, 6);
      for (const [name, uv, turn] of faces.filter(Boolean)) {
        assert.ok(textures[name]?.startsWith('iVBOR'), id + ' ' + name);
        assert.ok(uv.length === 4 && uv.every((v) => v >= 0 && v <= 16));
        assert.equal(turn % 90, 0);
      }
    }
  }
});
