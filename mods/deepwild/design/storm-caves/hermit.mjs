// The Pot Hermit (Pustelnik): it lives in a decorated pot. While somebody looks for trouble it is a pot. When it is calm two
// eyes come out at the top, and then it walks away on short legs. The pot has the size of the one in the game. The pattern
// on it, a cloud with a bolt, is new.
import { texturePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { fromRows, ink, put, ramps, Rig } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';
import { cast, dist, during, filmed, loot, mod, over, some, wave } from './film.mjs';

const skins = {
  default: ramps({
    pot: '47251d 5e372f 693b31 754236 7d4639 83493b 8b4e40 945344 9f5949 ab714b',
    skin: '6e3a26 94512f bd6f3e dc9454 f0b878 fbd9a6',
    eye: '15100e 3a2a22 ffffff',
  }),
};

/* ------------------------------------------------------------- pictures */

const POT = Object.fromEntries([...'0123456789'].map((d) => [d, ink('pot', +d)]));
const pot = (...rows) => fromRows(rows, POT);
// A cloud lets go of a bolt. Below it runs over the dunes. The lines are cut into the clay, with a light lower edge.
const STORM = pot(
  '88888888888888', '88776888677788', '66600006666666', '66088880006666', '66088888880066', '60888888888806', '60888888888806', '66000000000066',
  '55555509905555', '55555099055555', '55550999905555', '44440009904444', '44444099044444', '44440990444444', '33330903333333', '22222022222222',
);
// The sun over the dunes, for the pot that somebody gives it.
const SUN = pot(
  '88888888888888', '88776808677788', '66606600660666', '66660000006666', '66600999900666', '60609999990606', '66009988990066', '50009988990005',
  '55509999990555', '55050999905055', '55500000000555', '44440440440444', '44004444400444', '30990333099033', '09999000999900', '22222222222222',
);
const PLAIN = pot(
  '88888888888888', '88777888887788', '77766677766777', '66666667766666', '66655566666556', '55555556655555', '55555555555555', '55445555555445',
  '55444455554444', '44444445544444', '44444444444444', '44334444444334', '33333344433333', '33223333333223', '22222233322222', '22112222222112',
);
// A crack that somebody has mended.
const MENDED = (u, v) => {
  const x = [9, 9, 8, 8, 9, 10, 9, 8, 8, 7][v];
  return x === u ? ink('pot', 1) : x + 1 === u ? ink('pot', 8) : PLAIN(13 - u, v);
};
const LID = (u, v) => { const far = Math.max(Math.abs(u - 6.5), Math.abs(v - 6.5)); return ink('pot', far > 6 ? 8 : far > 4 ? 6 : far > 3 ? 5 : 3); };
const HOLE = pot('88888888', '87777778', '87000078', '87000078', '87000078', '87000078', '87777778', '88888888');
const LIP = pot('88888888', '76677667', '55455545');
const collar = () => ink('pot', 3);
const skin = (step, seed = 0) => (u, v, w, h, side) => ink('skin', step + (side === 'up' ? 1 : side === 'down' ? -2 : side === 'back' ? -1 : 0) - (v === h - 1 && h > 2 ? 1 : 0) + ((u + v * 2 + seed) % 5 === 0 ? 1 : 0));
const claw = (u, v, w, h, side) => ink('skin', (side === 'front' && v === h - 1 ? 5 : 3) + (side === 'up' ? 1 : 0));
const EYE = { front: fromRows(['gk', 'kk'], { k: ink('eye', 0), g: ink('eye', 2) }), up: () => ink('skin', 4), rest: (u, v) => ink('skin', v ? 2 : 3) };

/* --------------------------------------------------------------- bones */

/** `fronts` are the patterns that its pot may have, by name. Each is a part of its own, and it wears one of them. */
function hermit(fronts) {
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  rig
    .bone('pot', 'root', [0, 0, 0])
    .box([-7, 0, -7], [7, 16, 7], { front: null, back: null, left: MENDED, right: PLAIN, up: LID, down: LID })
    .box([-3, 16, -3], [3, 17, 3], { up: null, down: null, rest: collar })
    .box([-4, 17, -4], [4, 20, 4], { up: HOLE, down: () => ink('pot', 2), rest: LIP });
  for (const [name, front] of Object.entries(fronts)) rig.bone(name, 'pot', [0, 0, 0]).box([-7, 0, -7], [7, 16, 7], { front, back: front, left: null, right: null, up: null, down: null });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [a, b] = span(0.75, 1.75);
    const [c, d] = span(0.25, 2.25);
    rig.bone('stalk_' + name, 'pot', [s * 1.25, 18, 0], [0, 0, s * -9])
      .box([a, 14, -0.5], [b, 23, 0.5], skin(3))
      .box([c, 22, -1], [d, 24, 1], EYE);
    rig.bone('lid_' + name, 'stalk_' + name, [s * 1.25, 24, 1]).box([c, 22.6, -1.1], [d, 24.1, 1.12], { up: () => ink('skin', 4), down: null, rest: () => ink('skin', 3) });
    // The claws hold on to the lip.
    const [e, f] = span(2, 4);
    rig.bone('claw_' + name, 'pot', [s * 3, 20, 3.5]).box([e, 18, 3.6], [f, 21, 5.1], claw).box([e, 20, 1.6], [f, 21, 3.6], claw);
    for (const [i, z] of [4.5, 0, -4.5].entries()) {
      const [g, h] = span(4, 6);
      rig.bone(`leg_${name}${i}`, 'root', [s * 5, 5, z], [0, 0, s * 14]).box([g, 0, z - 1], [h, 6, z + 1], { down: () => ink('skin', 0), rest: (u, v, w, hh, side) => ink('skin', v > 4 ? 1 : v > 2 ? 2 : 3) });
    }
  }
  return rig;
}

/* --------------------------------------------------------------- clips */

const LEGS = ['l0', 'l1', 'l2', 'r0', 'r1', 'r2'];
/** `up` 0 is a pot and nothing else, 1 stands on its legs. `peek` is how far the eyes are out. */
function posed({ up = 1, peek = 1, hold = 1, step = null, wobble = 0, nod = 0, look = 0, shut = 0, hop = 0, spin = 0, reach = 0 }) {
  const turn = { root: [0, spin, 0], pot: [nod, 0, wobble] };
  const size = {};
  const move = { root: [0, hop, 0], pot: [0, up * 3.6, 0] };
  for (const [i, name] of LEGS.entries()) {
    const p = step === null ? 0 : wave(step, 1, i % 2 ? 0.5 : 0);
    turn['leg_' + name] = [p * 26, 0, 0];
    size['leg_' + name] = up > 0.04 ? [1, 0.25 + up * 0.75, 1] : [0, 0, 0];
  }
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    turn['stalk_' + name] = [look * 6, look * 30, -s * 4 * peek - wobble * 1.6];
    move['stalk_' + name] = [0, -7.5 * (1 - peek), 0];
    size['stalk_' + name] = peek > 0.03 ? [1, 1, 1] : [0, 0, 0];
    size['lid_' + name] = shut > 0.5 ? [1, 1, 1] : [0, 0, 0];
    size['claw_' + name] = hold > 0.5 ? [1, 1, 1] : [0, 0, 0];
    turn['claw_' + name] = [reach * 34, -s * reach * 16, 0];
    move['claw_' + name] = [0, -reach * 3, reach * 5];
  }
  return { turn, size, move };
}
const film = filmed(posed);
const blink = (t, ...at) => (at.some((a) => t >= a && t < a + 0.15) ? 1 : 0);
const CLIPS = {
  hide: film(2, true, () => ({ up: 0, peek: 0, hold: 0 })),
  // First one look around, then the legs.
  peek: film(5, true, (t) => {
    const eyes = during(t, 0.6, 4.4, 0.25);
    return { up: 0, peek: eyes * (t < 1.6 ? 0.45 : 1), hold: t > 1.5 && t < 4.4 ? 1 : 0, look: during(t, 1.8, 2.6) - during(t, 2.7, 3.6), shut: blink(t, 2.6, 3.9), wobble: 2.5 * wave(t, 0.25) * during(t, 0.2, 0.6, 0.1) };
  }),
  stand: film(0.7, false, (t) => ({ up: over(t, 0.1, 0.4), wobble: 4 * wave(t, 0.3) * during(t, 0.1, 0.7, 0.1), hop: 1.5 * during(t, 0.2, 0.55, 0.12) })),
  idle: film(4, true, (t) => ({ look: during(t, 0.6, 1.6) - during(t, 2.2, 3.4), shut: blink(t, 0.4, 1.9, 3.5), wobble: 0.8 * wave(t, 4), hop: 0.2 * wave(t, 2) })),
  walk: film(0.5, true, (t) => ({ step: t / 0.5, wobble: 5 * wave(t, 0.5), hop: 0.7 * Math.abs(wave(t, 0.5)), nod: -3 })),
  // Both claws snap shut in front of it.
  pinch: film(0.6, false, (t) => ({ nod: 16 * during(t, 0.1, 0.42, 0.12) - 8 * during(t, 0, 0.14, 0.06), reach: during(t, 0.08, 0.5, 0.12), hop: 1.6 * during(t, 0.1, 0.4, 0.12), look: 0 })),
  // Somebody came too close: down it goes.
  duck: film(1.6, false, (t) => ({ up: 1 - over(t, 0.25, 0.45), peek: 1 - over(t, 0.05, 0.2), hold: t < 0.12 ? 1 : 0, wobble: 5 * wave(t, 0.3) * during(t, 0.45, 1.3, 0.1) * (1.4 - t) })),
};
const source = 'design/storm-caves/hermit.mjs';
cast([mod], CLIPS, { id: 'pot_hermit', rig: hermit({ storm: STORM, sun: SUN }), skins, options: { storm: ['storm'], sun: ['sun'] }, source });
for (const [id, front] of [['pot_hermit', STORM], ['pot_hermit_sun', SUN]]) cast([dist], CLIPS, { id, rig: hermit({ front }), skins, source });
spawnEgg('pot_hermit', ['#693b31', '#945344', '#c98a5e', '#f0b878']);

/* ----------------------------------------------- what it leaves behind */

loot('entities/pot_hermit', 'minecraft:entity', [some('minecraft:brick', 1, 3)]);
// What it hid in the pot that it moves out of.
const rarely = (...entries) => ({ rolls: 1, entries: [...entries.map((entry) => ({ weight: 1, ...entry })), { type: 'minecraft:empty', weight: 6 }] });
loot(
  'gameplay/hermit_stash', 'minecraft:chest',
  [some('deepwild:fulgurite_shard', 1, 3)], [some('minecraft:gold_nugget', 2, 6)], [some('deepwild:static_fluff', 0, 2)],
  rarely(some('minecraft:emerald', 1, 2), some('minecraft:gold_ingot', 1), some('deepwild:living_stones', 1, 2), some('minecraft:archer_pottery_sherd', 1), some('minecraft:prize_pottery_sherd', 1), some('minecraft:miner_pottery_sherd', 1)),
);
// A pot that it leaves is one of the game's, so the patterns are also there for those, each with its sherd.
const SHERDS = {
  storm: pot(
    '................', '....8888........', '...8777788888...', '..877000777774..', '..870888007774..', '..708888880773..', '.8708888888073..', '.8770000000773..',
    '.8777709977762..', '..87709977662...', '..87099990662...', '...660099062....', '...55099062.....', '....4409022.....', '.....3322.......', '................',
  ),
  sun: pot(
    '................', '.......8888.....', '....8887777888..', '...87707707778..', '..877770000774..', '..870709999074..', '..877099999903..', '...87099999903..',
    '...87099999903..', '....7709999073..', '...860700007062.', '...866606606662.', '..855005005002..', '..844444444422..', '...3333222222...', '................',
  ),
};
const clay = (c) => (c ? '#' + skins.default.pot[c.step].toString(16).padStart(6, '0') : null);
const painted = (path, paint) => put(mod, `assets/deepwild/textures/${path}.png`, texturePng([Array.from({ length: 256 }, (_, i) => clay(paint(i % 16, i >> 4)))]));
for (const [name, pattern] of [['storm', STORM], ['sun', SUN]]) {
  painted(`entity/decorated_pot/${name}_pottery_pattern`, (u, v) => pattern(u - 1, v));
  painted(`item/${name}_pottery_sherd`, SHERDS[name]);
}
