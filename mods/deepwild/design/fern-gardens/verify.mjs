import assert from 'node:assert/strict';
import { copyFileSync, readFileSync as read } from 'node:fs';
import { decodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import './fauna.mjs';
import './food.mjs';

const root = 'dist/fern-gardens/';
const json = (path) => JSON.parse(read(root + path));
const img = (path) => decodePng(read(root + path), path);
const sprites = [
  'fern_shoot',
  'snatcher_fruit',
  'glowcap',
  'glowcap_skewer',
  'fern_rolls',
  'snatcher_juice',
  'stuffed_cap',
];
for (const [i, id] of sprites.entries()) {
  const ns = i < 4 ? 'deepwild' : 'foodandfestivities';
  const dir = 'assets/' + ns + '/';
  const icon = img(dir + 'textures/item/icon/' + id + '.png');
  assert.deepEqual([icon.width, icon.height], [16, 16]);
  const item = json(dir + 'items/' + id + '.json').model;
  const gui = i < 3 ? item : item.cases[0].model;
  assert.equal(gui.model, ns + ':item/' + id);
  const flat = json(dir + 'models/item/' + id + '.json');
  assert.equal(flat.textures.layer0, ns + ':item/icon/' + id);
  if (i < 3) continue;
  assert.equal(item.property, 'minecraft:display_context');
  assert.equal(item.cases[0].when, 'gui');
  assert.equal(item.fallback.model, ns + ':item/' + id + '_held');
  const mesh = json(dir + 'models/item/' + id + '_held.json');
  assert(mesh.elements.length > 0);
  for (const name of new Set(Object.values(mesh.textures))) {
    const [scope, path] = name.split(':');
    assert.equal(scope, ns);
    const tex = img(dir + 'textures/' + path + '.png');
    assert.deepEqual([tex.width, tex.height], [16, 16]);
  }
  for (const box of mesh.elements) {
    assert(box.from.every((lo, k) => lo >= 0 && lo < box.to[k] && box.to[k] <= 16));
    assert.equal(Object.keys(box.faces).length, 6);
    for (const face of Object.values(box.faces)) {
      assert(face.texture.slice(1) in mesh.textures);
      assert(face.uv.every((v) => v >= 0 && v <= 16));
    }
  }
}
for (const id of ['moss_snail', 'vine_snatcher', 'vine_snatcher_ground']) {
  const rust = read(root + 'src/models/' + id + '.rs', 'utf8');
  const bones = [...rust.matchAll(/Bone \{ name: "([^"]+)"/g)].map((m) => m[1]);
  const skins = JSON.parse(rust.match(/skins: &(\[.*?\])/)[1]);
  const [cols, rows] = JSON.parse(rust.match(/atlas: (\[.*?\])/)[1]);
  assert.equal(skins.length, 3);
  for (const skin of skins) {
    const pic = img(
      'assets/deepwild/textures/entity/' + id + (skin === 'default' ? '' : '_' + skin) + '.png',
    );
    assert.deepEqual([pic.width, pic.height], [cols * 16, rows * 16]);
  }
  const clips = [...rust.matchAll(/Clip \{ name: "([^"]+)"/g)].map((m) => m[1]);
  assert(clips.length);
  for (const clip of clips) {
    const asset = json('assets/deepwild/neoforge/animations/entity/' + id + '/' + clip + '.json');
    for (const channel of asset.animations) assert(bones.includes(channel.bone), id + '/' + channel.bone);
  }
}
console.log('Verified seven icons, four held models, nine skins and all clip targets.');

// Both forms are still owned by Friends & Foes. Leave the other studies in dist.
const live = 'mods/friendsandfoes/mod/';
const sync = process.argv.includes('--sync-snatcher');
for (const id of ['vine_snatcher', 'vine_snatcher_ground']) {
  const mesh = 'src/models/' + id + '.rs';
  const rust = read(root + mesh, 'utf8');
  const files = [mesh];
  for (const skin of JSON.parse(rust.match(/skins: &(\[.*?\])/)[1])) {
    files.push('assets/deepwild/textures/entity/' + id + (skin === 'default' ? '' : '_' + skin) + '.png');
  }
  for (const [, clip] of rust.matchAll(/Clip \{ name: "([^"]+)"/g)) {
    files.push('assets/deepwild/neoforge/animations/entity/' + id + '/' + clip + '.json');
  }
  for (const file of files) {
    const target = live + file.replace('assets/deepwild/', 'assets/friendsandfoes/');
    if (sync) copyFileSync(root + file, target);
    if (file.endsWith('.png')) {
      // Encoders can produce different streams of the same pixels.
      const source = img(file);
      const packed = decodePng(read(target), target);
      assert.equal(source.width, packed.width);
      assert.equal(source.height, packed.height);
      for (let y = 0; y < source.height; y++)
        for (let x = 0; x < source.width; x++) assert.equal(source.at(x, y), packed.at(x, y), target);
    } else assert.equal(read(root + file, 'utf8'), read(target, 'utf8'), target);
  }
}
console.log('Both snatcher forms match Friends & Foes.');
