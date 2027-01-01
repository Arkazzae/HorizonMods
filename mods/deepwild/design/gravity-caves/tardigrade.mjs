// The tardigrade (Niesporczak). It rows through the air with eight short legs. When somebody hits it, it rolls up into a barrel.
import { clamp, fromRows, hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { places } from './blocks.mjs';
import { during, filmed, over, wave } from './film.mjs';

const skins = { default: ramps({ hide: '6d5a58 8a7370 a68e88 c2aaa0 dac6b8 eee0d2', claw: '3a3034 594a4c', eye: '120f12 f4f1e6' }) };
// Folds run around it: a dark line at the seam, then light.
const hide = (base = 3) => (u, v, w, h, side, [x, y, z]) => {
  const ring = ((Math.floor(z) % 4) + 4) % 4;
  const tone = { up: 1, down: -1, front: 0, back: -1, left: 0, right: 0 }[side];
  const low = side !== 'up' && side !== 'down' && v > h * 0.66 ? -1 : 0;
  const spot = hash(Math.floor(x + 20) >> 1, Math.floor(z + 40) >> 1, Math.floor(y) >> 1) > 0.84 ? 1 : 0;
  return ink('hide', clamp(base + tone + low + (ring === 0 ? -1 : ring === 3 ? 1 : 0) + spot, 0, 5));
};
const plain = (base) => (u, v, w, h, side) => ink('hide', clamp(base + (side === 'up' ? 1 : side === 'down' ? -1 : 0) - (v === h - 1 ? 1 : 0), 0, 5));
const TONES = { ...Object.fromEntries([...'012345'].map((d) => [d, ink('hide', +d)])), k: ink('eye', 0) };
const FACE = fromRows(['34444443', '44444444', '4k4444k4', '44222244', '34211243', '33222233', '22333322'], TONES);
const MOUTH = fromRows(['4334', '3kk3', '3kk3', '2332'], TONES);

const rig = new Rig();
rig.bone('root', null, [0, 7, 0]);
rig.bone('chest', 'root', [0, 7, 2]).box([-5, 2.5, 2], [5, 11.5, 7], hide(3));
rig.bone('waist', 'root', [0, 7, 2]).box([-6, 2, -4], [6, 12, 2], hide(3));
rig.bone('rump', 'waist', [0, 7, -4]).box([-5.5, 2.5, -10], [5.5, 11.5, -4], hide(3));
rig.bone('head', 'chest', [0, 7, 7]).box([-4, 3.5, 7], [4, 10.5, 11], { front: FACE, back: null, rest: hide(3) });
rig.bone('snout', 'head', [0, 6, 11]).box([-2, 4, 11], [2, 8, 13], { front: MOUTH, back: null, rest: plain(4) });
for (const [i, [part, z, half]] of [['chest', 5, 5], ['waist', 0, 6], ['waist', -3, 6], ['rump', -8, 5.5]].entries())
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [a, b] = span(half - 2.5, half + 0.5);
    const [c, d] = span(half - 2, half);
    rig
      .bone(`leg_${name}${i}`, part, [s * (half - 1), 4, z], [0, 0, s * 16])
      .box([a, -0.5, z - 1.5], [b, 4, z + 1.5], { up: null, rest: plain(3) })
      .box([c, -2, z - 1], [d, -0.5, z + 1], { up: null, rest: (u) => ink('claw', u % 2) });
  }

const posed = ({ t = 0, row = 1, curl = 0, nod = 0, look = 0, breathe = 0 }) => {
  const turn = { root: [nod, 0, 0], chest: [curl * 34 + 4 * wave(t, 2.4), 5 * wave(t, 2.4, 0.1), 0], rump: [-curl * 40 - 5 * wave(t, 2.4, 0.2), -6 * wave(t, 2.4, 0.2), 0], head: [curl * 46 + 5 * wave(t, 2.4, 0.4), look, 0] };
  const size = { snout: [1, 1, 1 - curl * 0.9] };
  for (let i = 0; i < 4; i++)
    for (const [name, s] of [['l', 1], ['r', -1]]) {
      turn[`leg_${name}${i}`] = [row * 30 * wave(t, 1.2, i * 0.2 + (s > 0 ? 0 : 0.5)), 0, -s * curl * 62];
      size[`leg_${name}${i}`] = Array(3).fill(1 - curl * 0.45);
    }
  return { turn, size, move: { root: [0, breathe, 0] } };
};
const film = filmed(posed);
const CLIPS = {
  swim: film(2.4, true, (t) => ({ t, nod: 3 * wave(t, 2.4), breathe: 0.6 * wave(t, 2.4) })),
  idle: film(4.8, true, (t) => ({ t, row: 0.3, look: 20 * during(t, 0.6, 2, 0.5) - 20 * during(t, 2.6, 4, 0.5), breathe: 0.4 * wave(t, 2.4) })),
  curl: film(0.5, false, (t) => ({ row: 0, curl: over(t, 0, 0.3) })),
  uncurl: film(1.2, false, (t) => ({ row: 0, curl: 1 - over(t, 0.3, 1.1) })),
};
for (const to of places) save({ id: 'tardigrade', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), ...to, source: 'design/gravity-caves/tardigrade.mjs' });
