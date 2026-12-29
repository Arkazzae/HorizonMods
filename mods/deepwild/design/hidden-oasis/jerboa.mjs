// The Jerboa: a mouse on two long legs. By day it sleeps, at night it hops about and buries seeds. Where the sand is wet,
// one of them comes up.
import { fromRows, ink, patch, put, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { during, filmed, wave } from './film.mjs';

const mod = new URL('../../mod/', import.meta.url);
const places = [mod, new URL('../../../../dist/hidden-oasis/', import.meta.url)];
const COMMON = { eye: '120d10 2e2430 ffffff', pink: 'b8705f dc9a86 f2bfae', tuft: '241a17 3b2c25', pale: 'cfb893 e9d9ba fbf3df' };
const SKINS = {
  default: { fur: '7d5730 9f7540 bf9356 d8b074 ebcb97 f8e3bd' },
  ash: { fur: '5b5148 766a5c 938672 aea18b c8bca6 e0d7c4' },
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps({ ...COMMON, ...skin })]));

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -2, left: 0, right: 0, front: 0, back: 0 };
const fur = (seed, step = 3) => (u, v, w, h, side) => ink('fur', step + SHADE[side] + patch(u, v, seed));
const trunk = (u, v, w, h, side) => {
  if (side === 'down') return ink('pale', 1);
  if (side === 'up') return ink('fur', 3 + (patch(u, v, 5) > 0 ? 1 : 0) - (u > 1 && u < 4 && v < 5 ? 1 : 0));
  if (side === 'front') return ink('pale', v < 2 ? 1 : 2);
  // White from the belly up, with a white patch over the hip.
  if (v > 3 || (side === 'back' && v > 2 && (u < 2 || u > 3))) return ink('pale', v > 4 ? 1 : 2);
  return ink('fur', 4 - (v > 1 ? 1 : 0) + patch(u, v, 6));
};
const front = fromRows(['344443', '344443', '444444', 'wwwwww', 'pwwwwp'], { 3: ink('fur', 3), 4: ink('fur', 4), p: ink('pale', 0), w: ink('pale', 2) });
// Big eyes on the sides of its head that wrap around to the front.
const SIDE = fromRows(['33344', '334KK', '334kk', '33wkk', 'pwwww'], { 3: ink('fur', 3), 4: ink('fur', 4), K: ink('eye', 1), k: ink('eye', 0), p: ink('pale', 0), w: ink('pale', 2) });
const face = (u, v) => (v > 0 && v < 4 && (u === 0 || u === 5) ? ink('eye', v === 1 ? 1 : 0) : front(u, v));
const head = { front: face, left: (u, v) => (u === 3 && v === 1 ? ink('eye', 2) : SIDE(u, v)), right: (u, v) => (u === 3 && v === 1 ? ink('eye', 2) : SIDE(u, v)), up: (u, v) => ink('fur', 4 - (v < 2 ? 1 : 0) + (patch(u, v, 9) < 0 ? -1 : 0)), down: () => ink('pale', 1), rest: fur(8, 2) };
const EAR = ['.44.', '3444', '3444', '3444', '3444', '3444', '.34.', '.33.'];
const INNER = ['.44.', '3pp4', '3Pp4', '3Pp4', '3Pp4', '3PP4', '.PP.', '.33.'];
const EARS = { 3: ink('fur', 2), 4: ink('fur', 4), p: ink('pink', 2), P: ink('pink', 1) };
const skinny = (ramp, step) => (u, v, w, h, side) => ink(ramp, step + (side === 'up' ? 1 : side === 'down' ? -1 : 0));

/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
rig.bone('body', 'root', [0, 6, -1]).box([-3, 3, -4], [3, 9, 3], trunk);
rig
  .bone('head', 'body', [0, 8, 2])
  .box([-3, 6, 2], [3, 11, 7], head)
  .box([-1, 6, 7], [1, 8, 9], { back: null, front: (u, v) => (v ? ink('pale', 1) : ink('pink', 1)), rest: (u, v, w, h, side) => ink(side === 'up' ? 'fur' : 'pale', side === 'up' ? 4 : 2) });
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(1, 5);
  const flip = (rows) => fromRows(s > 0 ? rows : rows.map((r) => [...r].reverse().join('')), EARS);
  rig.bone('ear_' + name, 'head', [s * 2, 11, 4], [-10, s * 14, s * -14]).card(2, 4, [a, 11], [b, 19], flip(INNER), flip(EAR));
  const [c, d] = span(3, 8);
  rig.bone('whisker_' + name, 'head', [s * 1, 7, 7], [0, s * 24, 0]).card(2, 7, [c - s * 2, 6], [d - s * 2, 9], (u, v) => ((s > 0 ? u : 4 - u) % 2 === (v === 1 ? 0 : 1) && v !== 1 ? ink('pale', 0) : v === 1 ? ink('pale', 1) : null));
  const [e, f] = span(1, 2);
  rig.bone('paw_' + name, 'body', [s * 1.5, 5, 3], [24, 0, 0]).box([e, 3, 3], [f, 5, 4], skinny('pale', 1));
  const [g, i] = span(2, 4);
  rig.bone('thigh_' + name, 'root', [s * 3, 6, -2]).box([g, 3, -4], [i, 7, 0], fur(20, 3));
  rig.bone('shin_' + name, 'thigh_' + name, [s * 3, 3.5, -3], [0, 0, 0]).box([g, 1, -4], [i, 4, -3], skinny('pale', 1));
  rig.bone('foot_' + name, 'shin_' + name, [s * 3, 0.5, -3.5]).box([g, 0, -4], [i, 1, 3], (u, v, w, h, side) => ink('pale', side === 'up' ? (v > 4 ? 1 : 2) : 0));
}
rig.bone('tail_1', 'body', [0, 5, -4], [8, 0, 0]).box([-0.5, 4.5, -11], [0.5, 5.5, -4], skinny('fur', 2));
rig.bone('tail_2', 'tail_1', [0, 5, -11], [22, 0, 0]).box([-0.5, 4.5, -17], [0.5, 5.5, -11], skinny('fur', 2));
rig.bone('tuft', 'tail_2', [0, 5, -17], [18, 0, 0]).box([-1, 4, -21], [1, 6, -17], (u, v, w, h, side) => (side === 'back' ? ink('pale', 2) : side === 'front' ? ink('tuft', 1) : ink((side === 'up' || side === 'down' ? v : u) < 2 ? 'pale' : 'tuft', 2)));

/* --------------------------------------------------------------- clips */

function posed({ hop = 0, push = 0, tuck = 0, lean = 0, ears = 0, twitch = 0, look = 0, nod = 0, sway = 0, paws = 0, curl = 0, sink = 0 }) {
  const turn = {
    root: [0, 0, 0],
    body: [lean - 14 + curl * 20, 0, 0],
    head: [nod - lean * 0.6 + 14 + curl * 30, look * 34, 0],
    tail_1: [-12 * tuck + 16 * push + sway * 5 - lean, sway * 10 + curl * 60, 0],
    tail_2: [-16 * tuck + 26 * push, sway * 14 + curl * 80, 0],
    tuft: [10 * push, curl * 40, 0],
  };
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    turn['ear_' + name] = [-ears * 34 - curl * 70, s * twitch * (s > 0 ? 18 : 0), s * -ears * 6];
    turn['paw_' + name] = [paws * 46 * (s > 0 ? 1 : -1) + 10, 0, 0];
    turn['thigh_' + name] = [push * 50 - tuck * 34, 0, 0];
    turn['shin_' + name] = [push * 6 + tuck * 20, 0, 0];
    turn['foot_' + name] = [push * 34 + tuck * 24, 0, 0];
  }
  return { turn, move: { root: [0, hop - sink, 0], body: [0, -curl * 1.8, 0] } };
}
const film = filmed(posed);
const CLIPS = {
  idle: film(4, true, (t) => ({ ears: 0.12 * wave(t, 2), twitch: during(t, 1, 1.4, 0.1) - during(t, 2.8, 3.1, 0.1), look: during(t, 0.5, 1.7) - during(t, 2.3, 3.6), nod: 2 * wave(t, 0.5), sway: 0.5 * wave(t, 4), paws: 0.2 * wave(t, 0.5) })),
  // Down for a moment, a long jump, and the tail keeps the balance.
  walk: film(0.6, true, (t) => {
    const air = Math.max(0, t - 0.12) / 0.48;
    return { hop: Math.sin(air * Math.PI) * 11, push: during(t, 0.06, 0.34, 0.1), tuck: during(t, 0.3, 0.6, 0.12) * 0.9, lean: 16 * during(t, 0, 0.3, 0.12) - 8 * during(t, 0.36, 0.6, 0.12), ears: during(t, 0.08, 0.45, 0.12), sink: during(t, 0, 0.14, 0.06) };
  }),
  dig: film(1.2, true, (t) => ({ lean: 40, paws: wave(t, 0.2), nod: 6 * wave(t, 0.4), ears: 0.3, look: 0.3 * wave(t, 1.2), sway: wave(t, 0.6) })),
  sleep: film(3, true, (t) => ({ curl: 1, sink: 1.6 - 0.15 * wave(t, 3), nod: 2 * wave(t, 3) })),
};
for (const place of places)
  save({ id: 'jerboa', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), code: new URL('src/models/', place), assets: new URL('assets/deepwild/', place), source: 'design/hidden-oasis/jerboa.mjs' });
spawnEgg('jerboa', ['#7d5730', '#d8b074', '#f8e3bd', '#3b2c25']);

const some = (name, min, max) => ({ type: 'minecraft:item', name: 'minecraft:' + name, modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }] });
const pools = [[some('wheat_seeds', 0, 2)]].map((entries) => ({ rolls: 1, entries }));
put(mod, 'data/deepwild/loot_table/entities/jerboa.json', JSON.stringify({ type: 'minecraft:entity', pools }, null, 2) + '\n');
