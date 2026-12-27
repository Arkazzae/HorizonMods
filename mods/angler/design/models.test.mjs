import { inflateSync } from 'node:zlib';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { access } from 'node:fs/promises';
import {
  fish,
  itemArt,
  pixels,
  gear,
  waters,
  lists,
  rodFor,
  model,
  models,
  glb,
  materialTiles,
  encodeTiles,
  encodePng,
  fishingHud,
  fishingScenes,
  fishingLamps,
  benchPanel,
  slotPos,
  benchBlock,
  stages,
  planFor,
  albumStage,
  validBuild,
  buildCost,
  starterRod,
  starterForms,
  treasureTable,
  rodStats,
  catchTable,
} from './assets.mjs';

test('all habitats have fish, valid rods, bobbers and bait', () => {
  assert.equal(fish.flat().length, 24);
  assert.equal(fish.flat().filter((o) => o.icon).length, 20);
  for (const [d, places] of waters.entries()) {
    const [species, rods, floats, bait] = lists[d];
    for (const [index, name] of places.entries()) {
      const matches = species.filter((f) => f.locations.includes(index));
      assert.ok(matches.length, name);
      for (const f of matches) {
        const rod = rods[rodFor(d, f, index)];
        assert.ok(rod && floats[rod.float] && bait[f.b], f.name);
      }
    }
    for (const item of bait)
      assert.ok(
        species.some((f) => f.b === item.i),
        item.name,
      );
  }
  assert.equal(new Set(fish[2].map((f) => rodFor(2, f))).size, 2);
  assert.ok(gear.some((o) => o.shape === 'board'));
  assert.ok(gear.some((o) => o.shape === 'album'));
});
test('all entries have geometry, unique filenames and working icon paths', async () => {
  assert.equal(new Set(models.map((o) => o.id)).size, models.length);
  for (const o of models) {
    if (o.icon) await access(new URL(o.icon, import.meta.url));
    const { faces, dims } = model(o);
    assert.ok(dims.every((n) => n >= 1) && faces.length > 0, o.name);
    for (const f of faces) assert.match(f.col, /^#[a-f0-9]{6}$/i);
  }
});
test('GLB chunks and vertex data agree with the preview', () => {
  for (const o of models) {
    const b = Buffer.from(glb(o));
    assert.equal(b.toString('ascii', 0, 4), 'glTF');
    assert.equal(b.readUInt32LE(4), 2);
    assert.equal(b.readUInt32LE(8), b.length);
    const end = 20 + b.readUInt32LE(12);
    const doc = JSON.parse(b.toString('utf8', 20, end));
    assert.equal(doc.nodes[0].name, o.name);
    assert.equal(doc.accessors[0].count, model(o).faces.length * 6);
    assert.equal(b.readUInt32LE(end), b.length - end - 8);
    const data = new Float32Array(b.buffer, b.byteOffset + end + 8, doc.bufferViews[0].byteLength / 4);
    assert.ok(data.every(Number.isFinite), o.name);
    assert.equal(data.length, (doc.accessors[0].count * doc.bufferViews[0].byteStride) / 4);
  }
});
test('album item silhouettes, model variants and PNG dimensions', () => {
  for (const species of fish.flat()) {
    const body = model(species),
      item = model(species.item);
    assert.equal(item.dims[2], 1);
    assert.ok(body.dims[2] > 1, species.id);
    const tile = materialTiles(species)[species.id];
    assert.equal(tile.length, 256);
    const texture = Buffer.from(encodeTiles([tile]));
    assert.equal(texture.readUInt32BE(16), 16);
    assert.equal(texture.readUInt32BE(20), 16);
    for (const f of item.faces) assert.equal(f.col, tile[f.uv[1] + 16 * f.uv[2]]);
    const layers = materialTiles(species);
    assert.ok(Object.keys(layers).length > 1);
    for (const f of body.faces) {
      assert.ok(f.a && f.b && f.uv, species.id);
      const [name, u, v] = f.uv;
      assert.notEqual(name, species.id);
      assert.equal(f.col, layers[name][u + v * 16], species.id);
    }
  }
});
test('the record board fits one block and uses its wood and catch textures', () => {
  const board = gear.find((o) => o.shape === 'board');
  const { dims, faces } = model(board);
  assert.equal(dims[0], 16);
  assert.equal(dims[1], 16);
  const tiles = materialTiles(board);
  const used = new Set();
  for (const { uv, col } of faces) {
    if (!uv) continue;
    const [name, u, v] = uv;
    used.add(name);
    assert.equal(tiles[name].length, 256);
    assert.equal(tiles[name][16 * v + u], col);
  }
  for (const name of ['board_oak', 'board_dark_oak', 'board_spruce', 'ice_pike']) assert.ok(used.has(name), name);
});
test('tackle uses the same item pixels on the model front and in the embedded PNG', () => {
  const items = [...gear.slice(3, 6), lists[0][3][0]];
  assert.equal(items.length, 4);
  for (const item of items) {
    const tiles = materialTiles(item);
    const [[name, tile]] = Object.entries(tiles);
    const { faces } = model(item);
    const front = new Map();
    for (const {
      axis,
      sign,
      col,
      xyz: [x, y, z],
      uv: [key, u, v],
    } of faces) {
      assert.equal(name, key);
      assert.equal(col, tile[u + 16 * v]);
      if (axis === 2 && sign === 1) {
        const index = [x, y].join();
        if (!front.has(index) || front.get(index).z < z) front.set(index, { z, u, v });
      }
    }
    const occupied = tile.flatMap((c, i) => (c ? [i] : []));
    assert.deepEqual(
      [...front.values()].map(({ u, v }) => u + 16 * v).sort((a, b) => a - b),
      Array.from(occupied),
      name,
    );
    const buf = Buffer.from(glb(item)),
      end = 20 + buf.readUInt32LE(12);
    const json = JSON.parse(buf.toString('utf8', 20, end));
    const { byteLength, byteOffset } = json.bufferViews[json.images[0].bufferView];
    const png = buf.subarray(end + 8 + byteOffset, end + 8 + byteOffset + byteLength);
    assert.equal(png.readUInt32BE(16), 16);
    const pixels = inflateSync(png.subarray(41, -16));
    assert.deepEqual(pixels.subarray(0, 1040), inflateSync(Buffer.from(encodeTiles([tile])).subarray(41, -16)));
  }
});
test('four HUD mockups preserve the 288 × 76 interior, border and removable catch', () => {
  assert.equal(fishingScenes.length, 4);
  const variants = new Set();
  for (const d of fishingScenes.keys()) {
    const { background, border, action, preview } = fishingHud(d);
    assert.equal(background.filter(Boolean).length, 288 * 76);
    assert.ok(action.some(Boolean) && border.some(Boolean));
    for (let i = 0; i < 300 * 94; i++) {
      assert.equal(preview[i], action[i] || border[i] || background[i]);
      const x = i % 300,
        y = Math.floor(i / 300);
      assert.equal(!!background[i], x >= 6 && x < 294 && y >= 12 && y < 88);
    }
    const png = Buffer.from(encodePng(preview, 300, 94));
    variants.add(png.toString('base64'));
    assert.equal(png.readUInt32BE(16), 300);
    assert.equal(png.readUInt32BE(20), 94);
    assert.equal(inflateSync(png.subarray(41, -16)).length, 94 * 1201);
  }
  assert.equal(variants.size, 4);
});
test('a lit bulb is brighter than the same bulb when it is off', () => {
  assert.equal(fishingLamps.length, 8);
  const light = (tile) =>
    tile.filter(Boolean).reduce((sum, c) => sum + [1, 3, 5].reduce((n, i) => n + parseInt(c.slice(i, i + 2), 16), 0), 0);
  for (let i = 0; i < 8; i += 2) {
    assert.equal(fishingLamps[i].length, 42);
    assert.ok(light(fishingLamps[i + 1]) > 2 * light(fishingLamps[i]));
  }
});
test('workbench uses one block of floor space and the exported 16px tiles', () => {
  const bench = gear.find((o) => o.shape === 'bench');
  const { faces, dims } = model(bench);
  assert.equal(dims[0], 16);
  assert.equal(dims[2], 16);
  const tiles = materialTiles(bench);
  for (const { from, to, faces } of benchBlock.elements) {
    assert.ok(from.every((n, i) => n >= 0 && n < to[i] && to[i] <= (i === 1 ? 32 : 16)));
    for (const { texture, uv } of Object.values(faces)) {
      assert.ok(tiles[texture.slice(1)]);
      assert.ok(uv.every((n) => n >= 0 && n <= 16));
    }
  }
  for (const {
    col,
    uv: [key, u, v],
  } of faces)
    assert.equal(col, tiles[key][v * 16 + u]);
});
test('all stage gates can be reached with existing equipment and without a trophy catch', () => {
  const seen = [new Set(), new Set(), new Set()];
  for (const [stage, step] of stages.entries()) {
    assert.equal(albumStage(step.requires), stage);
    assert.ok(albumStage(seen.map((set) => set.size)) >= stage);
    for (const [d, groups] of lists.entries())
      for (const rod of groups[1]) {
        if (!validBuild(stage, rod, [0, 0, 0])) continue;
        for (const place of planFor(rod).places)
          for (const f of fish[d]) {
            if (f.locations.includes(place) && f.r < 3) seen[d].add(f.id);
          }
      }
  }
  assert.equal(albumStage([6, 5, 4]), 1);
  assert.equal(albumStage([7, 2, 4]), 2);
  assert.equal(albumStage([7, 3, 0]), 3);
  assert.equal(albumStage([7, 3, 1]), 3);
  assert.equal(albumStage([7, 3, 2]), 4);
  assert.ok(!validBuild(3, lists[2][1][0], [0, 0, 0]));
  assert.ok(!validBuild(1, lists[0][1][2], [2, 0, 0]));
  assert.ok(!validBuild(4, lists[2][1][0], [3, 3, 3]));
  assert.ok(validBuild(4, lists[2][1][0], [3, 1, 2]));
  assert.equal(buildCost([3, 0, 0])['Nić'], 17);
});
test('rod and bait modifiers stay bounded for all legal loadouts', () => {
  for (const [d, groups] of lists.entries()) {
    for (const rod of groups[1])
      for (const place of planFor(rod).places) {
        for (let a = 0; a <= 3; a++)
          for (let b = 0; b <= 3; b++)
            for (let c = 0; c <= 3; c++) {
              const levels = [a, b, c];
              if (!validBuild(4, rod, levels)) continue;
              const {
                stats: [line, hook, reel],
                wait,
              } = rodStats(rod, levels, place, false);
              assert.ok(
                line > 0.49 && line <= 1.02 && hook >= 0.92 && hook <= 1.87 && reel >= 92 && reel <= 134.01,
              );
              assert.equal(rodStats(rod, levels, place, true).wait, wait * 0.55);
            }
      }
    for (const i of waters[d].keys())
      for (let b = -1; b < groups[3].length; b++) {
        const odds = catchTable(d, i, b);
        assert.ok(Math.abs(odds.reduce((n, [, v]) => n + v, 0) - 100) < 1e-8);
        assert.equal(odds.at(-1)[1], 20);
        assert.ok(odds.every(([, v]) => v > 0));
        for (const f of fish[d].filter((f) => f.r === 3 && f.locations.includes(i)))
          assert.ok(odds.find(([name]) => name === f.name)[1] < 6.2);
      }
  }
});
test('the starter has a shared blank, plus dangling tackle only before a cast', () => {
  assert.equal(lists.flatMap((g) => g[1]).length, 12);
  const [held, cast] = starterForms;
  assert.ok(held.elements.length > cast.elements.length);
  assert.deepEqual(held.elements.slice(0, cast.elements.length), cast.elements);
  for (const rod of [starterRod, starterRod.cast]) {
    const { willow } = materialTiles(rod);
    assert.equal(willow.length, 256);
    for (const {
      col,
      uv: [name, u, v],
    } of model(rod).faces) {
      assert.equal(name, 'willow');
      assert.equal(col, willow[16 * v + u]);
    }
  }
  assert.equal(rodStats(starterRod, [0, 0, 0], 0, false).stats[2], 92);
});
test('enchantments protect the loot share and cannot remove the bite delay', () => {
  for (const d of [0, 1, 2])
    for (const level of [0, 1, 2, 3]) {
      const drops = treasureTable(d, level);
      assert.ok(Math.abs(drops.reduce((sum, [, p]) => sum + p, 0) - 20) < 1e-8);
      assert.equal(drops[3][1], 1.5 + level * 0.4);
    }
  assert.equal(rodStats(lists[0][1][0], [0, 0, 0], 0, true, 3).wait, 1.8);
  const target = fish[0][0];
  const odds = catchTable(0, 0, 1, target.id);
  assert.ok(odds[0][1] > catchTable(0, 0, 1)[0][1]);
  assert.equal(odds.at(-1)[1], 20);
});
test('the inventory fits all 36 slots on each native workshop background', () => {
  const files = new Set();
  for (let d = 0; d < 3; d++) {
    const panel = benchPanel(d);
    assert.equal(panel.length, 176 * 200);
    assert.equal(panel[0], null);
    const positions = new Set();
    for (let i = 0; i < 36; i++) {
      const [x, y] = slotPos(i);
      assert.ok(x >= 0 && y >= 0 && x + 18 <= 176 && y + 18 <= 200);
      assert.equal(panel[(y + 1) * 176 + x + 1], '#8b8b8b');
      positions.add(y * 176 + x);
    }
    assert.equal(positions.size, 36);
    const png = Buffer.from(encodePng(panel, 176, 200));
    assert.equal(png.readUInt32BE(16), 176);
    assert.equal(png.readUInt32BE(20), 200);
    files.add(png.toString('base64'));
  }
  assert.equal(files.size, 3);
});

test('inventory art fits the 16px grid and keeps distinct silhouettes and original fish markings', () => {
  const rodIds = lists.flatMap((g) => g[1]).map((o) => o.id);
  const keys = [
    ...rodIds,
    ...lists.flatMap((g) => g[2]).map((o) => o.id),
    ...fish.flat().map((o) => o.id),
    'line',
    'hook',
    'reel',
    'album',
    'bait',
    'trophy',
    'bench',
    'board',
  ];
  assert.equal(keys.length, 48);
  assert.deepEqual(Object.keys(itemArt).sort(), keys.sort());
  for (const [name, tile] of Object.entries(itemArt)) {
    assert.equal(tile.length, 256, name);
    assert.ok(tile.includes(null) && tile.some(Boolean), name);
    for (const c of tile) if (c !== null) assert.match(c, /^#[a-f0-9]{6}$/i, name);
  }
  assert.equal(new Set(rodIds.map((id) => itemArt[id].map(Boolean).join())).size, 12);
  for (const { id } of fish.flat())
    pixels[id].forEach((color, i) => {
      if (color) assert.equal(itemArt[id][i], color, id);
    });
});
