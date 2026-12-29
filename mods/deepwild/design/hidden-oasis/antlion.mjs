// The Antlion: the only thing in the oasis that hunts. It digs a funnel in dry sand and waits at the bottom with nothing
// but its jaws showing. The sand does the rest.
import { clamp, hash, ink, patch, put, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { during, filmed, over, wave } from './film.mjs';

const mod = new URL('../../mod/', import.meta.url);
const places = [mod, new URL('../../../../dist/hidden-oasis/', import.meta.url)];
const COMMON = { eye: '0d0a0c 2c222c e9dcc0', jaw: '1d0f0a 3d1d10 6b3216 9c5322 cd8538', bristle: '4a3624 6d5236 94754f' };
const SKINS = {
  default: { hide: '5a4329 7a5d3a 9a7a50 b89868 d1b685 e6d2a6', spot: '3a2a1c 52391f', flesh: '8a4a3a b06a52' },
  red: { hide: '5c2c14 7f3d1a a35322 bf6a2e d68844 e9ab6c', spot: '35170c 4d2410', flesh: '7c3a2c a35444' },
};
const skins = Object.fromEntries(Object.entries(SKINS).map(([name, skin]) => [name, ramps({ ...COMMON, ...skin })]));

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -3, left: -1, right: -1, front: 0, back: -1 };
/** A fold of its fat body: two rows of dark spots on the back, and a crease behind. */
const fold = (seed) => (u, v, w, h, side) => {
  const near = Math.min(u, w - 1 - u);
  if (side === 'up') {
    if (v === h - 1) return ink('hide', 1);
    if ((near === 3 || near === 4) && v > 1 && v < 4) return ink('spot', near === 3 ? 1 : 0);
    if (near === (w >> 1) - 1 && v > 0) return ink('hide', 2);
    return ink('hide', (v === 0 ? 5 : 4) + (patch(u, v, seed) < 0 ? -1 : 0) - (near === 0 ? 1 : 0));
  }
  if (side === 'left' || side === 'right') return v > 1 && v < 4 && (u === 2 || u === 3) ? ink('spot', 1) : ink('hide', 3 - (v > h - 3 ? 1 : 0) - (v === h - 1 ? 1 : 0) + patch(u, v, seed));
  return ink('hide', 3 + SHADE[side] - (v > h - 3 ? 1 : 0) + patch(u, v, seed));
};
const bristles = (seed) => (u, v) => (hash(u, 0, seed) > 0.45 && v < 1 + hash(u, 1, seed) * 3 ? ink('bristle', 2 - v + (hash(u, 2, seed) > 0.6 ? 0 : -1)) : null);
// The head is a flat shield with a dark mark like an arrow, and seven little eyes in each front corner.
const shield = (u, v, w, h, side) => {
  const near = Math.min(u, w - 1 - u);
  if (side === 'up') {
    if (v > h - 3 && near < 2) return ink('eye', (u + v) % 2 ? 0 : v === h - 1 ? 2 : 1);
    if (near === (w >> 1) - 1 - Math.min(3, v >> 1) || (near > 3 && v < 2)) return ink('spot', 1);
    return ink('hide', 4 + (v === h - 1 ? 1 : 0) + (patch(u, v, 21) < 0 ? -1 : 0));
  }
  if (side === 'front') return near < 2 && v < 2 ? ink('eye', (u + v) % 2 ? 1 : 0) : v > 1 && near > 1 ? ink('flesh', v === 2 ? 0 : 1) : ink('hide', 3);
  if (side === 'down') return ink('hide', 1);
  return (side === 'left' || side === 'right') && u > w - 3 && v < 2 ? ink('eye', (u + v) % 2) : ink('hide', 3 - (v === h - 1 ? 1 : 0) + patch(u, v, 22));
};
/** Jaws go from chestnut at the root to nearly black at the tip, with light on the upper edge. */
const horn = (from, to) => (u, v, w, h, side, [, , z]) => {
  const far = clamp((z - from) / (to - from));
  return ink('jaw', Math.round(3.4 - far * 3) + (side === 'up' ? 1 : side === 'down' ? -1 : 0));
};
const tooth = (u, v, w, h, side) => ink('jaw', side === 'up' ? 3 : 1);
const limb = (u, v, w, h, side) => ink('hide', (side === 'up' ? 4 : 2) - (v === h - 1 && side !== 'up' ? 1 : 0));

/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
rig.bone('body', 'root', [0, 4, 0]);
const FOLDS = [
  // name, back edge, front edge, half width, bottom, top
  ['fold_1', -4, 1, 6, 1, 8],
  ['fold_2', -10, -4, 8, 0, 10],
  ['fold_3', -16, -10, 7, 0, 9],
  ['fold_4', -20, -16, 5, 1, 7],
];
FOLDS.reduce((parent, [name, back, front, half, low, high], i) => {
  rig
    .bone(name, parent, [0, 4, front])
    .box([-half, low, back], [half, high, front], fold(30 + i))
    .card(1, 4, [half, back], [half + 3, front], (u, v) => bristles(40 + i)(v, u), (u, v) => bristles(40 + i)(v, u))
    .card(1, 4, [-half - 3, back], [-half, front], (u, v) => bristles(50 + i)(v, 2 - u), (u, v) => bristles(50 + i)(v, 2 - u));
  return name;
}, 'body');
rig.bone('rump', 'fold_4', [0, 4, -20]).box([-2, 2, -22], [2, 5, -20], fold(39));
rig.bone('chest', 'body', [0, 4, 1]).box([-4, 1, 1], [4, 6, 5], fold(35));
rig.bone('neck', 'chest', [0, 4, 5]).box([-2, 2, 4], [2, 5, 7], limb);
rig.bone('head', 'neck', [0, 4, 6]).box([-5, 2, 6], [5, 6, 13], shield);
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const [a, b] = span(2, 5);
  const [c, d] = span(3, 5);
  const [e, f] = span(2, 3);
  // Sickles: out, forward, and in again at the tip.
  rig
    .bone('jaw_' + name, 'head', [s * 3.5, 3.5, 12], [0, s * 30, 0])
    .box([a, 2, 12], [b, 5, 16], horn(12, 32))
    .box([c, 2.5, 16], [d, 4.5, 21], horn(12, 32))
    .box([e, 3, 17], [f, 4, 18], tooth)
    .box(...[span(1, 3)].flatMap(([g, i]) => [[g, 3, 19], [i, 4, 20]]), tooth);
  rig
    .bone('sickle_' + name, 'jaw_' + name, [s * 4, 3.5, 20.5], [0, s * -38, 0])
    .box([c, 2.5, 20], [d, 4.5, 25], horn(12, 32))
    .box(...[span(1, 3)].flatMap(([g, i]) => [[g, 3, 22], [i, 4, 23]]), tooth);
  rig.bone('point_' + name, 'sickle_' + name, [s * 4, 3.5, 25], [0, s * -34, 0]).box([span(3, 4)[0], 3, 24], [span(3, 4)[1], 4, 30], horn(12, 32));
  rig.bone('feeler_' + name, 'head', [s * 4, 6, 12], [-30, s * 30, 0]).box([c, 5.5, 12], [d, 6.5, 13], limb).card(1, 6, [span(3, 5)[0], 13], [span(3, 5)[1], 17], (u, v) => (u === (s > 0 ? 0 : 1) ? ink('bristle', 1 + (v > 2 ? 1 : 0)) : null));
  for (const [i, z] of [3, -1, -6].entries()) {
    const half = [4, 6, 8][i];
    const [g, h] = span(half - 1, half + 5);
    rig.bone(`leg_${name}${i}`, i ? 'body' : 'chest', [s * (half - 1), 3, z], [0, s * [-34, -4, 30][i], s * 16]).box([g, 2, z - 1], [h, 4, z + 1], limb);
    const [m, n] = span(half + 4, half + 5);
    rig.bone(`claw_${name}${i}`, `leg_${name}${i}`, [s * (half + 4.5), 3, z], [0, 0, s * -24]).box([m, -2, z - 0.5], [n, 3, z + 0.5], (u, v) => ink('jaw', v > 3 ? 0 : 2));
  }
}

/* --------------------------------------------------------------- clips */

/** `gape` opens the jaws, 0 shut to 1 wide, `under` is how deep it sits in the sand and `rear` lifts its front. */
function posed({ gape = 0.4, under = 0, rear = 0, toss = 0, look = 0, creep = null, breath = 0, shake = 0 }) {
  const w = (late) => (creep === null ? 0 : wave(creep, 1, late));
  const turn = { root: [-rear * 34, 0, 0], head: [-toss * 40 - rear * 4, look * 18, shake * 6], neck: [-toss * 12, look * 8, 0], chest: [0, look * 5, 0] };
  const size = {};
  FOLDS.forEach(([name], i) => {
    turn[name] = [rear * [4, 6, 6, 6][i], w(0.15 * i) * 3 - look * 3, 0];
    size[name] = [1 + breath * 0.02 + Math.max(0, w(0.2 * i)) * 0.03, 1 + breath * 0.03, 1];
  });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    turn['jaw_' + name] = [0, s * (gape * 34 - 26), 0];
    turn['sickle_' + name] = [0, s * gape * 6, 0];
    turn['feeler_' + name] = [wave(breath, 4) * 8, s * look * 10, 0];
    for (let i = 0; i < 3; i++) turn[`leg_${name}${i}`] = [0, w(i * 0.33 + (s > 0 ? 0 : 0.5)) * 24 * s, Math.max(0, w(i * 0.33 + 0.25 + (s > 0 ? 0 : 0.5))) * 18 * s];
  }
  return { turn, size, move: { root: [0, -under, 0] } };
}
const film = filmed(posed);
const CLIPS = {
  idle: film(4, true, (t) => ({ gape: 0.45 + 0.1 * wave(t, 2) + 0.4 * during(t, 2.6, 3.1, 0.12), look: during(t, 0.4, 1.6) - during(t, 1.9, 2.5), breath: wave(t, 2) })),
  walk: film(1, true, (t) => ({ creep: t, gape: 0.4 + 0.08 * wave(t, 0.5) })),
  // In the funnel: only its head comes out of the sand, tipped up at whatever is sliding down.
  lurk: film(3, true, (t) => ({ under: 3, rear: 1, gape: 0.72 + 0.06 * wave(t, 1.5), breath: wave(t, 1.5) })),
  toss: film(1, true, (t) => ({ under: 3, rear: 1, gape: 0.6, toss: during(t, 0.35, 0.65, 0.12) - 0.35 * during(t, 0.05, 0.4, 0.15), shake: wave(t, 0.5) * during(t, 0.3, 0.9) })),
  bite: film(1.2, false, (t) => ({ under: 3 - 5 * during(t, 0.15, 1, 0.16), rear: 1 + 0.35 * during(t, 0.1, 0.9, 0.15), gape: 1.15 - 1.15 * over(t, 0.3, 0.38) + 0.7 * over(t, 0.95, 1.2), toss: 0.35 * during(t, 0.4, 0.8, 0.1), shake: wave(t, 0.16) * during(t, 0.4, 0.85, 0.05) })),
};
for (const place of places)
  save({ id: 'antlion', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), code: new URL('src/models/', place), assets: new URL('assets/deepwild/', place), source: 'design/hidden-oasis/antlion.mjs' });
spawnEgg('antlion', ['#3a2a1c', '#9a7a50', '#d1b685', '#9c5322']);

const some = (name, min, max) => ({ type: 'minecraft:item', name: 'minecraft:' + name, modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }] });
const pools = [[some('string', 1, 3)], [some('sand', 0, 2)]].map((entries) => ({ rolls: 1, entries }));
put(mod, 'data/deepwild/loot_table/entities/antlion.json', JSON.stringify({ type: 'minecraft:entity', pools }, null, 2) + '\n');
