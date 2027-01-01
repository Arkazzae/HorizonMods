// The shardling (Okruch): a lump of foreign rock that woke up. Two shells of stone hang around a dark middle with two eyes, and
// small pieces circle around it. What it is given circles with them.
import { fromRows, hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { places } from './blocks.mjs';
import { filmed, wave } from './film.mjs';
import { COMMON } from './palette.mjs';
import { inner, stone } from './stone.mjs';

const skins = { default: ramps({ stone: COMMON.umbra, core: COMMON.core, light: COMMON.silver }) };
const dark = (u, v) => ink('core', hash(u >> 1, v, 6) > 0.6 ? 2 : 1);
const FACE = fromRows(['0000000', '0100010', '0b000b0', '0c000c0', '0000000', '0010000'], { 0: ink('core', 0), 1: ink('core', 2), b: ink('light', 2, 7), c: ink('light', 3, 9) });
const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
rig.bone('body', 'root', [0, 7, 0]);
rig.bone('core', 'body', [0, 7, 0]).box([-3.5, 4, -3.5], [3.5, 10, 3.5], { front: FACE, rest: dark });
rig.bone('low', 'body', [0, 4, 0]).box([-5, 2, -5], [4, 5, 5], { up: inner, rest: stone(3) }).box([-3, 0.5, -3], [3, 2, 4], { up: null, rest: stone(2) }).box([4, 3, -3], [6, 5, 3], stone(2));
rig.bone('cap', 'body', [0, 10, 0]).box([-4, 9.4, -5], [5, 12.4, 4], { down: inner, rest: stone(4) }).box([-3, 12.4, -3], [2, 14.4, 2], { down: null, rest: stone(4) }).box([-6, 9.4, -2], [-4, 11.4, 3], stone(2));
rig.bone('orbit', 'root', [0, 7, 0]);
const BITS = [[20, 7.5, 3, 3, 2], [95, 5.5, 2, 2, 2], [160, 9.5, 2, 3, 2], [232, 6.5, 3, 2, 2], [300, 8.5, 2, 2, 3]];
for (const [i, [a, y, w, h, l]] of BITS.entries()) {
  const [x, z] = [Math.cos((a * Math.PI) / 180) * 9, Math.sin((a * Math.PI) / 180) * 9];
  rig.bone('bit' + i, 'orbit', [x, y, z], [12 * i - 20, 90 - a, 15 * i - 30]).box([x - w / 2, y - h / 2, z - l / 2], [x + w / 2, y + h / 2, z + l / 2], stone(4));
}
const posed = ({ t, spin = 0, open = 0, tilt = 0, sway = 0, bob = 0, loose = 0, look = 0 }) => {
  const turn = { body: [tilt, look, sway], cap: [-open * 3, 0, 2 * wave(t, 3)], orbit: [0, spin, 0] };
  const move = { root: [0, 1.5 + bob, 0], cap: [0, open + 0.25 * wave(t, 3), 0], low: [0, -open * 0.5 - 0.25 * wave(t, 3), 0] };
  for (const [i, [a]] of BITS.entries()) move['bit' + i] = [Math.cos((a * Math.PI) / 180) * loose, 0.9 * wave(t, 3, i * 0.21), Math.sin((a * Math.PI) / 180) * loose];
  return { turn, size: {}, move };
};
const film = filmed(posed);
const CLIPS = {
  idle: film(9, true, (t) => ({ t, spin: t * 40, bob: 0.5 * wave(t, 3), look: 14 * wave(t, 9), open: 0.3 + 0.3 * wave(t, 4.5) })),
  walk: film(3, true, (t) => ({ t, spin: t * 120, tilt: 13, bob: 0.6 * wave(t, 1.5) })),
  dig: film(1, true, (t) => ({ t, spin: t * 360, open: 2.6, loose: 2.5, tilt: -8, sway: 2 * wave(t, 0.25) })),
  float: film(9, true, (t) => ({ t, spin: t * 40, open: 1.6, loose: 3, tilt: 8 * wave(t, 4.5), sway: 9 * wave(t, 9) })),
};
for (const to of places) save({ id: 'shardling', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), ...to, source: 'design/gravity-caves/shardling.mjs' });
