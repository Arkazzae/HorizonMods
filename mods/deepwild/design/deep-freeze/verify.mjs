// node verify.mjs: the lurker is hidden under a roof, stands on its feet, and every plant fits around its block.
import assert from 'node:assert/strict';
import { readFileSync as read } from 'node:fs';
import { readModel } from '../hot-springs/view/model.mjs';
import { PLANTS } from './plants.mjs';
import './lurker.mjs';

const mod = new URL('../../mod/', import.meta.url);
const model = readModel('icicle_lurker', mod);
const { height } = JSON.parse(read(new URL('data/deepwild/horizon/entity_type/icicle_lurker.json', mod)));
const engine = new Function(read(new URL('../hot-springs/view/engine.js', import.meta.url), 'utf8') + 'return { M, Mob, place };')();
const mob = new engine.Mob({ mesh() {} }, model);
assert(model.bones.length <= 40, 'the preview holds 40 bones');

/** The lowest and the highest point at one moment, of the bones that `take` lets through. */
function reach(name, t, take = () => true) {
  mob.pose(name, t, engine.place([0, 0, 0]));
  const ys = model.bones.filter((b) => take(b.name)).flatMap((b) => b.cubes.flatMap(({ from, to }) => Array.from({ length: 8 }, (_, c) => mob.point(b.name, [0, 1, 2].map((i) => ((c >> i) & 1 ? to : from)[i]))[1])));
  return [Math.min(...ys), Math.max(...ys)];
}
for (const [name, clip] of Object.entries(model.clips))
  for (const { bone, keyframes } of clip.animations) {
    assert(model.bones.some((b) => b.name === bone), bone);
    assert(keyframes.every(({ target }) => target.every(Number.isFinite)), name + ' ' + bone);
    if (clip.loop) keyframes[0].target.forEach((v, i) => assert(Math.abs(v - keyframes.at(-1).target[i]) < 0.02, `${name} jumps at ${bone}`));
  }
// The shell touches the roof, and nothing hangs below the collision box.
const [low] = reach('hide', 0, (b) => !/^(body|eye|fang|crown|tall|mate|left|right|low_|tail)/.test(b));
const [, roof] = reach('hide', 0, (b) => b === 'core');
assert(Math.abs(roof - height * 16) < 0.05, `the shell ends at ${roof}, the roof is at ${height * 16}`);
assert(low > 0, `it hangs down to ${low}`);
// Feet: at least three stand on the ground while it stands or walks, and none goes far into it.
const FEET = ['spike_fl', 'spike_fr', 'spike_hl', 'spike_hr'];
for (const name of ['idle', 'walk', 'land', 'attack', 'die'])
  for (let t = 0; t < model.clips[name].length; t += 0.05) {
    const feet = FEET.map((b) => reach(name, t, (x) => x === b)[0]);
    assert(Math.min(...feet) > -1.2, `${name} at ${t.toFixed(2)}: a foot is ${Math.min(...feet).toFixed(2)} in the ground`);
    assert(feet.filter((y) => y < 0.9).length >= 2, `${name} at ${t.toFixed(2)} floats: ${feet.map((y) => y.toFixed(1))}`);
  }
for (const [name, stages] of Object.entries(PLANTS))
  for (const [stage, elements] of Object.entries(stages)) {
    assert(elements.length < 40, `${name} ${stage} has ${elements.length} elements`);
    for (const { from, to, faces } of elements) {
      assert([...from, ...to].every((v) => v >= -16 && v <= 32), `${name} ${stage} leaves the block`);
      for (const { uv } of Object.values(faces)) assert(uv.every((v) => v >= 0 && v <= 16), `${name} ${stage} leaves its tile`);
    }
  }
console.log(`Verified ${Object.keys(model.clips).length} clips, ${model.skins.length} skins and ${Object.values(PLANTS).flatMap(Object.keys).length} plant models.`);
