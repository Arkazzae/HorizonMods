// The lantern fish, which stands upright among the star kelp and holds its light like a bud over its open mouth. It is built
// swimming, nose to the front, and the clip `lurk` turns it up. Its light uses the colours of the bud.
import { middle } from './mobs.mjs';
import { hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { during, filmed, over, wave } from './film.mjs';
import { slab } from './slab.mjs';

const out = new URL('../../mod/', import.meta.url);
const skins = {
  default: ramps({
    skin: '17170f 222317 2f3120 3e412b 515638 69704a', leaf: '2a3320 3c482a 526136 6c7c47 8a9a5f', belly: '4b4733 625d44 7c7658', gum: '1c0b0b 361514 552320', tooth: '8d8b73 bdbb9f e4e2c9',
    eye: '0d0d0a 8f9a86 c7d0bb', light: 'd9c68c efe0ac fbf1cb ffffff', stalk: '332e1f 4e462e 6b6040',
  }),
};
const skin = (n) => ink('skin', n);
const spots = (a, b, s) => { const n = hash(Math.floor((a + (Math.floor(b) & 1)) / 2), Math.floor(b), s); return n > 0.82 ? 1 : n < 0.22 ? -1 : 0; };
const hide = (seed) => (u, v, w, h, side, [x, y, z]) => {
  if (side === 'down') return ink('belly', 1 + spots(x, z, seed));
  if (side === 'up') return skin(3 + spots(x, z, seed) + (Math.abs(x) < 1 ? 1 : 0));
  // Warts, in two sizes.
  if (hash(Math.floor(z), Math.floor(y), seed + 1) > 0.94) return skin(5);
  return v === h - 1 ? ink('belly', 0) : skin(2 + (v < 2 ? 1 : 0) + spots(z + x, y, seed));
};
const face = (u, v, w, h, side, p) => {
  const [z, y] = [Math.floor(p[2]), Math.floor(p[1])];
  if ((side === 'left' || side === 'right') && (z === 12 || z === 11) && (y === 3 || y === 2)) return ink('eye', z === 12 && y === 3 ? 2 : y === 2 ? 0 : 1);
  if (side === 'down') return ink('gum', 1 + (hash(u, v, 3) > 0.7 ? 1 : 0));
  return hide(7)(u, v, w, h, side, p);
};
const chin = (u, v, w, h, side, p) => (side === 'up' ? ink('gum', (Math.abs(p[0]) < 2 ? 0 : 1) + (hash(u, v, 5) > 0.75 ? 1 : 0)) : hide(9)(u, v, w, h, side, p));
// Long needles, of different heights. The last row sits in the gum.
const NEEDLES = ['2......2.....2..', '2..2...2..2..2..', '1..2.2.1..2..1.2', '1.21.1.1.21.21.1', '0.10.0.0.10.10.0'];
const teeth = (shift, flip) => (u, v, w, h) => { const c = NEEDLES[flip ? h - 1 - v : v]?.[(u + shift) % 16]; return c && c !== '.' ? ink('tooth', +c) : null; };
// Ragged leaves, drawn as on the kelp.
const LEAF = ['...33...', '..344...', '.2344.33', '.23443.4', '123344.3', '12233443', '.1222343', '..112233'];
const leaf = (flip) => (u, v) => { const c = LEAF[v & 7]?.[(flip ? 7 - u : u) & 7]; return c && c !== '.' ? ink('leaf', +c) : null; };
const light = (u, v, w, h) => ink('light', Math.min(u, w - 1 - u, v, h - 1 - v) > 0 ? 3 : (u + v) % (w + h - 2) ? 2 : 1, 15);
const petal = (u, v) => { const c = ['..33..', '.3443.', '.2332.', '223322'][v]?.[u]; return c && c !== '.' ? ink('leaf', +c) : null; };
const stalk = (u, v) => ink('stalk', 1 + ((u + v) % 3 === 0 ? 1 : 0) - (v > 0 ? 1 : 0));

const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
const body = rig.bone('body', 'root', [0, 0, 0]);
slab(body, [-5, -5, -7], [5, 5, 6], hide(1));
slab(body, [-3.5, 5, -6], [3.5, 6, 5], { rest: hide(2), down: null });
const head = rig.bone('head', 'body', [0, 0, 5]);
slab(head, [-6, 0, 5], [6, 6, 17], face);
slab(head, [-5, 1, 17], [5, 5, 20], face);
slab(head, [-4, 6, 6], [4, 7.5, 14], { rest: hide(4), down: null });
for (const s of [-1, 1]) head.card(0, s * 5.6, [-4, 7], [0, 17], teeth(s + 2, true));
head.card(2, 19.6, [-5, -3], [5, 1], teeth(5, true));
const jaw = rig.bone('jaw', 'head', [0, -1, 5]);
slab(jaw, [-6.5, -6, 5], [6.5, -2, 21], chin);
for (const s of [-1, 1]) jaw.card(0, s * 6, [-2, 7], [3, 21], teeth(s + 6, false));
jaw.card(2, 20.6, [-6, -2], [6, 3], teeth(1, false));
const rod = rig.bone('rod1', 'head', [0, 7, 11]);
rod.box([-0.5, 6.5, 10.5], [0.5, 7.5, 22], stalk);
const rod2 = rig.bone('rod2', 'rod1', [0, 7, 22]);
rod2.box([-0.5, 6.5, 22], [0.5, 7.5, 32], stalk);
const bud = rig.bone('bud', 'rod2', [0, 7, 32]);
bud.box([-2.5, 4.5, 32], [2.5, 9.5, 37], light);
// Four leaves hold the light, as on the plant.
for (const [i, a] of [[0, 0], [1, 90], [2, 180], [3, 270]]) rig.bone('petal' + i, 'bud', [0, 7, 32], [0, 0, a]).box([-3, 9.7, 31], [3, 9.9, 35], { rest: null, up: (u, v) => petal(u, 3 - v), down: (u, v) => petal(u, 3 - v) });
const tail1 = rig.bone('tail1', 'body', [0, 0, -6]);
slab(tail1, [-3.5, -4, -18], [3.5, 4, -6], hide(5));
const tail2 = rig.bone('tail2', 'tail1', [0, 0, -17]);
slab(tail2, [-2, -2.5, -30], [2, 2.5, -17], hide(6));
const end = rig.bone('tail3', 'tail2', [0, 0, -29]);
slab(end, [-1, -1.5, -38], [1, 1.5, -29], hide(8));
end.card(0, 0, [-6, -44], [6, -34], leaf(false));
// Its fins are leaves that stand off on every side.
for (const [bone, z, y] of [[body, -6, 6], [tail1, -17, 4], [tail2, -28, 2.5]]) bone.card(0, 0, [y, z], [y + 7, z + 8], leaf(z & 1)).card(0, 0, [-y - 6, z + 3], [-y + 1, z + 11], (u, v, w, h) => leaf(true)(u, h - 1 - v));
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const part = (bone, x, z, w) => bone.card(1, 0, s > 0 ? [x, z] : [-x - w, z], s > 0 ? [x + w, z + 8] : [-x, z + 8], (u, v) => leaf(false)(v, s > 0 ? 7 - u : u));
  part(rig.bone('fin_' + name, 'body', [s * 5, 0, -1]), 5, -5, 8);
  part(rig.bone('side1_' + name, 'tail1', [s * 3.5, 0, -12]), 3.5, -16, 8);
  part(rig.bone('side2_' + name, 'tail2', [s * 2, 0, -24]), 2, -28, 7);
}

function posed({ t = 0, up = 0, wag = 1, pace = 1.2, open = 0, rod = [0, 0], sway = 0, bob = 0, petals = 0 }) {
  const w = (i) => wave(t, pace, i * 0.14) * wag;
  return {
    turn: {
      root: [-90 * up, 0, 0], body: [0, w(0) * 3 + sway * 2, 0], head: [-open * 16, -w(0) * 4, 0], jaw: [open * 34, 0, 0], rod1: [rod[0] - open * 12, sway * 5, 0], rod2: [rod[1], sway * 7, 0], bud: [-rod[0] - rod[1], 0, 0],
      tail1: [0, w(1) * 9 + sway * 3, 0], tail2: [0, w(2) * 13 + sway * 4, 0], tail3: [0, w(3) * 17 + sway * 5, 0],
      fin_l: [0, 0, 14 * wave(t, pace * 1.5) - 8], fin_r: [0, 0, -14 * wave(t, pace * 1.5) + 8], side1_l: [0, 0, 9 * wave(t, 2.6)], side1_r: [0, 0, -9 * wave(t, 2.6)], side2_l: [0, 0, 9 * wave(t, 2.6, 0.2)], side2_r: [0, 0, -9 * wave(t, 2.6, 0.2)],
      ...Object.fromEntries([0, 1, 2, 3].map((i) => ['petal' + i, [petals, 0, i * 0]])),
    },
    size: {}, move: { root: [0, bob, 0] },
  };
}
const film = filmed(posed);
const CLIPS = {
  // Upright, still, mouth a little open under the light.
  lurk: film(6, true, (t) => ({ t, up: 1, wag: 0.12, pace: 3, open: 0.34, rod: [16, 22], sway: wave(t, 6), bob: 0.6 * wave(t, 6, 0.2) })),
  swim: film(1.2, true, (t) => ({ t, rod: [-18 + 3 * wave(t, 1.2), 34], open: 0.1 })),
  snap: film(1.1, false, (t) => ({ t, up: 1 - 0.35 * over(t, 0.3, 0.9), wag: 0.5, open: 1.5 * during(t, 0, 0.5, 0.16), rod: [16 - 62 * during(t, 0.05, 1, 0.2), 22], bob: 12 * during(t, 0.15, 1, 0.25) })),
};
save({ id: 'lantern_fish', lift: middle('lantern_fish'), rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([n, make]) => [n, make(rig)])), code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/underground-ocean/lanternfish.mjs', scale: 1.25, pace: 3 });
