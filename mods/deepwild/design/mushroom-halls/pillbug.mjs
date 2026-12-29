// The Pill Bug: a woodlouse as big as a pig that lives on mold. It grazes a clean path through it, and rolls up when it
// is pushed. The pale dots and the orange edge are those of a real one, Armadillidium klugii.
import { Rig, clamp, clip, fromRows, hash, ink, patch, put, ramps, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';

// The mod, and the files for the preview.
const places = ['../../mod/', '../../../../dist/mushroom-halls/'].map((path) => new URL(path, import.meta.url));
const COMMON = { eye: '100e16 2a2636 ffffff', leg: '8a6a52 b28e6c d6b48c' };
const SKINS = {
  default: { shell: '1f1e2b 2e2d40 40405a 565778 73759a 989bbd', rim: 'a3491c d06a28 f0964a', dot: 'd8c68f f3e8bf', face: '3a3850 53516f 73719a' },
  chalk: { shell: '6d6675 8a8391 a9a3ad c6c1c6 dedad9 f3f0ea', rim: '8f7f74 b3a294 d5c6b5', dot: '6d6675 8a8391', face: '8a8391 a9a3ad c6c1c6' },
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps({ ...COMMON, ...skin })]));

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -3, left: 0, right: 0, front: -1, back: -1 };
/** A plate of armour. `dots` are places on its back, and its rear edge catches the light. */
const plate = (dots, seed) => (u, v, w, h, side) => {
  if (side === 'down') return ink('shell', 0);
  if (side === 'up') {
    if (dots.some(([x, y]) => (x === u || w - 1 - x === u) && y === v)) return ink('dot', 1);
    return ink('shell', (v === 0 ? 4 : v === h - 1 ? 1 : 3) + (Math.abs(u - (w - 1) / 2) < 1 && v ? 1 : 0) + (patch(u, v, seed) < 0 ? -1 : 0));
  }
  if (side === 'left' || side === 'right') {
    const edge = side === 'left' ? w - 1 - u : u;
    return v === h - 1 ? ink('rim', 1 + (edge < 2 ? 1 : 0)) : ink('shell', 2 + (v === 0 ? 1 : 0) + (edge === 0 ? 1 : 0) - (edge === w - 1 ? 1 : 0));
  }
  return ink('shell', 1 + (v === 0 ? 1 : 0));
};
const FACE = fromRows(['12222221', '1ek22ke1', '1kk22kk1', '.111111.'], { 1: ink('face', 1), 2: ink('face', 2), k: ink('eye', 0), e: ink('eye', 2) });
const head = (u, v, w, h, side) => (side === 'front' ? FACE(u, v) ?? ink('face', 0) : ink('face', side === 'up' ? 2 : side === 'down' ? 0 : 1));
// Rolled up it is a ball of plates that meet in the middle of its sides, where a little of the orange edge shows.
const band = (u, v, w, h, side, [x, y, z]) => {
  const part = (((Math.atan2(y - 7, z) / Math.PI + 1) / 2) * 8) % 1;
  if (side === 'left' || side === 'right') {
    const far = Math.hypot(y - 7, z);
    if (far < 1.5) return ink('leg', 0);
    if (far < 2.9) return ink('rim', part < 0.35 ? 0 : hash(u, v, 71) > 0.6 ? 2 : 1);
    return ink('shell', part < 0.25 ? 0 : (part > 0.75 ? 4 : 3) - (far > 4.6 ? 1 : 0));
  }
  if (part < 0.25) return ink('shell', 0);
  if (part > 0.45 && part < 0.75 && Math.abs(Math.abs(x) - 2.5) < 0.6) return ink('dot', 1);
  return ink('shell', (part > 0.7 ? 4 : 3) + (Math.abs(x) < 1 ? 1 : 0) - (Math.abs(x) > 4.4 ? 1 : 0));
};

/* --------------------------------------------------------------- bones */

const PLATES = [
  // name, back edge, front edge, half width, height, dots
  ['plate_1', 3, 7, 5, 8, [[2, 1]]],
  ['plate_2', -1, 4, 6, 9, [[3, 2], [1, 2]]],
  ['plate_3', -5, 0, 6, 9, [[3, 2], [1, 2]]],
  ['plate_4', -9, -4, 5, 8, [[2, 2]]],
];
function pillbug() {
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  rig.bone('body', 'root', [0, 4, 0]);
  rig.bone('belly', 'body', [0, 3, 0]).box([-4, 2, -8], [4, 4, 6], (u, v, w, h, side) => ink('leg', side === 'down' ? 0 : 1));
  PLATES.forEach(([name, back, front, half, tall, dots], i) => {
    rig
      .bone(name, 'body', [0, 4, (back + front) / 2])
      .box([-half, 5, back], [half, tall, front], plate(dots, 40 + i))
      .box([-half - 1, 3, back], [-half + 1, 7, front], plate([], 50 + i))
      .box([half - 1, 3, back], [half + 1, 7, front], plate([], 60 + i));
  });
  rig
    .bone('tail', 'body', [0, 5, -8])
    .box([-3, 4, -11], [3, 7, -8], plate([[1, 1]], 70))
    .box([1, 3, -13], [2, 4, -10], (u, v) => ink('rim', 1))
    .box([-2, 3, -13], [-1, 4, -10], (u, v) => ink('rim', 1));
  rig
    .bone('head', 'body', [0, 5, 6])
    .box([-4, 3, 6], [4, 7, 9], head)
    .box([-3, 7, 6], [3, 8, 8], { down: null, rest: (u, v, w, h, side) => ink('shell', side === 'up' ? 4 : 2) });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [a, b] = span(2, 3);
    rig.bone('feeler_' + name, 'head', [s * 2.5, 6, 9], [-28, s * 24, 0]).box([a, 5.5, 9], [b, 6.5, 13], (u, v, w, h, side) => ink('leg', side === 'up' ? 2 : 1));
    rig.bone('tip_' + name, 'feeler_' + name, [s * 2.5, 6, 13], [52, s * 10, 0]).box([a, 5.5, 13], [b, 6.5, 16], (u, v, w, h, side) => ink('leg', side === 'front' ? 2 : 1));
    const [c, d] = span(1, 2);
    rig.bone('jaw_' + name, 'head', [s * 1.5, 3.5, 8.5]).box([c, 2, 8], [d, 4, 9.5], (u, v) => ink('leg', v ? 2 : 1));
    for (const [i, z] of [5, 1.5, -2, -5.5].entries()) {
      const [e, f] = span(4, 5);
      rig.bone(`leg_${name}${i}`, 'body', [s * 4, 3, z], [0, 0, s * 22]).box([e, 0, z - 0.5], [f, 3, z + 0.5], (u, v) => ink('leg', 2 - Math.min(2, v)));
    }
  }
  // The ball takes the place of everything else.
  rig
    .bone('ball', 'root', [0, 7, 0])
    .box([-5, 1, -4], [5, 13, 4], band)
    .box([-5, 3, -6], [5, 11, 6], band)
    .box([-4, 2, -5], [4, 12, 5], band)
    .box([-6, 4, -3], [6, 10, 3], band);
  return rig;
}

/* --------------------------------------------------------------- clips */

const STEP = 0.05;
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
const over = (t, from, to) => smooth((t - from) / (to - from));
/** `creep` is where the wave of its legs stands, `curl` 0 to 1 how far it is rolled up, and `spin` turns the ball. */
function posed({ creep = null, curl = 0, spin = 0, bow = 0, chew = 0, look = 0, feel = 0, breath = 0, hop = 0, squash = 0 }) {
  const w = (late) => (creep === null ? 0 : wave(creep, 1, late));
  const ball = curl > 0.62;
  const show = (on) => (on ? [1, 1, 1] : [0, 0, 0]);
  const turn = { ball: [spin, 0, 0], head: [bow * 22 + chew * 5 + curl * 60, look * 14, 0], body: [bow * 5, 0, 0], tail: [-curl * 70 - w(0.6) * 2, 0, 0] };
  const move = { root: [0, hop, 0], body: [0, breath * 0.25 - curl * 0.5, 0] };
  PLATES.forEach(([name], i) => {
    turn[name] = [curl * [55, 18, -18, -55][i] + w(i * 0.14) * 2.4, 0, 0];
    move[name] = [0, Math.max(0, w(0.1 + i * 0.14)) * 0.5 - curl * [1.5, 0, 0, 1.5][i], -curl * [2.5, 0.6, -0.6, -2.5][i]];
  });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    turn['feeler_' + name] = [feel * 10 * s + w(0.2 + (s > 0 ? 0 : 0.5)) * 8 - curl * 40, look * 10, 0];
    turn['tip_' + name] = [wave(feel, 4) * 8 + w(0.4) * 6, 0, 0];
    turn['jaw_' + name] = [chew * 14, 0, s * chew * -16];
    for (let i = 0; i < 4; i++) turn[`leg_${name}${i}`] = [w(i * 0.25 + (s > 0 ? 0 : 0.5)) * 34, 0, 0];
  }
  return { turn, move, size: { body: show(!ball), ball: ball ? [1 + squash * 0.12, 1 - squash * 0.14, 1 + squash * 0.12] : [0, 0, 0] } };
}
const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
const CLIPS = {
  idle: film(4, true, (t) => ({ breath: wave(t, 2), feel: wave(t, 2), look: 0.9 * (over(t, 0.8, 1.2) - over(t, 1.7, 2)) - 0.9 * (over(t, 2.4, 2.8) - over(t, 3.3, 3.7)) })),
  walk: film(0.9, true, (t) => ({ creep: t / 0.9, feel: wave(t, 0.9) })),
  graze: film(1.2, true, (t) => ({ bow: 1, chew: 0.5 + 0.5 * wave(t, 0.3), look: wave(t, 1.2) * 0.7, feel: wave(t, 0.6), breath: wave(t, 1.2) })),
  curl: film(0.7, false, (t) => ({ curl: over(t, 0, 0.32), hop: 1.5 * (over(t, 0.12, 0.22) - over(t, 0.24, 0.34)), squash: over(t, 0.3, 0.36) - over(t, 0.36, 0.55) })),
  roll: film(0.8, true, (t) => ({ curl: 1, spin: (t / 0.8) * 360 })),
  uncurl: film(1.4, false, (t) => ({ curl: 1 - over(t, 0.7, 1.1), spin: 8 * wave(t, 0.35) * (over(t, 0, 0.1) - over(t, 0.5, 0.7)), look: over(t, 1, 1.15) - over(t, 1.2, 1.4), feel: wave(t, 0.7) })),
};
const rig = pillbug();
for (const place of places)
  save({
    id: 'pill_bug',
    rig,
    skins,
    clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])),
    code: new URL('src/models/', place),
    assets: new URL('assets/deepwild/', place),
    source: 'design/mushroom-halls/pillbug.mjs',
  });
spawnEgg('pill_bug', ['#15141f', '#2e2d40', '#565778', '#f0964a']);

const some = (name, min, max) => ({ type: 'minecraft:item', name: 'minecraft:' + name, modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }] });
const loot = { type: 'minecraft:entity', pools: [{ rolls: 1, entries: [some('bone_meal', 1, 3)] }] };
put(places[0], 'data/deepwild/loot_table/entities/pill_bug.json', JSON.stringify(loot, null, 2) + '\n');
