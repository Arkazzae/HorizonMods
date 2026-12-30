// node verify.mjs: every bug moves without a break and stays on the ground, every block shows something that was drawn.
import assert from 'node:assert/strict';
import { existsSync, readFileSync as read } from 'node:fs';
import { decodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { readModel } from '../hot-springs/view/model.mjs';
import { FRAMES, LOOPS, PIXELS } from './blocks.mjs';
import { ITEMS } from './items.mjs';
import { MOBS } from './mobs.mjs';
import { PROPS } from './props.mjs';
import './larva.mjs';
import './spitter.mjs';
import './burrower.mjs';
import './keeper.mjs';
import { heading } from './mother.mjs';
import './export.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const { Mob, place } = new Function(read(new URL('../hot-springs/view/engine.js', import.meta.url), 'utf8') + 'return { Mob, place };')();

const CLIPS = {
  brood_larva: ['idle', 'walk', 'leap', 'hatch', 'die'],
  brood_spitter: ['idle', 'walk', 'spit', 'dodge', 'die'],
  brood_burrower: ['lurk', 'burst', 'idle', 'walk', 'slash', 'dig', 'die'],
  brood_keeper: ['shut', 'peek', 'walk', 'ram', 'die'],
  brood_mother: ['sleep', 'wake', 'idle', 'walk', 'turn_left', 'turn_right', 'reap', 'slam', 'lay', 'die'],
};
// Here the feet stay on the ground. In the other clips somebody digs, dies, or drives a blade into it.
const STANDS = ['idle', 'walk', 'leap', 'spit', 'dodge', 'shut', 'peek'];
let clips = 0;
for (const [id, names] of Object.entries(CLIPS)) {
  assert(MOBS[id], id);
  const model = readModel(id, mod);
  const bones = model.bones.map((b) => b.name);
  assert(bones.length <= 40, `${id}: the preview holds 40 bones`);
  assert.deepEqual(names.filter((name) => !model.clips[name]), [], id);
  model.pictures.forEach((pair, i) =>
    pair.forEach((png, k) => {
      const pic = decodePng(png, model.skins[i]);
      assert.deepEqual([pic.width, pic.height], [model.atlas, model.glowAtlas][k].map((n) => n * 16), id);
    }),
  );
  const mob = new Mob({ mesh() {} }, model);
  if (id === 'brood_mother') verifyMother(mob);
  for (const [name, clip] of Object.entries(model.clips)) {
    clips++;
    for (const { bone, target, keyframes } of clip.animations) {
      assert(bones.includes(bone), `${id} ${name}: ${bone}`);
      assert(keyframes.every((k) => k.target.every(Number.isFinite)), `${id} ${name} ${bone}`);
      if (clip.loop) keyframes[0].target.forEach((v, i) => assert(Math.abs(v - keyframes.at(-1).target[i]) < 0.05, `${id} ${name}: ${bone} jumps in ${target}`));
    }
    let lowest = Infinity;
    for (let t = 0; t <= clip.length; t += 0.05) {
      mob.pose(name, Math.min(t, clip.length - 0.001), place([0, 0, 0]));
      for (const b of model.bones)
        for (const { from, to } of b.cubes)
          for (let c = 0; c < 8; c++) lowest = Math.min(lowest, mob.point(b.name, [0, 1, 2].map((i) => ((c >> i) & 1 ? to : from)[i]))[1]);
    }
    if (STANDS.includes(name)) assert(lowest > -1.1, `${id} ${name} sinks to ${lowest.toFixed(2)}`);
  }
}

function verifyMother(mob) {
  const feet = mob.model.bones.filter((b) => b.name.startsWith('shin_')).map((b) => {
    const [x, , z] = b.pivot;
    return [b.name, [x, Math.min(...b.cubes.map((c) => c.from[1])), z]];
  });
  for (const [clip, direction] of [['turn_left', 1], ['turn_right', -1], ['reap', 0], ['slam', 0]]) {
    let before = new Map();
    for (let tick = 0; tick <= Math.round(mob.model.clips[clip].length * 20); tick++) {
      const t = tick / 20;
      mob.pose(clip, t, place([0, 0, 0], direction * heading(t), 1.75 / 16));
      const planted = new Map();
      for (const [name, point] of feet) {
        const [x, y, z] = mob.point(name, point);
        assert(y > -0.01, `${clip} ${name} below ground`);
        if (y > 0.01) continue;
        if (before.has(name)) {
          const [a, b] = before.get(name);
          assert(Math.hypot(x - a, z - b) < 0.01, `${clip} ${name} slips on tick ${tick}`);
        }
        planted.set(name, [x, z]);
      }
      assert(planted.size >= (direction ? feet.length / 2 : feet.length), `${clip} loses support`);
      before = planted;
      if (clip === 'reap' && tick === 15) {
        for (const side of ['l', 'r']) {
          const blade = mob.model.bones.find((b) => b.name === 'blade_' + side);
          const [x, , z] = blade.pivot;
          const tip = mob.point(blade.name, [x, Math.min(...blade.cubes.map((c) => c.from[1])), z]);
          assert(Math.abs(tip[0]) < 0.5 && tip[1] > 0 && tip[1] < 1.8 && tip[2] > 5.5 && tip[2] < 6, 'scythes miss the damage window');
        }
      }
    }
  }
}

// Every tile is in the mod, and only the acid and the membrane let light through. The rest is solid or missing.
const CUT = ['acid_gland', 'brood_egg', 'brood_fringe', 'brood_sinew', 'cocoon', 'feelers', 'slime_edge'];
const CLEAR = ['acid_flow', 'acid_still', 'membrane'];
/** Only the preview uses these. The membrane of the game is in gear.mjs. */
const PREVIEW = ['membrane', 'slime_edge'];
for (const [name, px] of Object.entries(PIXELS)) {
  assert(existsSync(new URL(`textures/block/${name}.png`, assets)) || PREVIEW.includes(name), name);
  if (LOOPS[name]) assert.equal(LOOPS[name].length, FRAMES, name);
  for (const frame of LOOPS[name] ?? [px]) {
    const alphas = new Set(frame.filter((_, i) => i % 4 === 3));
    if (!CLEAR.includes(name)) assert([...alphas].every((a) => a === 255 || (a === 0 && CUT.includes(name))), name);
  }
}

// Every face of a thing that grows shows a part of the picture that was drawn.
for (const [name, elements] of Object.entries(PROPS)) {
  const { textures } = JSON.parse(read(new URL(`models/block/${name}.json`, assets), 'utf8'));
  for (const { from, to, faces } of elements) {
    assert([...from, ...to].every((v) => v >= -16 && v <= 32) && from.every((v, i) => v <= to[i]), name);
    for (const { uv, texture } of Object.values(faces)) {
      const picture = textures[texture.slice(1)].split('/').at(-1);
      const [[u0, u1], [v0, v1]] = [0, 1].map((i) => [uv[i], uv[i + 2]].sort((a, b) => a - b));
      assert(uv.every((v) => v >= 0 && v <= 16) && u1 > u0 && v1 > v0, `${name}: ${uv}`);
      let drawn = 0;
      for (let v = Math.floor(v0); v < v1; v++) for (let u = Math.floor(u0); u < u1; u++) drawn += PIXELS[picture][(v * 16 + u) * 4 + 3] > 0;
      assert(drawn, `${name} has an empty face at ${uv} of ${picture}`);
    }
  }
}
for (const name of Object.keys(ITEMS)) assert(existsSync(new URL(`textures/item/${name}.png`, assets)), name);
console.log(`Verified ${Object.keys(CLIPS).length} bugs with ${clips} clips, ${Object.keys(PIXELS).length} tiles, ${Object.keys(PROPS).length} models and ${Object.keys(ITEMS).length} items.`);
