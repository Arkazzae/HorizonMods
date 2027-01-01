// Draws everything in Fern Gardens again and checks the files that the mod takes from here.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync as read } from 'node:fs';
import { decodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { HARVEST } from './harvest.mjs';
import { PLANTS } from './plants.mjs';
import './snail.mjs';
import './snatcher.mjs';
import './tree-fern.mjs';
import './trees.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path) => JSON.parse(read(new URL(path + '.json', base)));
const picture = (path) => decodePng(read(new URL(`textures/${path}.png`, assets)), path);
const size = (path) => [picture(path).width, picture(path).height];
const own = (name) => {
  assert(name.startsWith('deepwild:'), name);
  return name.slice('deepwild:'.length);
};

/** Every face shows a part of a texture that exists. Returns the elements. */
function mesh(id) {
  const { elements = [], textures = {} } = json(assets, 'models/' + id);
  for (const name of Object.values(textures)) {
    const [width, height] = size(own(name));
    assert(width === height && width % 16 === 0, name);
  }
  for (const { faces } of elements)
    for (const { uv, texture } of Object.values(faces))
      assert(texture.slice(1) in textures && uv.every((v) => v >= 0 && v <= 16), id);
  return elements;
}

for (const id of HARVEST) {
  assert.deepEqual(size('item/' + id), [16, 16]);
  mesh('item/' + id);
  const { components } = json(data, 'horizon/item/' + id);
  assert(components['minecraft:food'].nutrition > 0, id);
}
for (const { from, to, faces } of mesh('item/glowcap_skewer_held')) {
  assert(from.every((low, axis) => low >= 0 && low < to[axis] && to[axis] <= 16));
  assert.equal(Object.keys(faces).length, 6);
}

const models = { moss_snail: 3, vine_snatcher: 3, vine_snatcher_ground: 3 };
let clips = 0;
for (const [id, looks] of Object.entries(models)) {
  const rust = read(new URL(`src/models/${id}.rs`, mod), 'utf8');
  const names = (kind) => [...rust.matchAll(new RegExp(kind + ' \\{ name: "([^"]+)"', 'g'))].map((m) => m[1]);
  const bones = names('Bone');
  const skins = JSON.parse(rust.match(/skins: &(\[.*?\])/)[1]);
  const [cols, rows] = JSON.parse(rust.match(/atlas: (\[.*?\])/)[1]);
  assert.equal(skins.length, looks, id);
  for (const skin of skins)
    assert.deepEqual(size(`entity/${id}${skin === 'default' ? '' : '_' + skin}`), [cols * 16, rows * 16]);
  assert(names('Clip').length, id);
  for (const clip of names('Clip')) {
    clips++;
    for (const { bone } of json(assets, `neoforge/animations/entity/${id}/${clip}`).animations) assert(bones.includes(bone), bone);
  }
}

const used = new Set();
for (const id of PLANTS) {
  mesh('item/' + id);
  const { template, state_properties } = json(data, 'horizon/block/' + id);
  const states = state_properties ?? (template.endsWith('_log') ? { axis: { values: ['x', 'y', 'z'] } } : {});
  const all = Object.values(states).reduce((n, { values }) => n * values.length, 1);
  const { variants } = json(assets, 'blockstates/' + id);
  const covers = (key) => Object.keys(states).reduce((n, k) => (key.includes(k + '=') ? n : n * states[k].values.length), 1);
  assert.equal(Object.keys(variants).reduce((n, key) => n + covers(key), 0), all, id + ' misses a state');
  for (const { model } of Object.values(variants).flat()) used.add(own(model).replace('block/', ''));
}
const drawn = readdirSync(new URL('models/block/', assets)).map((file) => file.replace('.json', ''));
assert.deepEqual([...used].sort(), drawn.filter((name) => PLANTS.some((id) => name.startsWith(id))).sort());
for (const id of used) mesh('block/' + id);

console.log(`Verified ${HARVEST.length} items, ${Object.keys(models).length} models with ${clips} clips and ${PLANTS.length} plants.`);
