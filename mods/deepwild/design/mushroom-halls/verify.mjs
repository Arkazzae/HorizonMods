// Draws everything in Mushroom Halls again and checks the files that the mod takes from here.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync as read } from 'node:fs';
import { decodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { HATS } from './capling.mjs';
import { MATS } from './mold.mjs';
import './export.mjs';
import './pillbug.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path) => JSON.parse(read(new URL(path + '.json', base)));
const picture = (path) => decodePng(read(new URL(`textures/${path}.png`, assets)), path);
const size = (path) => [picture(path).width, picture(path).height];
const own = (name) => name.replace('deepwild:', '');
const SHEETS = new Set(MATS.flat().map((name) => 'block/' + name));

/** Every face of a model shows something that was drawn. Models of the game have no elements of their own here. */
function mesh(id) {
  const { elements = [], textures = {} } = json(assets, 'models/' + id);
  for (const name of Object.values(textures)) if (name.startsWith('deepwild:')) assert.deepEqual(size(own(name)), SHEETS.has(own(name)) ? [32, 32] : [16, 16], name);
  for (const { from, to, faces } of elements) {
    assert([...from, ...to].every((v) => v >= -16 && v <= 32) && from.every((v, i) => v <= to[i]), id);
    for (const { uv, texture } of Object.values(faces)) {
      const [[u0, u1], [v0, v1]] = [[uv[0], uv[2]], [uv[1], uv[3]]].map((ends) => ends.sort((a, b) => a - b));
      assert(u0 >= 0 && v0 >= 0 && u1 <= 16 && v1 <= 16 && u1 > u0 && v1 > v0, `${id}: ${uv}`);
      const pixels = picture(own(textures[texture.slice(1)]));
      const fine = pixels.width / 16;
      let drawn = false;
      for (let v = Math.floor(v0 * fine); v < v1 * fine; v++) for (let u = Math.floor(u0 * fine); u < u1 * fine; u++) drawn ||= Boolean(pixels.at(u, v));
      assert(drawn, `${id} has an empty face at ${uv}`);
    }
  }
}

const FUNGI = ['chanterelle', 'inkcap', 'coral_fungus', 'lions_mane', 'oyster_mushroom', 'hanging_hyphae'];
const GIANTS = ['red_mushroom_gills', 'brown_mushroom_gills', 'inkcap_block', 'inkcap_hem', 'chanterelle_block', 'glowcap_block', 'glowcap_gills'];
const BLOCKS = [...FUNGI, ...GIANTS, 'mold', 'mold_film'];
const used = new Set();
for (const id of BLOCKS) {
  const { variants, multipart } = json(assets, 'blockstates/' + id);
  const looks = variants ? Object.values(variants) : multipart.map((part) => part.apply);
  for (const { model } of looks.flat()) used.add(own(model));
  if (variants) {
    const states = Object.values(json(data, 'horizon/block/' + id).state_properties ?? {});
    assert.equal(Object.keys(variants).length, states.reduce((n, { values }) => n * (values?.length ?? 2), 1), id + ' misses a state');
  }
  assert(json(data, 'loot_table/blocks/' + id).pools.length, id);
}
used.forEach(mesh);

const mobs = { capling: Object.keys(HATS).length, pill_bug: 2 };
let clips = 0;
for (const [id, looks] of Object.entries(mobs)) {
  const rust = read(new URL(`src/models/${id}.rs`, mod), 'utf8');
  const names = (kind) => [...rust.matchAll(new RegExp(kind + ' \\{ name: "([^"]+)"', 'g'))].map((m) => m[1]);
  const [bones, skins] = [names('Bone'), JSON.parse(rust.match(/skins: &(\[.*?\])/)[1])];
  const [cols, rows] = JSON.parse(rust.match(/atlas: (\[.*?\])/)[1]);
  // The first skin has the plain name.
  for (const [i, skin] of skins.entries()) assert.deepEqual(size(`entity/${id}${i ? '_' + skin : ''}`), [cols * 16, rows * 16]);
  assert(skins.length >= looks, id);
  for (const clip of names('Clip')) {
    clips++;
    for (const { bone } of json(assets, `neoforge/animations/entity/${id}/${clip}`).animations) assert(bones.includes(bone), bone);
  }
  assert.deepEqual(size(`item/${id}_spawn_egg`), [16, 16]);
}
for (const name of ['spore', 'gleam', 'ink_drop']) for (const dot of json(assets, 'particles/' + name).textures) assert(size('particle/' + own(dot))[0] <= 16);
const recipes = readdirSync(new URL('recipe/', data)).filter((file) => /^roasted_|inkcap|coral/.test(file));
assert.equal(recipes.length, 8);
console.log(`Verified ${BLOCKS.length} blocks with ${used.size} models and ${Object.keys(mobs).length} mobs with ${clips} clips.`);
