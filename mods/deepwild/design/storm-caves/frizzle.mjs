// The Frizzle (Najeżek): a ball of fluff on four short feet. It rubs itself full of static in the sand. Then its fur stands
// on end, sparks sit on the tuft of its tail, and the dark glass it touches lights up for a while.
import { fromRows, ink, ramps, Rig } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { cast, dist, during, filmed, loot, mod, some, wave } from './film.mjs';

const COMMON = { eye: '17120f 3b2c26 ffffff', nose: '8f4f48 c57a6c', pale: 'cbb08a e6d2ae f7ebd0 fffaf0', foot: '7a5236 9a6d49 b98a62' };
const skins = {
  default: { ...ramps({ ...COMMON, fur: '5f4029 7b5536 9c7148 bd9160 d6b07e ead0a2', mark: '4a2f20 63412b', spark: '4a2f20 63412b 7b5536 9c7148' }), dull: true },
  charged: ramps({ ...COMMON, fur: '6d4c33 8a6342 ab8056 cba272 e3c293 f6e2bb', mark: '553725 704b33', spark: '6f8fd6 a9c6ff dcebff ffffff' }),
};

/* ------------------------------------------------------------- pictures */

const KEY = {
  ...Object.fromEntries([...'012345'].map((d) => [d, ink('fur', +d)])),
  m: ink('mark', 0), M: ink('mark', 1),
  w: ink('pale', 2), W: ink('pale', 3), e: ink('pale', 1), d: ink('pale', 0),
  k: ink('eye', 0), K: ink('eye', 1), g: ink('eye', 2), n: ink('nose', 1), N: ink('nose', 0),
};
const art = (...rows) => fromRows(rows, KEY);
// Hair falls in tufts of two or three pixels. The mark on its back has the shape of what it is full of.
const FACE = art('4455MM5544', '4555445554', '5544444455', '4gk4444kg4', '4kk5ww5kk4', '34ewnnwe43', '34wwNNww43', '33ewwwwe33', '2333ee3332');
const SIDE = art('4555445554', '5544455445', '4444444444', '4433444334', '4443344433', '3333333333', '3322333223', '3332233322', '2222222222');
const REAR = art('4455MM5544', '5554MM4555', '444MM44444', '4443MM3444', '44333MM344', '3333333333', '3322333223', '3332233322', '2222222222');
const TOP = art('5545MM5455', '555MM45555', '55MMM45545', '455MMMM555', '5554MMM455', '55554MM555', '5455MM4555', '555MM45545', '5554M45555', '5555M45555');
const UNDER = (u, v) => ink('pale', (u + v) % 4 === 0 ? 0 : 1);
const EAR = { front: art('.55.', '5nn5', '4NN4'), back: art('.44.', '4444', '3333'), up: art('.55.'), rest: art('4', '4', '3') };
const FOOT = { up: () => ink('foot', 2), down: () => ink('foot', 0), rest: (u, v) => ink('foot', v ? 0 : 1) };
/** Fur that stands on end, seen from the side: only what is outside the body. */
const SPIKES = [
  '....5......5....', '....55..5..55...', '.5..455.5555..5.', '..554444444455..', '..444444444444..', '5544444444444455', '..444444444444..', '.5444444444444..',
  '5444444444444455', '..334444444433..', '..333333333333..', '4333333333333344', '..333333333333..', '...3322222233...', '..3..22..22..3..', '................',
];
const spikes = fromRows(SPIKES, KEY);
const tail = (u, v, w, h, side) => ink('mark', side === 'left' || side === 'up' ? 1 : 0);
const TUFT = ['..3..', '.323.', '32223', '.2123', '32112', '.111.'];
const tuft = fromRows(TUFT, { 1: ink('spark', 1, 13), 2: ink('spark', 2, 13), 3: ink('spark', 3, 13) });
const knob = (u, v, w, h, side) => ink('spark', side === 'up' ? 3 : side === 'down' ? 0 : 2 - (v > 1 ? 1 : 0), 13);

/* --------------------------------------------------------------- bones */

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
const body = rig.bone('body', 'root', [0, 2, 0]);
body.box([-5, 2, -5], [5, 11, 5], { front: FACE, back: REAR, up: TOP, down: UNDER, rest: SIDE });
const FUZZ = ['fuzz_a', 'fuzz_b', 'fuzz_c', 'fuzz_d', 'fuzz_e', 'fuzz_f'];
for (const [i, [axis, at]] of [[2, 4], [2, 0], [2, -4], [0, 4], [0, 0], [0, -4]].entries()) {
  const [from, to] = axis === 2 ? [[-8, -1.5], [8, 14.5]] : [[-1.5, -8], [14.5, 8]];
  // Nothing hangs into its face.
  rig.bone(FUZZ[i], 'body', [0, 6.5, 0]).card(axis, at, from, to, (u, v) => (axis === 0 && u > 11 && v > 3 ? null : spikes(i % 2 ? 15 - u : u, v)));
}
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const [a, b] = s > 0 ? [2, 6] : [-6, -2];
  rig.bone('ear_' + name, 'body', [s * 4, 10, 1.5], [-8, 0, s * -14]).box([a, 10.5, 1], [b, 13.5, 2], EAR);
  for (const [end, z] of [['fore', 2], ['hind', -4]]) {
    const [c, d] = s > 0 ? [1.5, 3.5] : [-3.5, -1.5];
    rig.bone(`${end}_${name}`, 'root', [s * 2.5, 2.5, z + 1]).box([c, 0, z], [d, 2, z + 3], FOOT);
  }
}
rig.bone('tail', 'body', [0, 8, -5], [-18, 0, 0]).box([-0.5, 7.5, -6], [0.5, 15.5, -5], tail);
rig.bone('tuft', 'tail', [0, 15.5, -5.5]).box([-1, 15, -6.5], [1, 18, -4.5], knob).card(2, -5.5, [-2.5, 14], [2.5, 20], tuft).card(0, 0, [14, -8], [20, -3], tuft);

/* --------------------------------------------------------------- clips */

function posed({ hop = 0, squash = 0, lean = 0, look = 0, tilt = 0, step = 0, stand = 0, shake = 0, wag = 0, ears = 0, roll = 0 }) {
  const f = 0.58 + stand * 0.44;
  const turn = {
    root: [0, 0, 0],
    body: [lean, look * 26, tilt + shake * 5 + roll],
    tail: [-10 * stand + wag * 4, 0, wag * 12 + shake * 8],
    tuft: [0, 0, -wag * 10],
    ear_l: [ears * -16, 0, -stand * 10], ear_r: [ears * -16, 0, stand * 10],
    fore_l: [step * 34, 0, 0], hind_r: [step * 34, 0, 0], fore_r: [-step * 34, 0, 0], hind_l: [-step * 34, 0, 0],
  };
  const size = { body: [1 + squash * 0.09, 1 - squash * 0.12, 1 + squash * 0.09] };
  for (const [i, name] of FUZZ.entries()) size[name] = [1, 1, 1].map((v, k) => f + (stand ? 0.03 * Math.sin(shake * 9 + i * 2 + k) : 0));
  size.tuft = [1, 1, 1].map(() => 1 + stand * 0.25);
  return { turn, size, move: { root: [0, hop, 0] } };
}
const film = filmed(posed);
const CLIPS = {
  idle: film(4, true, (t) => ({ squash: 0.35 * wave(t, 2), look: during(t, 0.7, 1.7) - during(t, 2.4, 3.4), tilt: 8 * during(t, 0.9, 1.6) - 8 * during(t, 2.6, 3.3), wag: wave(t, 2), ears: during(t, 1.8, 2.1, 0.08) })),
  // It rolls from side to side as it runs, like a ball that has somewhere to be.
  walk: film(0.5, true, (t) => ({ step: wave(t, 0.5), hop: 1.1 * Math.abs(wave(t, 0.5)), roll: 7 * wave(t, 0.5, 0.25), squash: 0.6 * wave(t, 0.25), wag: wave(t, 0.5) })),
  dash: film(0.4, true, (t) => ({ stand: 1, step: wave(t, 0.4), hop: 1.4 * Math.abs(wave(t, 0.4)), roll: 6 * wave(t, 0.4, 0.25), shake: 0.2 * wave(t, 0.1), wag: wave(t, 0.4) })),
  // Feet run on the spot, then the fur goes up.
  rub: film(3, false, (t) => ({ step: wave(t, 0.2) * during(t, 0, 1.7), lean: 9 * during(t, 0.1, 1.6), shake: wave(t, 0.1) * 0.5 * during(t, 0.6, 2), squash: during(t, 0.2, 1.7) - 1.4 * during(t, 1.75, 2.3, 0.1), hop: 3 * during(t, 1.75, 2.1, 0.15), stand: during(t, 1.7, 99, 0.12), wag: wave(t, 0.3) })),
  charged: film(2, true, (t) => ({ stand: 1, shake: wave(t, 0.1) * 0.22, squash: 0.3 * wave(t, 1), wag: 0.5 * wave(t, 1), look: 0.5 * wave(t, 2) })),
};
cast([mod, dist], CLIPS, { id: 'frizzle', rig, skins, source: 'design/storm-caves/frizzle.mjs' });
spawnEgg('frizzle', ['#7b5536', '#bd9160', '#ead0a2', '#a9c6ff']);
loot('entities/frizzle', 'minecraft:entity', [some('deepwild:static_fluff', 0, 1)]);
