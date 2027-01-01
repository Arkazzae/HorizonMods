// The whale: a humpback with long fins, a grooved throat and barnacles. Its pixels are as big as on the other giants of the
// game. Friends & Foes gets the living ones, and Deepwild the one that froze in a Glacier Crevasse.
//
//   node mods/friendsandfoes/design/whale.mjs
import { readFileSync } from 'node:fs';
import { clamp, clip, hash, ink, put, ramps, Rig, save } from '../../../shared/mobs/rig.mjs';
import { decodePng, texturePng } from '../../furnitureanddecor/design/lib/png.mjs';

const mods = new URL('../../', import.meta.url);
const SCALE = 2.25;

/* ------------------------------------------------------------- palettes */

// From shadow to light.
const SKINS = {
  default: {
    back: '1b2636 243347 2f4159 3b516c 4c6682 647f99', belly: '7d8b95 98a6ad b4c0c3 cdd6d5 e2e8e4', shell: '77705f a39b85 c6bfa9',
    eye: '0a0d13 eef3f1', mouth: '3d2029 5e3340 7c4853', baleen: '6b5c43 8f7d5c b3a27c',
  },
  // A calf is paler and has no barnacles yet.
  calf: {
    back: '28374a 33465c 41576f 516a83 667f97 809ab0', belly: '8e9ca6 a7b5bc c0cccf d6dfde e9eeea', shell: '41576f 516a83 667f97',
    eye: '0a0d13 eef3f1', mouth: '3d2029 5e3340 7c4853', baleen: '6b5c43 8f7d5c b3a27c',
  },
};
// As blue as the ice of the game: the warm light of a cave takes much of it away.
const FROZEN = {
  back: '2b4787 3759a4 466fc0 5c8ad8 7ba8ee a2c6fb', belly: '6c90dc 84a7ee 9bbaf9 b2ccff c8dcff', shell: '7891c4 9ab1de bdd0f4',
  eye: '1d2f5c 7ba8ee', mouth: '2a3f78 3a559a 4f70b8', baleen: '6685cc 83a2e2 a3bff4', snow: 'c3d8fb dceaff f6fbff',
};

/* ------------------------------------------------------------- pictures */

const back = (n) => ink('back', n);
const belly = (n) => ink('belly', n);
/** Runs of some pixels along the body, a step lighter or darker. Most of the skin is calm. */
const run = (z, y, s) => {
  const n = hash(Math.floor((z + 200 + hash(Math.round(y), 3, s) * 9) / 6), Math.round(y), s);
  return n > 0.84 ? 1 : n < 0.14 ? -1 : 0;
};
// Where the dark of the back ends, for every two pixels from the tip of the jaw to the tail. Drawn by hand.
const EDGE = [5, 5, 4, 4, 3, 3, 4, 4, 5, 5, 4, 3, 3, 2, 2, 3, 4, 4, 5, 5, 4, 3, 3, 4, 4, 5, 5, 4, 4, 5, 6, 6, 5, 5, 6, 7, 7, 6, 6, 7, 8, 8, 7, 8, 9, 9, 8, 9, 9, 8];
const edge = (z) => EDGE[Math.min(EDGE.length - 1, Math.max(0, Math.floor((47 - z) / 2)))];
/** Grooves run from the chin to the navel. They end one after the other. */
const groove = (k, z) => z > -11 + ((k * 5) % 7) && z < 45 - ((k * 3) % 4);

// What sits on the skin: barnacles as `[z, y]` on a side and `[x, z]` on the back, and the marks of old fights.
const SHELLS = { left: [[44, 6], [42, 4], [41, 7], [33, 3], [31, 5], [12, 14], [9, 15], [-8, 12], [-34, 12]], right: [[45, 5], [43, 7], [40, 4], [36, 6], [29, 3], [11, 15], [4, 13], [-12, 10], [-31, 13]], up: [[-4, 40], [3, 38], [5, 33], [-5, 29], [0, 31], [-6, 8], [6, 3], [-3, -7], [4, -18], [-5, 12]] };
const MARKS = { left: [[5, 12, 7, 1], [-4, 9, 5, 1], [-20, 13, 6, -1], [22, 15, 4, -1]], right: [[2, 13, 8, -1], [-15, 11, 6, 1], [24, 14, 5, 1]], up: [[-3, 4, 7, 1], [5, -3, 6, -1], [-6, -14, 5, 1], [2, 22, 6, 1]] };
/** Barnacles sit close together in clumps of a few pixels. There are three clumps, and the place picks one. */
const CLUMPS = ['21./.10/12.', '.2./210/..1', '2.1/01./.21'].map((c) => c.split('/'));
const shell = (a, b) => (list) => {
  for (const [n, [x, y]] of list.entries()) {
    const c = CLUMPS[(n + Math.abs(x)) % 3][1 - Math.floor(b) + y]?.[Math.floor(a) - x + 1];
    if (c && c !== '.') return ink('shell', +c);
  }
  return null;
};
const mark = (a, b) => (list) => list.some(([x, y, long, lean]) => { const i = Math.floor(a) - x; return i >= 0 && i < long && Math.floor(b) - y === Math.floor((i * lean) / 2); });

/** The skin of the body, by the place of the pixel in the model. */
const skin = (seed, { pale = true } = {}) => (u, v, w, h, side, [x, y, z]) => {
  if (side === 'up') {
    const set = shell(x, z)(SHELLS.up);
    if (set) return set;
    if (mark(z, x)(MARKS.up)) return back(4);
    // A lighter ridge along the middle.
    return back(2 + (Math.abs(x) < 2.1 ? 1 : 0) + run(z, x * 0.7, seed));
  }
  if (side === 'down') {
    if (!pale) return back(1 + run(z, x, seed));
    const k = Math.round(Math.abs(x) / 3);
    if (Math.abs(Math.abs(x) - k * 3) < 0.6 && groove(k + (x > 0 ? 1 : 4), z)) return belly(z > 42 ? 2 : 1);
    return belly(3 + (run(z, x, seed) < 0 ? -1 : 0));
  }
  if (side === 'front' || side === 'back') {
    const low = y - edge(z);
    return low < 0 && pale ? belly(low > -1.2 ? 2 : 3) : back(low < 1.2 ? 2 : y > 15 ? 3 : 2);
  }
  const own = shell(z, y)(SHELLS[side]);
  if (own) return own;
  const low = Math.floor(y) - edge(z);
  if (pale && low < 0) {
    if (Math.floor(y + 30) % 3 === 0 && groove(Math.floor(y + 30) / 3 + (side === 'left' ? 0 : 2), z)) return belly(1);
    return belly(low === -1 ? 2 : 3 + (run(z, y, seed) < 0 ? -1 : 0));
  }
  if (mark(z, y)(MARKS[side])) return back(4);
  // Mottled where dark and pale meet, darker in the middle, lighter where the sky falls on it.
  if (pale && low === 0) return hash(Math.floor(z / 2), 7, seed) > 0.55 ? belly(0) : back(4);
  if (pale && low === 1) return back(3);
  return back((y > 15.5 ? 3 : y > 12 ? 2 : 1) + run(z, y, seed));
};
const hide = skin(3);
const dark = skin(5, { pale: false });
/** The skull: as the skin, with an eye over the corner of the mouth and a lip. */
const face = (u, v, w, h, side, p) => {
  if (side === 'left' || side === 'right') {
    const [z, y] = [Math.floor(p[2]), Math.floor(p[1])];
    const eye = ['.3333.', '300003', '.0wkk0', '.0kkk0', '..444.'][13 - y]?.[19 - z];
    if (eye === 'w') return ink('eye', 1);
    if (eye === 'k') return ink('eye', 0);
    if (eye && eye !== '.') return back(+eye);
    if (y === 9) return back(0);
  }
  if (side === 'down') return ink('mouth', hash(u, v, 4) > 0.75 ? 2 : 1);
  return dark(u, v, w, h, side, p);
};
const jaw = (u, v, w, h, side, p) => {
  if (side === 'up' && (Math.abs(p[0]) > (p[2] < 27 ? 10 : p[2] < 37 ? 8 : 6) || p[2] > 45)) return back(3);
  if (side === 'up') return ink('mouth', hash(u >> 1, v >> 1, 6) > 0.7 ? 2 : 1);
  // The lip catches the light.
  if (side !== 'down' && p[1] > 8) return back(side === 'front' ? 4 : 3 + (hash(Math.floor(p[2] / 3), 1, 8) > 0.6 ? 1 : 0));
  return hide(u, v, w, h, side, p);
};
const hole = (u, v, w, h, side, p) => (side === 'up' && Math.abs(Math.abs(p[0]) - 1) < 0.6 && p[2] < 20.5 && p[2] > 16.5 ? back(0) : back(side === 'up' ? 4 : 3));
/** Fins are dark above and white below, with a knobbly pale edge in front. */
const fin = (front) => (u, v, w, h, side, [x, , z]) => {
  const a = Math.abs(x);
  const rim = z > front(a) - 1.6;
  if (side === 'down') return rim ? belly(2) : belly(hash(Math.floor(a / 3), Math.floor(z / 2), 9) > 0.8 ? 2 : 3);
  if (side === 'up') {
    const spot = shell(a, z)([[25, 6], [33, 5], [37, 3]]);
    if (spot) return spot;
    if (rim) return hash(Math.floor(a / 2), 2, 10) > 0.45 ? belly(1) : back(4);
    return back(2 + run(a * 1.4, z, 11));
  }
  return side === 'front' ? belly(hash(Math.floor(a / 2), 2, 10) > 0.45 ? 2 : 1) : side === 'back' ? back(1) : back(3);
};
/** The tail from below is white with dark edges. No two whales have the same. */
const fluke = (u, v, w, h, side, [x, , z]) => {
  const a = Math.abs(x);
  if (side === 'down') {
    const rim = z < -65.5 + Math.abs(a - 12) * 0.28 || z > -54.5 - a * 0.32 || a > 20;
    if (rim || a < 2.5) return back(1);
    if (hash(Math.floor((a + z) / 3), Math.floor(z / 4), 12) > 0.84) return back(3);
    return belly(hash(Math.floor(a / 3), Math.floor(z / 2), 13) > 0.7 ? 2 : 3);
  }
  if (side !== 'up') return back(1);
  const spot = shell(a, z)([[19, -65], [15, -58]]);
  return spot ?? back(2 + (z > -55 - a * 0.32 ? 1 : 0) + run(a * 1.3, z, 14));
};
const plate = (u, v) => ink('baleen', [1, 2, 1, 0][u % 4] - (v === 0 ? 1 : 0));
const frost = (u, v, w, h, side) => ink('snow', side === 'up' ? (hash(u >> 1, v >> 1, 15) > 0.25 ? 2 : 1) : side === 'down' ? 0 : 1);

/* --------------------------------------------------------------- bones */

/** A box of any size. A face of the format has at most 16 pixels on a side, so a bigger one is made of pieces. */
const slab = (bone, from, to, paint) => {
  const cuts = [0, 1, 2].map((k) => { const n = Math.ceil((to[k] - from[k]) / 16 - 1e-6); return Array.from({ length: n + 1 }, (_, i) => (i === n ? to[k] : from[k] + Math.round(((to[k] - from[k]) * i) / n))); });
  const parts = typeof paint === 'function' ? { rest: paint } : paint;
  const get = (side) => (side in parts ? parts[side] : parts.rest) ?? null;
  for (let i = 0; i + 1 < cuts[0].length; i++) for (let j = 0; j + 1 < cuts[1].length; j++) for (let k = 0; k + 1 < cuts[2].length; k++) {
    const last = [i, j, k].map((v, a) => v + 2 === cuts[a].length);
    bone.box([cuts[0][i], cuts[1][j], cuts[2][k]], [cuts[0][i + 1], cuts[1][j + 1], cuts[2][k + 1]], {
      up: last[1] ? get('up') : null, down: j ? null : get('down'), left: last[0] ? get('left') : null, right: i ? null : get('right'), front: last[2] ? get('front') : null, back: k ? null : get('back'),
    });
  }
  return bone;
};
/** `rest` turns the bones of one that doesn't move. */
function whale(rest = {}) {
  const rig = new Rig();
  const bone = (name, parent, pivot, turn = [0, 0, 0]) => rig.bone(name, parent, pivot, turn.map((v, i) => v + (rest[name]?.[i] ?? 0)));
  bone('root', null, [0, 9, 0]);
  const body = bone('body', 'root', [0, 9, 2]);
  slab(body, [-12, 1, -12], [12, 17, 15], hide);
  slab(body, [-9, 17, -12], [9, 20, 14], { rest: dark, down: null });
  slab(body, [-9, -2, -9], [9, 1, 15], { rest: hide, up: null });

  const head = bone('head', 'body', [0, 10, 14]);
  slab(head, [-10, 9, 15], [10, 19, 27], face);
  slab(head, [-8, 9, 27], [8, 17, 37], face);
  slab(head, [-6, 9, 37], [6, 14, 45], face);
  slab(head, [-2, 19, 16], [2, 20, 21], hole);
  slab(head, [-2, 17, 27], [2, 18, 35], { rest: dark, down: null });
  // The knobs on the snout have one hair each.
  for (const [x, y, z] of [[-6, 17, 30], [5, 17, 29], [-5, 17, 34], [6, 17, 33], [-4, 14, 39], [3, 14, 40], [-1, 14, 42], [4, 14, 43]]) head.box([x, y, z], [x + 1, y + 1, z + 1], () => back(4));
  for (const s of [-1, 1]) head.card(0, s * 7.5, [5, 17], [9, 33], plate).card(0, s * 5.5, [6, 33], [9, 43], plate);
  head.card(2, 43, [-5, 6], [5, 9], plate);

  const chin = bone('jaw', 'head', [0, 8, 16]);
  slab(chin, [-11, -1, 15], [11, 9, 31], jaw);
  slab(chin, [-9, 0, 31], [9, 9, 41], jaw);
  slab(chin, [-7, 2, 41], [7, 9, 47], jaw);
  slab(chin, [-8, -3, 15], [8, -1, 29], { rest: jaw, up: null });

  const tail1 = bone('tail1', 'body', [0, 10, -11]);
  slab(tail1, [-10, 2, -26], [10, 16, -11], hide);
  slab(tail1, [-7, 16, -26], [7, 18, -11], { rest: dark, down: null });
  slab(tail1, [-1.5, 18, -25], [1.5, 21, -16], dark);
  slab(tail1, [-1, 21, -26], [1, 24, -21], dark);
  const tail2 = bone('tail2', 'tail1', [0, 10.5, -25]);
  slab(tail2, [-7, 4, -40], [7, 16, -25], hide);
  const tail3 = bone('tail3', 'tail2', [0, 11, -39]);
  slab(tail3, [-4, 7, -54], [4, 15, -39], hide);
  const end = bone('fluke', 'tail3', [0, 11, -53]);
  slab(end, [-3, 9.5, -60], [3, 12.5, -53], { rest: fluke });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const put = (bone, [a, b], [y0, y1], [z0, z1], paint) => { const [p, q] = span(a, b); return slab(bone, [p, y0, z0], [q, y1, z1], paint); };
    const wing = bone('fluke_' + name, 'fluke', [s * 2, 11, -56]);
    put(wing, [2, 9], [10, 12], [-65, -53], fluke);
    put(wing, [9, 16], [10, 12], [-67, -56], fluke);
    put(wing, [16, 21], [10, 11.5], [-68, -61], fluke);
    const arm = bone('fin_' + name, 'body', [s * 11, 4, 8], [0, s * 24, s * -22]);
    const skinned = fin((a) => (a < 24 ? 12 : a < 34 ? 11 : 8));
    put(arm, [10, 24], [3, 5], [3, 12], skinned);
    const tip = bone('tip_' + name, 'fin_' + name, [s * 23, 4, 7], [0, s * 8, s * -6]);
    put(tip, [23, 34], [3, 5], [2, 11], skinned);
    put(tip, [34, 40], [3.25, 4.75], [1, 8], skinned);
    for (const [a, z] of [[16, 12], [21, 12], [27, 11], [32, 11]]) { const [p, q] = span(a, a + 2); (a < 24 ? arm : tip).box([p, 3, z], [q, 5, z + 1], () => belly(2)); }
  }
  return { rig, bone };
}
/** Snow and icicles on the one in the ice. */
function frosted({ rig, bone }) {
  const snow = bone('snow', 'body', [0, 9, 2]);
  for (const [x0, z0, x1, z1, y] of [[-7, -10, 5, 2, 20], [-5, 2, 8, 12, 20], [-3, -6, 3, 8, 21]]) snow.box([x0, y, z0], [x1, y + 1, z1], frost);
  const cap = bone('snow_head', 'head', [0, 10, 14]);
  for (const [x0, z0, x1, z1, y] of [[-8, 16, 4, 26, 19.3], [-7, 28, 5, 36, 17.2], [-4, 38, 4, 44, 14.2]]) cap.box([x0, y, z0], [x1, y + 1, z1], frost);
  const ICICLES = ['2332.2332.232.23', '1331.1231.131.13', '.32...21..3...2.', '.31...3...2...1.', '..1...2.......1.', '......1.........'];
  const drip = (shift) => (u, v) => { const c = ICICLES[v]?.[(u + shift) % 16]; return c && c !== '.' ? belly(+c + 1) : null; };
  const ice = bone('icicles', 'jaw', [0, 8, 16]);
  for (const s of [-1, 1]) ice.card(0, s * 10.5, [-7, 16], [-1, 31], drip(s + 1)).card(0, s * 8.5, [-6, 31], [0, 41], drip(s + 6));
  ice.card(2, 46.5, [-7, -4], [7, 2], drip(3));
  return rig;
}

/* --------------------------------------------------------------- clips */

/** `beat` is the tail up and down, `bend` arches the whole whale, `open` the mouth, `fins` how far they stand out. */
function posed({ beat = [0, 0, 0, 0, 0], bend = 0, open = 0, nod = 0, fins = 0, flap = 0, lift = 0, cup = 0 }) {
  return {
    turn: {
      body: [beat[0] * -2.2, 0, 0], head: [nod - bend * 7 + beat[0] * 2.5 - open * 7, 0, 0], jaw: [open * 24, 0, 0],
      tail1: [bend * 9 + beat[1] * 5, 0, 0], tail2: [bend * 12 + beat[2] * 7.5, 0, 0], tail3: [bend * 13 + beat[3] * 10, 0, 0], fluke: [bend * 8 + beat[4] * 15, 0, 0],
      fluke_l: [0, 0, cup * 14 - beat[4] * 5], fluke_r: [0, 0, -cup * 14 + beat[4] * 5],
      fin_l: [flap * 6, fins * -18, flap * 9 + fins * 16], fin_r: [flap * 6, fins * 18, -flap * 9 - fins * 16], tip_l: [0, 0, flap * 7 - fins * 2], tip_r: [0, 0, -flap * 7 + fins * 2],
    },
    size: { jaw: [1 + open * 0.05, 1 + open * 0.14, 1] },
    move: { root: [0, lift, 0] },
  };
}
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const over = (t, from, to) => { const k = clamp((t - from) / (to - from)); return k * k * (3 - 2 * k); };
/** Up at `from`, down again at `to`, with `ease` seconds for each. */
const during = (t, from, to, ease) => over(t, from, from + ease) - over(t, to - ease, to);
/** A clip from the pose at every moment. Slow strokes need fewer keys. */
const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / (loop ? 0.2 : 0.1));
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+((i * seconds) / n).toFixed(3), posed(pose((i * seconds) / n))]));
};
/** The tail follows the body, each part a little later than the one before. */
const swing = (t, period, strong = 1) => [0, 0.06, 0.15, 0.26, 0.4].map((late) => wave(t, period, late) * strong);
const CLIPS = {
  // It drifts with its fins out.
  idle: film(8, true, (t) => ({ beat: swing(t, 8, 0.32), flap: wave(t, 8, 0.2), fins: 0.35 + 0.1 * wave(t, 8), lift: wave(t, 8) * 0.8 })),
  swim: film(4.8, true, (t) => ({ beat: swing(t, 4.8), flap: wave(t, 4.8, 0.3) * 0.6, lift: wave(t, 4.8, 0.1) * 1.2 })),
  flee: film(2.4, true, (t) => ({ beat: swing(t, 2.4, 1.25), flap: wave(t, 2.4, 0.3) * 0.3, lift: wave(t, 2.4, 0.1) * 1.4 })),
  // The mouth opens wide, the throat fills, and the water goes out again.
  feed: film(6, false, (t) => {
    const open = during(t, 0.8, 3.4, 0.7);
    return { beat: swing(t, 3, 0.8), open: open * 1.15, nod: -6 * open, fins: 0.9 * during(t, 0.6, 3.6, 0.6), flap: 0.3 * wave(t, 3) };
  }),
  // The back arches and the tail goes up into the air.
  dive: film(5, false, (t) => ({
    beat: swing(t, 5, 1 - over(t, 0, 1)), bend: 1.5 * during(t, 0.4, 4.6, 1.2) - 0.35 * during(t, 2.6, 4.8, 1),
    cup: 0.8 * during(t, 1.8, 4.6, 0.8), nod: 6 * during(t, 0.4, 3, 1),
  })),
  breach: film(4, false, (t) => ({
    beat: swing(t, 1.6, 1.3 * (1 - over(t, 0.7, 1.3))), bend: -0.7 * during(t, 0.9, 3.2, 0.6), fins: 1.5 * during(t, 0.8, 3.4, 0.5), flap: 1.6 * during(t, 1.2, 3.2, 0.6),
  })),
};
/** How it froze: bent, with its mouth open for air and its fins out. */
const STIFF = posed({ bend: -0.55, open: 0.34, nod: -4, fins: 1.1, flap: 0.6, beat: [0, 0, 0.3, 0.5, 0.7] }).turn;

const palettes = (skins) => Object.fromEntries(Object.entries(skins).map(([name, skin]) => [name, ramps(skin)]));
for (const { mod, id, skins, rig, films } of [
  { mod: 'friendsandfoes', id: 'whale', skins: SKINS, rig: whale().rig, films: CLIPS },
  { mod: 'deepwild', id: 'frozen_whale', skins: { default: FROZEN }, rig: frosted(whale(STIFF)), films: {} },
]) {
  const root = new URL(`${mod}/mod/`, mods);
  const clips = Object.fromEntries(Object.entries(films).map(([name, make]) => [name, make(rig)]));
  save({ id, rig, skins: palettes(skins), clips, scale: SCALE, pace: 3, code: new URL('src/models/', root), assets: new URL(`assets/${mod}/`, root), source: 'mods/friendsandfoes/design/whale.mjs' });
}

// Its spawn egg: the one of the narwhal in other colours.
const items = new URL('friendsandfoes/mod/assets/friendsandfoes/textures/item/', mods);
const egg = decodePng(readFileSync(new URL('narwhal_spawn_egg.png', items)));
const DYES = { '#525957': '#1b2636', '#c3d4ce': '#3b516c', '#faffff': '#647f99', '#345365': '#cdd6d5' };
const pixels = Array.from({ length: 256 }, (_, i) => { const color = egg.at(i % 16, i >> 4); return DYES[color] ?? color; });
put(items, 'whale_spawn_egg.png', texturePng([pixels]));
