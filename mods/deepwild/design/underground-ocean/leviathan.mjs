// The leviathan: an armoured eel without eyes. Plates of bone cover its head and back, and from above it looks like the
// bottom of the sea. One pixel is a quarter of a block. `node leviathan.mjs` writes the model in the format of the mods.
import { middle } from './mobs.mjs';
import { hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { during, filmed, over, wave } from './film.mjs';
import { slab } from './slab.mjs';

const out = new URL('../../mod/', import.meta.url);
const skins = {
  default: ramps({
    plate: '1a2122 242e2f 314040 42544f 586d64 75897b 98a694', hide: '12181b 1a2226 232e33 2e3c41 3c4c50', belly: '55564d 6d6c5f 878474 a19c89 bbb5a0',
    bone: '5a5646 7b7560 9c9479 bcb294 d8cfb2 ece5cd', flesh: '2a0f12 47191d 6a2729 8e3c39 b15d52 cc8270', gum: '0a0708 170c0e 2a1215', moss: '2d4a42 3f6a5d 5b9180 8cc0ab', shell: '77705f a39b85 c6bfa9',
  }),
};

/* ------------------------------------------------------------- pictures */
const plate = (n) => ink('plate', n);
const hide = (n) => ink('hide', n);
const belly = (n) => ink('belly', n);
const run = (a, b, s, long = 4) => { const n = hash(Math.floor((a + 400 + hash(Math.round(b), 3, s) * 9) / long), Math.round(b), s); return n > 0.8 ? 1 : n < 0.2 ? -1 : 0; };
/** What grew on it while it slept: crusts of prismarine and barnacles, `[x, z]` on the back. */
const CRUST = [[-7, 2], [5, -9], [-4, -23], [8, -28], [-9, -41], [3, -47], [-5, -60], [6, -69], [-2, -84], [3, -101], [-3, -119]];
const CLUMPS = ['.12../12321/.2310/..1..', '..21./.1232/12310/.01..', '.11./1232/.231/..1.'].map((c) => c.split('/'));
const crust = (x, z) => {
  for (const [n, [a, b]] of CRUST.entries()) { const c = CLUMPS[n % 3][Math.floor(z) - b + 1]?.[Math.floor(x) - a + 2]; if (c && c !== '.') return ink(n % 4 === 2 ? 'shell' : 'moss', Math.min(n % 4 === 2 ? 2 : 3, +c)); }
  return null;
};
/** The soft hide between the plates, with the row of pits by which it feels the water move. */
const skin = (wide, low, top) => (u, v0, w, h0, side, [x, y, z]) => {
  const [h, v] = [top - low, Math.floor(top - y)];
  if (side === 'down') return belly(3 + (Math.abs(x) > wide - 2 ? -2 : 0) + ((Math.floor(z) & 3) === 0 ? -1 : 0) + Math.min(0, run(x, z, 5)));
  if (side === 'up') return hide(3 + run(z, x, 2));
  if (side === 'front' || side === 'back') return hide(1);
  const row = h - 1 - v;
  if (row < 2) return belly(row === 1 ? 0 : 1 + (hash(Math.floor(z / 3), 1, 7) > 0.6 ? 1 : 0));
  const line = Math.floor(h * 0.5);
  const pit = (((Math.floor(z) + (Math.floor(z / 6) & 1)) % 6) + 6) % 6;
  if (v === line && pit < 2) return hide(pit ? 0 : 4);
  return hide(2 + (v < h * 0.35 ? 1 : 0) - (row < h * 0.25 ? 1 : 0) + run(z, y, 3));
};
/** A plate of armour. Its rim is worn light in front and dark behind, and growth lines run across it. */
const armour = (seed) => (u, v, w, h, side, [x, y, z]) => {
  if (side === 'up') {
    const grown = crust(x, z);
    if (grown) return grown;
    return plate(3 + run(x, z, seed, 3) + (Math.abs(x) < 2.1 ? 1 : 0));
  }
  if (side === 'down') return hide(0);
  if (side === 'front') return plate(v === 0 ? 5 : 3 - (v > h - 2 ? 1 : 0));
  if (side === 'back') return plate(1);
  if (v === 0) return plate(4 + (hash(Math.floor(z / 2), 3, seed) > 0.6 ? 1 : 0));
  if (v === h - 1) return plate(hash(Math.floor(z / 3), 5, seed) > 0.6 ? 1 : 0);
  return plate(2 + run(z, y, seed, 3) + (v < 3 ? 1 : 0));
};
/** Seams of the skull, drawn as on the head of an old armoured fish: a cross of cracks on top and one line on each side. */
const SEAMS = { up: (x, z) => Math.abs(x - Math.round(Math.sin(z * 0.9) * 0.9)) < 0.6 || Math.abs(z - 25 - Math.round(Math.abs(x) * 0.35)) < 0.6 || Math.abs(Math.abs(x) - 8 - Math.round(Math.sin(z * 0.7))) < 0.6, side: (y, z) => Math.abs(y - 3 - Math.round(Math.sin(z * 0.55) * 1.3)) < 0.6 || Math.abs(z - 21 + Math.round(y * 0.3)) < 0.6 };
const skull = (u, v, w, h, side, [x, y, z]) => {
  if (side === 'down') return ink('flesh', hash(u >> 1, v, 4) > 0.7 ? 2 : 1);
  if (side === 'up') {
    if (SEAMS.up(x, z)) return ink('bone', 0);
    return ink('bone', 2 + run(x, z, 11, 3) + (z > 30 ? 1 : 0) - (Math.abs(x) > 10 ? 1 : 0));
  }
  if (side === 'front') return ink('bone', v === 0 ? 4 : v > h - 2 ? 1 : 3 + run(x, y, 12, 3));
  if (side === 'back') return hide(1);
  if (SEAMS.side(y, z)) return ink('bone', 0);
  // Where eyes would be there is only a dent, grown over.
  const [a, b] = [Math.abs(z - 29.5), Math.abs(y - 6.5)];
  if (a < 2.6 && b < 1.6) return ink('bone', a < 1.6 && b < 0.6 ? 0 : 1);
  return ink('bone', 2 + (v < 2 ? 1 : 0) + run(z, y, 13, 3) - (v > h - 3 ? 1 : 0));
};
const blade = (u, v, w, h, side) => ink('bone', side === 'up' || side === 'down' ? 3 : v > h - 3 ? 5 : v < 2 ? 2 : 3 + (u === 0 ? 1 : 0));
const blade_up = (u, v, w, h, side) => ink('bone', side === 'up' || side === 'down' ? 4 : v < 2 ? 5 : v > h - 3 ? 2 : 3 + (u === 0 ? 1 : 0));
const chin = (u, v, w, h, side, [x, y, z]) => {
  if (side === 'up') return Math.abs(x) > w / 2 - 2 ? ink('bone', 2) : ink('flesh', hash(u >> 1, v >> 1, 6) > 0.7 ? 2 : 1);
  if (side === 'down') return belly(2 + run(x, z, 15, 3));
  return ink('bone', (v === 0 ? 3 : v > h - 3 ? 0 : 1) + Math.max(0, run(z + x, y, 14, 3)));
};
const throat = (u, v, w, h) => ink('gum', Math.min(u, w - 1 - u, v, h - 1 - v) > 2 ? 0 : Math.min(u, w - 1 - u, v, h - 1 - v) > 0 ? 1 : 2);
/** Combs of gills. This is where it can be hurt. */
const gill = (u, v, w, h) => (u % 3 === 2 ? ink('flesh', 0) : ink('flesh', 3 + (u % 3 === 0 ? 1 : 0) + (v === 0 || v === h - 1 ? -2 : hash(u, v, 16) > 0.7 ? 1 : 0), 0));
const fin = (u, v, w, h, side, [x, y, z]) => {
  const ray = ((Math.floor(z) % 4) + 4) % 4;
  if (side === 'down') return belly(ray === 0 ? 0 : 1 + (hash(Math.floor(x / 3), Math.floor(z), 17) > 0.7 ? 1 : 0));
  return hide(ray === 0 ? 4 : 2 + run(x, z, 18, 3));
};
// The fin along the tail, torn at its rim. Letters are steps, and a row is one pixel of height from the rim down.
const TORN = ['....33......2...', '.2.3333....222..', '.223333.3..2223.', '2223332333.22233', '2223322333222223', '1222221223222122', '1122211122211221', '1111111111111111'];
const sail = (high, flip) => (u, v, w, h, side, [, , z]) => { const r = Math.min(7, Math.floor(((flip ? high - 1 - v : v) / high) * 8)); const k = (((Math.floor(z) + (flip ? 7 : 0)) % 16) + 16) % 16; const c = TORN[r][k]; return c === '.' ? null : hide(+c + (k % 4 === 1 ? 1 : 0)); };

/* --------------------------------------------------------------- bones */
const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
// Name, where it begins and ends, half its width, its bottom and its top.
export const SPINE = [
  ['s0', -2, 13, 12, -11, 10], ['s1', -18, -2, 14, -13, 12], ['s2', -34, -18, 15, -14, 13], ['s3', -50, -34, 15, -14, 13], ['s4', -66, -50, 14, -13, 12], ['s5', -82, -66, 12, -11, 11],
  ['s6', -98, -82, 10, -9, 9], ['s7', -114, -98, 8, -7, 8], ['s8', -130, -114, 6, -5, 7], ['s9', -146, -130, 4, -4, 5], ['s10', -162, -146, 2, -3, 3],
];
let parent = 'root';
const parts = {};
for (const [i, [name, back, front, wide, low, top]] of SPINE.entries()) {
  const bone = (parts[name] = rig.bone(name, parent, [0, 0, front]));
  parent = name;
  slab(bone, [-wide, low, back], [wide, top - 2, front], skin(wide, low, top - 2));
  if (i > 8) continue;
  // Two plates on each part, laid over each other like tiles on a roof.
  for (const [k, [a, b]] of [[back + 8, front + 1], [back, back + 9]].entries()) {
    const w = wide + 1 - k * 0.5;
    slab(bone, [-w, top - 7 + k, a], [w, top - k * 0.75, b], { rest: armour(20 + i * 2 + k), down: null });
  }
  // The crest: stumps of bone that look like stones on the sea floor.
  const tall = [0, 3, 4, 5, 4, 4, 3, 3, 2][i];
  if (tall) slab(bone, [-2.5, top, back + 10], [2.5, top + tall, back + 15], armour(50 + i)).box([-1.5, top, back + 2], [2, top + tall - 1, back + 6], armour(60 + i));
}
for (const [name, high, below] of [['s5', 7, 0], ['s6', 11, 5], ['s7', 14, 8], ['s8', 15, 11], ['s9', 14, 12], ['s10', 10, 9]]) {
  const [, back, front, , low, top] = SPINE.find(([n]) => n === name);
  const from = name === 's5' || name === 's6' || name === 's7' || name === 's8' ? top - 1 : top - 2;
  parts[name].card(0, 0, [from, back], [from + high, front], sail(high, false));
  if (below) parts[name].card(0, 0, [low - below, back], [low, front], sail(below, true));
}
const head = rig.bone('head', 's0', [0, 0, 12]);
slab(head, [-13, -3, 12], [13, 12, 26], skull);
slab(head, [-11, -3, 26], [11, 10, 36], skull);
slab(head, [-9, -2, 36], [9, 7, 43], skull);
slab(head, [-2, 12, 13], [2, 14, 25], skull);
slab(head, [-1.5, 10, 26], [1.5, 11.5, 34], skull);
for (const s of [-1, 1]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const put = ([a, b], [y0, y1], [z0, z1], paint, bone = head) => { const [p, q] = span(a, b); slab(bone, [p, y0, z0], [q, y1, z1], paint); };
  // Brows of bone over the dents, and the two blades in front.
  put([10, 14], [7, 10], [20, 31], skull);
  put([2, 8], [-6, -2], [37, 42], blade);
  put([2.5, 6], [-10, -6], [38, 41], blade);
  put([8.5, 10.5], [-6, -3], [27, 36], blade);
  put([8.75, 10.25], [-8, -6], [30, 35], blade);
}
slab(head, [-10, -9, 12.5], [10, -3, 13.5], { rest: null, front: throat });
const jaw = rig.bone('jaw', 'head', [0, -5, 14]);
slab(jaw, [-12, -13, 13], [12, -7, 28], chin);
slab(jaw, [-10, -12, 28], [10, -6.5, 39], chin);
slab(jaw, [-10.5, -7, 14], [10.5, -4, 24], { rest: chin, up: null, front: null });
for (const s of [-1, 1]) { const [p, q] = s > 0 ? [3, 7] : [-7, -3]; slab(jaw, [p, -7, 34], [q, -3, 38], blade_up); slab(jaw, [p + (s > 0 ? 0.5 : 1), -3, 34.5], [q - (s > 0 ? 1 : 0.5), 1, 37], blade_up); const [a, b] = s > 0 ? [7.5, 9.5] : [-9.5, -7.5]; slab(jaw, [a, -7, 25], [b, -3.5, 34], blade_up); }
for (const [name, s] of [['l', 1], ['r', -1]]) {
  const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
  const put = (bone, [a, b], [y0, y1], [z0, z1], paint) => { const [p, q] = span(a, b); return slab(bone, [p, y0, z0], [q, y1, z1], paint); };
  put(parts.s0, [12, 12.6], [-8, 6], [0, 12], { rest: null, [s > 0 ? 'left' : 'right']: gill });
  // The flap over the gills opens when it breathes.
  const flap = rig.bone('gill_' + name, 's0', [s * 13, 0, 13]);
  put(flap, [12.6, 14.6], [-9, 8], [-2, 13], { rest: skull });
  const arm = rig.bone('fin_' + name, 's2', [s * 13, -7, -22], [0, s * 20, s * -24]);
  put(arm, [13, 29], [-8, -6], [-36, -19], fin);
  const tip = rig.bone('tip_' + name, 'fin_' + name, [s * 28, -7, -25], [0, s * 14, s * -6]);
  put(tip, [28, 40], [-7.75, -6.25], [-38, -22], fin);
  put(tip, [40, 49], [-7.5, -6.5], [-39, -27], fin);
  put(tip, [49, 54], [-7.25, -6.75], [-39, -32], fin);
  const keel = rig.bone('keel_' + name, 's5', [s * 11, -6, -70], [0, s * 30, s * -30]);
  put(keel, [11, 22], [-7, -5.5], [-79, -70], fin);
  put(keel, [22, 28], [-6.75, -5.75], [-79, -74], fin);
}

/* --------------------------------------------------------------- clips */
const NAMES = SPINE.map(([n]) => n);
/** It swims like an eel, with waves that run down the body. `sway` is how far, `bend` turns all of it, `open` is the mouth. */
function posed({ t = 0, pace = 4, sway = 1, bend = 0, open = 0, gills = 0, nod = 0, turn = 0, fins = 0, flap = 0, curl = 0 }) {
  const wag = (i) => wave(t, pace, i * 0.085) * (1.5 + i * 0.95) * sway;
  return {
    turn: {
      ...Object.fromEntries(NAMES.map((n, i) => [n, [i ? curl : 0, (i ? wag(i) : -wag(1) * 0.5) + (i ? bend : 0), 0]])),
      head: [nod - open * 9, -wag(1) * 0.8 + turn, 0], jaw: [open * 30, 0, 0], gill_l: [0, gills * 34, 0], gill_r: [0, gills * -34, 0],
      fin_l: [flap * 8, 0, flap * 10 + fins * 14], fin_r: [flap * 8, 0, -flap * 10 - fins * 14], tip_l: [0, 0, flap * 8], tip_r: [0, 0, -flap * 8], keel_l: [0, 0, flap * 9], keel_r: [0, 0, -flap * 9],
    },
    size: {}, move: {},
  };
}
const film = filmed(posed);
export const CLIPS = {
  sleep: film(8, true, (t) => ({ t, sway: 0, curl: 0, gills: 0.12 + 0.1 * wave(t, 8) })),
  swim: film(4, true, (t) => ({ t, flap: wave(t, 4, 0.2) * 0.7, gills: 0.15 + 0.12 * wave(t, 4) })),
  roar: film(3.2, false, (t) => ({ t, sway: 0.5, open: 1.15 * during(t, 0.3, 2.8, 0.4), nod: -10 * during(t, 0.2, 2.8, 0.4), turn: 5 * wave(t, 0.5) * during(t, 0.6, 2.5, 0.3), gills: 0.8 * during(t, 0.4, 2.8, 0.4), fins: during(t, 0.2, 3, 0.5) })),
  bite: film(1.6, false, (t) => ({ t, sway: 0.8, pace: 1.6, open: 1.2 * during(t, 0.1, 0.85, 0.3) - 0.05 * during(t, 0.85, 1.3, 0.1), nod: 12 * during(t, 0.7, 1.4, 0.15) - 8 * during(t, 0.1, 0.8, 0.3) })),
  // The gills stand wide open while it lies dazed.
  dazed: film(4, true, (t) => ({ t, sway: 0.18, open: 0.35 + 0.08 * wave(t, 2), gills: 1 + 0.12 * wave(t, 1), nod: 7 + 2 * wave(t, 4), turn: 3 * wave(t, 4, 0.2), fins: -0.8 })),
};
save({ id: 'leviathan', lift: middle('leviathan'), rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([n, make]) => [n, make(rig)])), code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/underground-ocean/leviathan.mjs', scale: 4, pace: 6 });
