// The grown Antlion. All that hunger turns into a quiet thing with four lace wings that dances over the water at night.
import { fromRows, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { filmed, wave } from './film.mjs';

const mod = new URL('../../mod/', import.meta.url);
const places = [mod, new URL('../../../../dist/hidden-oasis/', import.meta.url)];
const COMMON = { eye: '1b1420 4a3358 9a6fb0', leg: '3c2c20 5e4630' };
const SKINS = {
  default: { body: '4a3823 6b5234 8d7049 ae9163 cdb588', vein: '6f8f7a 9cc0a4 cdebc9 f3fff0', gold: 'b98a3a e2b95c fbe39a' },
  red: { body: '4d2412 74371b 9a5228 bd7440 dba273', vein: '8f6a55 c79c7c f0cda9 fff2dd', gold: 'b0521f e07c32 fdb768' },
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps({ ...COMMON, ...skin })]));

/* ------------------------------------------------------------- pictures */

const plain = (step) => (u, v, w, h, side) => ink('body', step + (side === 'up' ? 1 : side === 'down' ? -1 : 0));
const rings = (u, v, w, h, side) => {
  const z = side === 'up' || side === 'down' ? v : u;
  return z % 3 === 2 ? ink('gold', side === 'up' ? 2 : 1) : ink('body', (side === 'up' ? 3 : 1) + (z % 3 ? 0 : 1));
};
// A net of veins with holes in it, a firm front edge and a golden spot near the tip.
const LACE = [
  '.33333333333333.',
  '3222222222gg2223',
  '3.1.2..1.2gg.1.3',
  '32122122.2.22123',
  '.2.1..1.2.1..12.',
  '..2.21.21.2.12..',
  '....2222.2222...',
];
const lace = (s, high) => (u, v) => {
  const x = s > 0 ? u : 15 - u;
  const c = LACE[6 - v]?.[x];
  if (!c || c === '.') return null;
  return c === 'g' ? ink('gold', high ? 2 : 1, 9) : ink('vein', +c, 6);
};
const HEAD = fromRows(['e33e', 'E44E', 'e22e'], { e: ink('eye', 1), E: ink('eye', 2), 2: ink('body', 1), 3: ink('body', 3), 4: ink('body', 4) });
const head = (u, v, w, h, side) => (side === 'front' ? HEAD(u, v) : side === 'left' || side === 'right' ? ink('eye', v === 0 ? 2 : u ? 1 : 0) : ink(u === 0 || u === 3 ? 'eye' : 'body', side === 'up' ? (u === 0 || u === 3 ? 1 : 3) : 1));

/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
rig.bone('body', 'root', [0, 5, 0]).box([-2, 3, -2], [2, 7, 3], plain(2)).box([-1, 7, -2], [1, 8, 2], plain(3));
rig.bone('head', 'body', [0, 5, 3]).box([-2, 4, 3], [2, 7, 6], head);
rig.bone('tail_1', 'body', [0, 5, -2]).box([-1, 4, -8], [1, 6, -2], rings);
rig.bone('tail_2', 'tail_1', [0, 5, -8]).box([-1, 4, -15], [1, 6, -8], rings);
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const [a, b] = s > 0 ? [1, 17] : [-17, -1];
  rig.bone('fore_' + name, 'body', [s * 1, 7, 2], [0, s * -8, 0]).card(1, 7, [a, -4], [b, 3], lace(s, true));
  rig.bone('hind_' + name, 'body', [s * 1, 6.6, -1], [0, s * 16, 0]).card(1, 6.6, [a, -7], [b, 0], lace(s, false));
  const [c, d] = s > 0 ? [1, 2] : [-2, -1];
  rig.bone('feeler_' + name, 'head', [s * 1.5, 7, 5], [-34, s * 26, 0]).box([c, 6.5, 5], [d, 7.5, 10], (u, v) => ink('leg', 0)).box([c, 6.5, 10], [d, 7.5, 12], (u, v) => ink('gold', 1));
  for (const [i, z] of [2, 0].entries()) rig.bone(`leg_${name}${i}`, 'body', [s * 1.5, 3, z], [0, 0, s * 24]).box([c, 0, z], [d, 3, z + 1], (u, v) => ink('leg', v ? 0 : 1));
}

/* --------------------------------------------------------------- clips */

function posed({ fore = 0, hind = 0, bob = 0, droop = 0, fold = 0, look = 0, tuck = 0 }) {
  const turn = { root: [-droop * 6, 0, 0], tail_1: [-droop * 8, look * 5, 0], tail_2: [-droop * 12, look * 7, 0], head: [droop * 6, look * 20, 0] };
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    // At rest the wings lie over its back like a roof.
    turn['fore_' + name] = [0, s * fold * 76, s * (fore * 46 - fold * 24)];
    turn['hind_' + name] = [0, s * fold * 54, s * (hind * 46 - fold * 20)];
    turn['feeler_' + name] = [look * 6, s * 4 * look, 0];
    for (let i = 0; i < 2; i++) turn[`leg_${name}${i}`] = [tuck * 50, 0, 0];
  }
  return { turn, move: { root: [0, bob, 0] } };
}
const film = filmed(posed);
const CLIPS = {
  fly: film(0.4, true, (t) => ({ fore: 0.15 + wave(t, 0.4), hind: 0.15 + wave(t, 0.4, 0.3), bob: -0.8 * wave(t, 0.4), droop: 1, tuck: 1 })),
  idle: film(3, true, (t) => ({ fold: 1, look: 0.6 * wave(t, 3), fore: 0.03 * wave(t, 1.5), hind: 0.03 * wave(t, 1.5) })),
};
for (const place of places)
  save({ id: 'lacewing', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), code: new URL('src/models/', place), assets: new URL('assets/deepwild/', place), source: 'design/hidden-oasis/lacewing.mjs' });
spawnEgg('lacewing', ['#4a3823', '#9cc0a4', '#f3fff0', '#e2b95c']);
