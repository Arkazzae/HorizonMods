// The Sandgrouse: a desert bird that carries water to its chicks in the feathers of its belly, as the real one does. It
// drips on the way, so the wet spots in a dry canyon lead to the oasis.
import { fromRows, ink, patch, put, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { during, filmed, show, wave } from './film.mjs';

const mod = new URL('../../mod/', import.meta.url);
const places = [mod, new URL('../../../../dist/hidden-oasis/', import.meta.url)];
const COMMON = { eye: '17120f 3a2d24 ffffff', beak: '4f5560 757d8a 9aa3ae', leg: 'b79b73 d8c39a efe1bf', slate: '414a5c 58647b 76839b 9caabd' };
const SKINS = {
  default: { sand: '7a5a35 9b7846 b9955c d3b27a e6cd9c f4e4c0', face: 'b35a1e d67f2e eba24a f7c877', belly: '1f1712 33261d 4b392b', band: '6d2f18 8f4322', mark: '5e4228 7a5a35' },
  hen: { sand: '7a6243 9a8058 b89d71 d0b98d e2d0a9 f1e6c8', face: 'b99a62 d0b47c e2cc98 f0e0b8', belly: '3d2f22 57452f 6f5a40', band: '5e4a30 7a6243', mark: '4e3b27 66502f' },
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps({ ...COMMON, ...skin })]));

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -2, left: 0, right: 0, front: 0, back: -1 };
const feathers = (seed, step = 3) => (u, v, w, h, side) => ink('sand', step + SHADE[side] + patch(u, v, seed));
// The back is barred: dark crescents with a light edge below them.
const back = (u, v, w, h, side) => {
  if (side === 'up') return (v + (u % 2)) % 3 === 0 && u > 0 && u < w - 1 ? ink('mark', 1) : ink('sand', 4 - ((v + (u % 2)) % 3 === 1 ? 0 : 1));
  if (side === 'down') return ink('belly', 0);
  // The sides go from sand to a dark band and the black belly that holds the water.
  if (v === h - 1) return ink('belly', 1);
  if (v === h - 2) return ink('band', side === 'front' ? 1 : u % 3 ? 1 : 0);
  return ink('sand', 4 - v + (side === 'back' ? -1 : 0) + (patch(u, v, 7) > 0 ? 1 : 0));
};
const CHEEK = fromRows(['ggGG', 'offf', 'oofo', 'oook'], { g: ink('slate', 1), G: ink('slate', 2), o: ink('face', 2), f: ink('face', 3), k: ink('belly', 1) });
const cheek = (u, v) => (u === 2 && v === 1 ? ink('eye', 0) : CHEEK(u, v));
const head = (u, v, w, h, side) => {
  if (side === 'left' || side === 'right') return cheek(u, v);
  if (side === 'up') return ink('slate', v < 2 ? 1 : 2);
  if (side === 'front') return v === 0 ? ink('slate', 2) : v === 3 ? ink('belly', 1) : ink('face', u === 0 || u === 3 ? 1 : 2);
  return side === 'back' ? ink(v < 2 ? 'slate' : 'face', 1) : ink('belly', 1);
};
// A folded wing: cream spots, a chestnut bar and grey flight feathers towards the tail.
const WING = fromRows(['334443344', '213433434', '111233343', '.11112333'], { 1: ink('slate', 0), 2: ink('band', 1), 3: ink('sand', 3), 4: ink('sand', 5) });
const wing = (u, v, w, h, side) => (side === 'up' ? ink('sand', 4) : side === 'left' || side === 'right' ? WING(u, v) : ink(side === 'front' ? 'sand' : 'slate', side === 'front' ? 4 : 1));
const spread = (tip) => (u, v, w, h, side, [x]) => {
  const far = Math.abs(x) - 3;
  if (side === 'left' || side === 'right' || side === 'front' || side === 'back') return ink(tip ? 'slate' : 'sand', tip ? 1 : 3);
  if (v < (tip ? 3 : 2)) return ink('slate', (Math.floor(far) % 2 ? 1 : 2) - (side === 'down' ? 1 : 0));
  if (v === (tip ? 3 : 2)) return ink(tip ? 'slate' : 'band', tip ? 3 : 1);
  return ink('sand', (side === 'down' ? 4 : 3) + ((Math.floor(far) + v) % 3 === 0 ? 1 : 0));
};
const tail = (u, v, w, h, side) => (side === 'up' || side === 'down' ? ink((v + u) % 2 ? 'mark' : 'sand', v === 0 ? 5 : 1 + (side === 'up' ? 1 : 0)) : ink('sand', 2));

/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(1, 3);
  rig
    .bone('leg_' + name, 'root', [s * 2, 3, 0])
    .box([a, 1, -1], [b, 3, 1], (u, v) => ink('leg', v ? 1 : 2))
    .box([a, 0, 0], [b, 1, 3], (u, v, w, h, side) => (side === 'up' && v === h - 1 && u === 0 ? ink('leg', 2) : ink('leg', side === 'up' ? 1 : 0)));
}
rig
  .bone('body', 'root', [0, 4, 0])
  .box([-3, 3, -5], [3, 8, 4], back)
  .box([-2, 8, -4], [2, 9, 3], { down: null, rest: feathers(3, 3) })
  .box([-2, 2, -3], [2, 3, 3], { up: null, rest: (u, v, w, h, side) => ink('belly', side === 'down' ? 0 : 2) })
  .box([-2, 4, 4], [2, 8, 5], { back: null, rest: (u, v, w, h, side) => (v === 3 && side === 'front' ? ink('band', 1) : ink('sand', side === 'up' ? 5 : 5 - (v > 1 ? 1 : 0))) });
rig
  .bone('head', 'body', [0, 8, 3])
  .box([-1.5, 7, 2.5], [1.5, 10, 5.5], (u, v, w, h, side) => ink('face', side === 'front' ? 2 : 1))
  .box([-2, 9, 3], [2, 13, 7], head)
  .box([-1, 10, 7], [1, 11, 8], (u, v, w, h, side) => ink('beak', side === 'up' ? 2 : side === 'down' ? 0 : 1));
rig
  .bone('tail', 'body', [0, 7, -5], [8, 0, 0])
  .box([-2, 6, -9], [2, 7, -5], tail)
  .card(1, 6.6, [-1, -16], [1, -9], (u, v) => (v < 2 && u ? null : ink('mark', v < 3 ? 0 : 1)));
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(3, 4);
  rig.bone('wing_' + name, 'body', [s * 3, 8, 2], [0, 0, 0]).box([a, 4, -6], [b, 8, 3], wing);
  const [c, d] = span(3, 11);
  const [e, f] = span(11, 18);
  rig.bone('span_' + name, 'body', [s * 3, 7.5, 0]).box([c, 7, -4], [d, 8, 3], spread(false));
  rig.bone('tip_' + name, 'span_' + name, [s * 11, 7.5, 0]).box([e, 7, -4], [f, 8, 1], spread(true));
}

/* --------------------------------------------------------------- clips */

/** `flap` is null on the ground, and in the air how high the wings are, -1 to 1. */
function posed({ step = 0, bow = 0, look = 0, nod = 0, sit = 0, fluff = 0, flap = null, late = 0, tail = 0, lift = 0, lean = 0 }) {
  const air = flap !== null;
  const turn = { root: [lean, 0, 0], body: [bow * 38 - sit * 4, 0, fluff * 5], head: [bow * 34 + nod - lean, look * 40, 0], tail: [tail - bow * 10, 0, 0], leg_l: [air ? 70 : step * 36, 0, 0], leg_r: [air ? 70 : step * -36, 0, 0] };
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    turn['wing_' + name] = [0, 0, s * fluff * 26];
    turn['span_' + name] = [0, 0, s * (flap ?? 0) * 52];
    turn['tip_' + name] = [0, 0, s * late * 34];
  }
  const size = { body: [1 + sit * 0.06, 1, 1] };
  for (const name of ['l', 'r']) (size['wing_' + name] = show(!air)), (size['span_' + name] = show(air));
  return { turn, size, move: { root: [0, lift - sit * 2.6, 0], body: [0, Math.abs(step) * 0.4, 0], leg_l: [0, sit * 2, 0], leg_r: [0, sit * 2, 0], head: [0, 0, nod / 14] } };
}
const film = filmed(posed);
const CLIPS = {
  idle: film(4, true, (t) => ({ look: during(t, 0.6, 1.6) - during(t, 2.2, 3.4), nod: 4 * wave(t, 2), tail: 3 * wave(t, 2) })),
  // The head stays where it is for a moment and then catches up, like a pigeon's.
  walk: film(0.6, true, (t) => ({ step: wave(t, 0.6), nod: 12 * wave(t, 0.3, 0.2) })),
  drink: film(3, true, (t) => ({ bow: during(t, 0.2, 1.7, 0.35), nod: -34 * during(t, 1.9, 2.8, 0.3) + 5 * wave(t, 0.25) * during(t, 0.6, 1.5, 0.1), tail: 10 * during(t, 0.2, 1.7, 0.35) })),
  // It sits down in the water and rocks, until its belly is full.
  soak: film(1.6, true, (t) => ({ sit: 1, fluff: wave(t, 0.4), nod: 6 * wave(t, 0.8), look: 0.4 * wave(t, 1.6), tail: 8 * wave(t, 0.4) })),
  fly: film(0.4, true, (t) => ({ flap: 0.1 + wave(t, 0.4), late: wave(t, 0.4, 0.16), lift: 1.2 * wave(t, 0.4, 0.5), lean: 4, tail: 4 * wave(t, 0.4) })),
  glide: film(1.2, true, (t) => ({ flap: 0.22 + 0.06 * wave(t, 1.2), late: 0.2, lean: 6 })),
};
for (const place of places)
  save({ id: 'sandgrouse', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), code: new URL('src/models/', place), assets: new URL('assets/deepwild/', place), source: 'design/hidden-oasis/sandgrouse.mjs' });
spawnEgg('sandgrouse', ['#6d4a26', '#d3b27a', '#f4e4c0', '#d67f2e']);

const some = (name, min, max) => ({ type: 'minecraft:item', name: 'minecraft:' + name, modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }] });
const pools = [[some('feather', 1, 2)]].map((entries) => ({ rolls: 1, entries }));
put(mod, 'data/deepwild/loot_table/entities/sandgrouse.json', JSON.stringify({ type: 'minecraft:entity', pools }, null, 2) + '\n');
