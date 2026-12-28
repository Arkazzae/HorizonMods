import assert from 'node:assert/strict';
import { readFileSync as read, readdirSync } from 'node:fs';
import { decodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { FLOATS, PIXELS } from './blocks.mjs';
import { HORSETAIL } from './plants.mjs';
import './springback.mjs';
import { readModel } from './view/model.mjs';

const dist = new URL('../../../../dist/hot-springs/', import.meta.url);
const model = readModel('springback', dist);
const names = model.bones.map((b) => b.name);
assert(names.length <= 40, 'the preview holds 40 bones');
for (const [i, pair] of model.pictures.entries()) {
  const [pic, glow] = pair.map((png) => decodePng(png, model.skins[i]));
  assert.deepEqual([pic.width, pic.height], model.atlas.map((n) => n * 16));
  assert.deepEqual([glow.width, glow.height], model.glowAtlas.map((n) => n * 16));
}

// Every frame, with the matrices of the preview: the feet are never in the ground and the head stays on its neck.
const engine = new Function(read(new URL('view/engine.js', import.meta.url), 'utf8') + 'return { M, Mob, place };')();
const mob = new engine.Mob({ mesh() {} }, model);
const lowest = {};
for (const [name, clip] of Object.entries(model.clips)) {
  for (const { bone, keyframes } of clip.animations) {
    assert(names.includes(bone), bone);
    assert(keyframes.every(({ target }) => target.every(Number.isFinite)), name + ' ' + bone);
    if (clip.loop) keyframes[0].target.forEach((v, i) => assert(Math.abs(v - keyframes.at(-1).target[i]) < 0.02, `${name} jumps at ${bone}`));
  }
  lowest[name] = Infinity;
  for (let t = 0; t <= clip.length; t += 0.05) {
    // A looped clip starts over at its very end.
    mob.pose(name, Math.min(t, clip.length - 0.001), engine.place([0, 0, 0]));
    for (const b of model.bones)
      for (const { from, to } of b.cubes)
        for (let c = 0; c < 8; c++) lowest[name] = Math.min(lowest[name], mob.point(b.name, [0, 1, 2].map((i) => ((c >> i) & 1 ? to : from)[i]))[1]);
    const [neck, head] = [mob.point('body', [0, 5, 7]), mob.point('head', [0, 5, 7])];
    assert(Math.hypot(...neck.map((v, i) => v - head[i])) < 2.2, `${name}: the head is off its neck at ${t.toFixed(2)}`);
  }
}
console.log(lowest);
for (const [name, y] of Object.entries(lowest)) if (name !== 'soak') assert(y > -0.75, `${name} sinks to ${y.toFixed(2)}`);

// Blocks: every tile is on disk, the ground has no holes, and every face of a plant shows something that was drawn.
const assets = new URL('assets/deepwild/', dist);
assert.deepEqual(readdirSync(new URL('textures/block/', assets)).sort(), Object.keys(PIXELS).map((n) => n + '.png').sort());
const REEDS = Object.values(HORSETAIL).flatMap(Object.keys);
const PLANTS = [...REEDS, 'embercup', 'snowmelt_lily'];
for (const [name, px] of Object.entries(PIXELS)) {
  const alphas = [...new Set(px.filter((_, i) => i % 4 === 3))].sort();
  // Pixels are solid or missing, as in the game's own flat plants.
  const cut = PLANTS.includes(name) || FLOATS.includes(name) || name === 'travertine_drips' || name.startsWith('pointed_');
  assert.deepEqual(alphas, cut ? [0, 255] : [255], name);
}
for (const name of PLANTS) {
  const { elements, textures } = JSON.parse(read(new URL(`models/block/${name}.json`, assets), 'utf8'));
  const picture = REEDS.includes(name) ? 'whistling_horsetail' : name;
  assert.equal(textures.all, 'deepwild:block/' + picture);
  for (const { from, to, faces } of elements) {
    assert([...from, ...to].every((v) => v >= -16 && v <= 32) && from.every((v, i) => v <= to[i]), name);
    for (const { uv } of Object.values(faces)) {
      const [u0, u1] = [uv[0], uv[2]].sort((a, b) => a - b);
      assert(uv.every((v) => v >= 0 && v <= 16) && u1 > u0 && uv[3] > uv[1], name);
      let drawn = 0;
      for (let v = uv[1]; v < uv[3]; v++) for (let u = u0; u < u1; u++) drawn += PIXELS[picture][(v * 16 + u) * 4 + 3] > 0;
      assert(drawn, `${name} has an empty face at ${uv}`);
    }
  }
}
console.log(`Verified ${Object.keys(model.clips).length} clips, ${model.skins.length} skins, ${Object.keys(PIXELS).length} tiles and ${PLANTS.length} plants.`);
