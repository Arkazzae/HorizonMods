// The keeper of the Ring (Pająk): splinters of foreign rock that gravity holds together. No piece touches the next one. Code
// lays the legs, so every piece of a leg lies at the middle of the model and points forwards.
import { fromRows, hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { places } from './blocks.mjs';
import { filmed } from './film.mjs';
import { COMMON } from './palette.mjs';
import { inner, KEY, stone } from './stone.mjs';

const body = { stone: COMMON.umbra, core: COMMON.core, dust: COMMON.dust };
const skins = { default: ramps({ ...body, light: COMMON.silver }), angry: ramps({ ...body, light: COMMON.sink }) };
const art = (...rows) => fromRows(rows, KEY);

/* ------------------------------------------------------------- pictures */

const dark = (u, v, w, h, side, [x, y, z]) => {
  const n = hash(Math.floor(x) + 40, Math.floor(z) * 3 + Math.floor(y) * 17, 5);
  return n > 0.965 ? ink('dust', 2, 7) : n > 0.93 ? ink('dust', 0) : ink('core', hash((u + v) >> 2, v, 8) > 0.6 ? 2 : 1);
};
// Its eyes lie deep in a crack.
const FACE = art('344433344332', '332223322221', '210b0110b012', '20cc0000cc01', '210b0bb0b012', '221000000122', '122211122211');
// Dust lies in the hollows on its back.
const CREST = art('34443322', '33322221', '32100122', '21000012', '2100ab12', '221abb12', '22211122', '12222211');
const SHELL = art('34443332', '33332221', '33210222', '32200222', '3210a122', '22100b12', '2220ab12', '22210122', '22222211', '11222111');
/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig
  .bone('chest', null, [0, 0, 0])
  .box([-6, -3, -5], [6, 4, 6], { front: FACE, rest: stone(3) })
  .box([-3, 7, -3], [0, 9, 1], { down: null, rest: stone(3) })
  .box([-4, 5, -4], [4, 7, 4], { up: CREST, rest: stone(3) })
  .box([-4, -5, -3], [4, -4, 4], stone(1));
rig.bone('belly', 'chest', [0, 1, -6]).box([-5, -3, -19], [5, 7, -8], dark);
rig.bone('shell_up', 'belly', [0, 8, -13]).box([-4, 8.5, -18], [4, 10.5, -8], { up: SHELL, rest: stone(3) });
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(6.5, 8.5);
  rig.bone('shell_' + name, 'belly', [s * 6, 2, -13]).box([a, -2, -18], [b, 5, -9], stone(2));
  const [c, d] = span(1, 3);
  rig.bone('jaw_' + name, 'chest', [s * 2, -2, 6.5]).box([c, -6, 6.5], [d, -1, 8.5], (u, v) => ink('stone', 5 - v));
}
for (let leg = 0; leg < 8; leg++) {
  rig.bone('hip' + leg, null, [0, 0, 0]).box([-2, -2, 1], [2, 2, 6], { front: inner, back: inner, rest: stone(3) });
  rig.bone('thigh' + leg, null, [0, 0, 0]).box([-2, -2, 1], [2, 2, 8], { back: inner, rest: stone(3) }).box([-1.5, -1.5, 8], [1.5, 1.5, 16], { back: null, front: inner, rest: stone(3) }).box([-1, 1.5, 11], [1, 3.5, 15], { down: null, rest: stone(3) });
  rig.bone('shin' + leg, null, [0, 0, 0]).box([-2, -1.5, 1], [1.5, 2, 9], { back: inner, rest: stone(3) }).box([-1, -1, 9], [1, 1, 19], { back: null, front: inner, rest: stone(3) }).box([-0.5, 2, 2], [1.5, 3.5, 7], { down: null, rest: stone(3) });
  rig.bone('foot' + leg, null, [0, 0, 0]).box([-1, -1, 1], [1, 1, 7], { back: inner, rest: stone(3) }).box([-0.5, -0.5, 7], [0.5, 0.5, 11], () => ink('stone', 5));
}
// Code moves it. The clips only name what it does, and how long that takes.
const still = filmed(() => ({ turn: { chest: [0, 0, 0] }, size: {}, move: {} }));
const CLIPS = { idle: [1, true], leap: [1, true], strike: [0.5, false], broken: [3, false], mend: [1.5, false], die: [1, false] };
const clips = Object.fromEntries(Object.entries(CLIPS).map(([name, [seconds, loops]]) => [name, still(seconds, loops, () => 0)(rig)]));
for (const to of places) save({ id: 'ring_keeper', rig, skins, clips, ...to, source: 'design/gravity-caves/spider.mjs' });
