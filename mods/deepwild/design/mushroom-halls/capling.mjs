// Caplings: small mushrooms that got up and walked. There is one for every mushroom of the biome, all with the same body.
// Their hat tells the kind; when something scares them, they pull it down to the ground and are a mushroom again.
import { Rig, clamp, clip, fromRows, hash, ink, patch, ramps, save } from '../../../../shared/mobs/rig.mjs';
import { spawnEgg } from '../eggs.mjs';

// The mod, and the files for the preview.
const places = ['../../mod/', '../../../../dist/mushroom-halls/'].map((path) => new URL(path, import.meta.url));

/* ------------------------------------------------------------- palettes */

const BODY = 'a08a6c c4ad8b dcc8a6 ede0c4 faf3e0';
const SKINS = {
  red: { cap: '7d1017 a01a1f c32826 d8352f ec5a48', spot: 'd9cdb2 f4ecd8 ffffff', gill: 'b79a6c d3b984 ead7a8' },
  brown: { cap: '5b4030 725643 8d6850 a57d61 c49b7c', spot: 'a57d61 c49b7c dcb795', gill: 'ab9066 c7a877 dcc08f' },
  crimson: { body: '4a1a26 6b2433 8b3444 a9505a c67a78', cap: '5a0d14 7b0000 941a22 b02a2c cf4636', spot: 'd9480f ff7a1a ffb054', gill: '451018 651a22 86262c' },
  warped: { body: '2e1a2e 482a45 643a5c 835277 a87a98', cap: '0d4a50 14696b 167e86 14a08c 2ccaa0', spot: 'd9480f ff7a1a ffb054', gill: '0b3a42 10555a 167073' },
  chanterelle: { cap: 'b7671a d98d25 edad3c f8cd63 fee79c', spot: '8f4a10 b7671a d98d25', gill: 'b7671a d98d25 f8cd63' },
  inkcap: { cap: 'ad9b7e cbb99a e0d2b5 f0e6cf fdf8e8', spot: '7f5f42 a07c55 c19c70', gill: '0c0b12 17151f 3a364b' },
  glowcap: { body: '6f9c8c 8fb9a7 b0d3c1 cfe8da ecfaf0', cap: '176468 218587 37a9a2 6fcfc0 b9f3df', spot: '6fcfc0 b9f3df f2fff9', gill: '6fcfc0 b9f3df ffffff' },
};
const skins = Object.fromEntries(
  Object.entries(SKINS).map(([name, skin]) => [name, Object.assign(ramps({ body: BODY, eye: '15121b 3b3347', blush: 'd98f7c e8ab95', ...skin }), { dull: name !== 'glowcap' })]),
);
/** What each kind wears, for the game and for previews. */
export const HATS = { red: 'hat_dome', brown: 'hat_flat', crimson: 'hat_tall', warped: 'hat_slab', chanterelle: 'hat_funnel', inkcap: 'hat_bell', glowcap: 'hat_lamp' };

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -2, left: 0, right: 0, front: 0, back: 0 };
const flesh = (u, v, w, h, side) => ink('body', 3 + SHADE[side] - (v === h - 1 && side !== 'up' ? 1 : 0) + (patch(u >> 1, v, 3) < 0 && side !== 'front' ? -1 : 0));
// Two tall eyes far apart, with the light in their upper corner, and cheeks.
const FACE = ['222222', '3k33k3', '3K33K3', 'b3443b', '334433', '233332'];
const face = fromRows(FACE, { 2: ink('body', 2), 3: ink('body', 3), 4: ink('body', 4), k: ink('body', 3), K: ink('body', 3), b: ink('blush', 1) });
const pupil = (u, v) => ink('eye', v ? 0 : 1);
const lid = (u, v) => ink('eye', v ? 0 : 1);

const at = (spots, u, v) => spots.find(([x, y, w = 1, h = 1]) => u >= x && v >= y && u < x + w && v < y + h);
/** The skin of a hat: `spots` are `[x, y, width, height]` on top, `sides` the same around it. */
const hat = (spots, sides, { seed = 1, low = 0, glow = 0 } = {}) => (u, v, w, h, side) => {
  if (side === 'down') return ink('gill', (side === 'down' && (Math.abs(u - (w - 1) / 2) > Math.abs(v - (h - 1) / 2) ? v : u)) % 2 ? 2 : 1, glow);
  const s = at(side === 'up' ? spots : sides, side === 'back' || side === 'left' ? w - 1 - u : u, v);
  if (s) return ink('spot', side === 'up' ? 2 : 1, glow && 6);
  const edge = side === 'up' && (u === 0 || v === 0 || u === w - 1 || v === h - 1);
  return ink('cap', 2 + low + (side === 'up' ? 1 : v === 0 ? 1 : v === h - 1 ? -1 : 0) - (edge ? 1 : 0) + (patch(u, v, seed) > 0 ? 1 : 0), glow && 3);
};
const wart = () => (u, v, w, h, side) => ink('spot', side === 'up' ? 2 : side === 'down' ? 0 : 1);
const fringe = (long, ramp, step) => (u, v) => (v < long[u] ? ink(ramp, step + (v === 0 ? 1 : 0)) : null);
const ring = (u, v, w, h, side) => ink('body', side === 'up' ? 4 : side === 'down' ? 0 : u % 2 ? 4 : 3);

/* --------------------------------------------------------------- bones */

function capling() {
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const [a, b] = s > 0 ? [1, 3] : [-3, -1];
    rig.bone('leg_' + name, 'root', [s * 2, 2, 0]).box([a, 0, -1], [b, 2, 2], { up: null, rest: (u, v, w, h, side) => ink('body', side === 'down' ? 0 : v === h - 1 ? 1 : 2) });
  }
  rig.bone('body', 'root', [0, 2, 0]).box([-3, 2, -3], [3, 8, 3], { front: face, rest: flesh });
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const [a, b] = s > 0 ? [3, 4] : [-4, -3];
    rig.bone('arm_' + name, 'body', [s * 3, 6, 0], [0, 0, s * 14]).box([a, 3, -1], [b, 6, 1], (u, v, w, h) => ink('body', v === h - 1 ? 4 : 2));
    const [c, d] = s > 0 ? [1, 2] : [-2, -1];
    rig.bone('eye_' + name, 'body', [s * 1.5, 6, 3]).box([c, 5, 3], [d, 7, 3.06], { front: pupil, rest: null });
    rig.bone('lid_' + name, 'body', [s * 1.5, 5, 3]).box([c, 5, 3], [d, 6, 3.05], { front: lid, rest: null });
  }
  rig.bone('hat', 'body', [0, 8, 0]);
  // Fly agaric: a round hat with warts and a ring around the neck.
  rig
    .bone('hat_dome', 'hat', [0, 8, 0])
    .box([-4, 7, -4], [4, 8, 4], ring)
    .box([-6, 8, -6], [6, 12, 6], hat([[1, 2, 2, 2], [8, 9, 2, 2], [10, 2], [2, 10]], [[1, 1, 2, 2], [6, 0, 2, 1], [9, 2, 2, 1]], { seed: 5 }))
    .box([-4, 12, -4], [4, 14, 4], { down: null, rest: hat([[1, 4, 2, 2], [5, 1, 2, 2]], [[2, 0, 2, 1], [6, 1]], { seed: 6 }) })
    .box([-1, 14, -1], [1, 15, 1], { down: null, rest: wart() })
    .box([-6.5, 9, 2], [-5.5, 11, 4], wart());
  // Penny bun: wide and low.
  rig
    .bone('hat_flat', 'hat', [0, 8, 0], [-3, 0, 3])
    .box([-7, 8, -7], [7, 10, 7], hat([[2, 3, 3, 1], [9, 9, 2, 1], [10, 3]], [[3, 0, 2, 1], [9, 0, 3, 1]], { seed: 8 }))
    .box([-5, 10, -5], [5, 12, 5], { down: null, rest: hat([[2, 2, 3, 2], [6, 6, 2, 1]], [[4, 0, 2, 1]], { seed: 9 }) });
  // Crimson fungus: a wide skirt under a tall hat with burning patches.
  rig
    .bone('hat_tall', 'hat', [0, 8, 0], [0, 0, -4])
    .box([-6, 8, -6], [6, 10, 6], hat([], [[2, 0, 2, 1], [8, 0]], { seed: 10, low: -1 }))
    .box([-4, 10, -4], [4, 14, 4], { down: null, rest: hat([[4, 1, 3, 2], [1, 5, 2, 2]], [[1, 0, 2, 3], [5, 1, 3, 2]], { seed: 11 }) })
    .box([-2, 14, -3], [3, 15, 2], { down: null, rest: hat([[1, 1, 2, 2]], [[2, 0, 2, 1]], { seed: 12 }) });
  // Warped fungus: a slab that hangs over the eyes.
  rig.bone('hat_slab', 'hat', [0, 8, 0], [4, 0, 5]).box([-6, 8, -6], [6, 12, 6], hat([[1, 7, 3, 2], [7, 2, 2, 3], [8, 8, 2, 1]], [[1, 0, 2, 1], [4, 2, 2, 2], [8, 0, 3, 2]], { seed: 13 }));
  // Chanterelle: a funnel with a curled rim. It could hold rain.
  const folds = (u, v, w, h, side) => ink(side === 'down' ? 'gill' : 'cap', side === 'down' ? u % 2 : (u * 5 + (v >> 1)) % 7 < 2 ? 1 : v === 0 ? 3 : 2);
  const bowl = (u, v, w, h) => { const far = Math.max(Math.abs(u - (w - 1) / 2), Math.abs(v - (h - 1) / 2)); return ink('cap', far < 1.5 ? 0 : far < 3 ? 1 : far < 4.5 ? 2 : 3); };
  rig
    .bone('hat_funnel', 'hat', [0, 8, 0], [-4, 0, -5])
    .box([-3, 8, -3], [3, 10, 3], folds)
    .box([-5, 10, -5], [5, 12, 5], { up: bowl, rest: folds })
    .box([-6, 12, -4], [-4, 14, 3], { rest: folds, up: (u, v) => ink('cap', 4 - (v % 3 === 1 ? 1 : 0)) })
    .box([4, 12, -3], [6, 13, 5], { rest: folds, up: (u, v) => ink('cap', 4 - (v % 3 === 1 ? 1 : 0)) })
    .box([-3, 12, 4], [4, 13, 6], { rest: folds, up: (u, v) => ink('cap', 4 - (u % 3 === 1 ? 1 : 0)) })
    .box([-4, 12, -6], [3, 14, -4], { rest: folds, up: (u, v) => ink('cap', 4 - (u % 3 === 1 ? 1 : 0)) });
  // Inkcap: a tall shaggy bell whose edge drips.
  const shaggy = (u, v, w, h, side) => (side === 'down' ? ink('gill', (u + v) % 2) : v === h - 1 && h > 3 ? ink('gill', 1) : v === h - 2 && h > 3 ? ink('gill', (u * 3) % 4 ? 2 : 1) : at([[1, 1, 2, 1], [5, 0, 2, 1], [3, 3, 2, 1], [6, 4, 2, 1], [0, 5]], (side === 'back' ? u + 3 : u) % 8, v) ? ink('spot', 1 + (u % 2)) : ink('cap', 3 + (patch(u, v, 15) > 0 ? 1 : 0)));
  rig
    .bone('hat_bell', 'hat', [0, 8, 0], [-2, 0, 0])
    .box([-4, 7, -4], [4, 14, 4], shaggy)
    .box([-3, 14, -3], [3, 16, 3], { down: null, rest: shaggy })
    .box([-1, 16, -1], [1, 17, 1], { down: null, rest: (u, v) => ink('spot', 1 + ((u + v) % 2)) })
    .card(0, 4, [4, -4], [7, 4], fringe([2, 0, 1, 3, 0, 1, 2, 0], 'gill', 0))
    .card(0, -4, [4, -4], [7, 4], fringe([0, 1, 3, 0, 2, 0, 1, 1], 'gill', 0))
    .card(2, -4, [-4, 4], [4, 7], fringe([1, 3, 0, 1, 2, 0, 3, 1], 'gill', 0));
  // Glowcap: walks in front and carries the light.
  rig
    .bone('hat_lamp', 'hat', [0, 8, 0], [2, 0, -3])
    .box([-5, 8, -5], [5, 11, 5], hat([[1, 2, 2, 2], [7, 7, 2, 1], [6, 1]], [[1, 0, 2, 1], [6, 1]], { seed: 17, glow: 15 }))
    .box([-3, 11, -3], [3, 13, 3], { down: null, rest: hat([[1, 1, 2, 1], [4, 4]], [[3, 0]], { seed: 18, glow: 15 }) })
    .box([-1, 13, -1], [1, 14, 1], { down: null, rest: (u, v) => ink('spot', 2, 6) });
  return rig;
}

/* --------------------------------------------------------------- clips */

const STEP = 0.05;
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
const over = (t, from, to) => smooth((t - from) / (to - from));

/** A pose from a few numbers. `down` is how far it hides under its hat, `arms` how high they are, both 0 to 1. */
function posed({ step = 0, lift = 0, lean = 0, tilt = 0, spin = 0, nod = 0, roll = 0, arms = 0, wag = 0, down = 0, squash = 0, shut = 0, hop = 0 }) {
  return {
    turn: {
      root: [0, spin, 0],
      body: [lean, 0, tilt],
      leg_l: [step * 38, 0, 0],
      leg_r: [step * -38, 0, 0],
      arm_l: [step * -30 + wag * 8, 0, arms * 125 + wag * 10],
      arm_r: [step * 30 + wag * 8, 0, arms * -125 + wag * 10],
      hat: [nod, 0, roll],
    },
    size: {
      leg_l: [1 - down * 0.9, 1 - down * 0.9, 1 - down * 0.9],
      leg_r: [1 - down * 0.9, 1 - down * 0.9, 1 - down * 0.9],
      body: [1 + squash * 0.12 - down * 0.12, 1 - squash * 0.16, 1 + squash * 0.12 - down * 0.12],
      arm_l: [1 - down * 0.95, 1 - down * 0.95, 1 - down * 0.95],
      arm_r: [1 - down * 0.95, 1 - down * 0.95, 1 - down * 0.95],
      eye_l: [1, shut > 0.5 ? 0 : 1, 1],
      eye_r: [1, shut > 0.5 ? 0 : 1, 1],
      lid_l: [1, shut > 0.5 ? 1 : 0, 1],
      lid_r: [1, shut > 0.5 ? 1 : 0, 1],
    },
    move: {
      root: [0, hop, 0],
      body: [0, lift - down * 2, 0],
      // The body stays a stem under the hat. Any lower, and the head comes out through the flat ones.
      hat: [0, -down * 3, 0],
    },
  };
}
const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
const blink = (t, ...at) => (at.some((a) => t >= a && t < a + 0.15) ? 1 : 0);
const CLIPS = {
  idle: film(5, true, (t) => ({
    tilt: wave(t, 2.5) * 2.5,
    roll: wave(t, 2.5, 0.12) * 4,
    nod: 5 * (over(t, 3, 3.3) - over(t, 3.9, 4.3)),
    wag: wave(t, 1.25) * 0.7,
    squash: 0.25 * wave(t, 2.5, 0.25),
    shut: blink(t, 1.2, 1.5, 4.4),
  })),
  // It waddles, and the hat comes a moment later.
  walk: film(0.8, true, (t) => ({ step: wave(t, 0.8), tilt: wave(t, 0.8, 0.25) * 7, roll: wave(t, 0.8, 0.4) * 6, lift: Math.abs(wave(t, 0.8)) * 0.8, lean: 4, arms: 0.12 })),
  hide: film(1, false, (t) => ({
    hop: 1.6 * (over(t, 0, 0.1) - over(t, 0.1, 0.22)),
    arms: 0.5 * (over(t, 0, 0.1) - over(t, 0.15, 0.3)),
    down: over(t, 0.18, 0.4),
    squash: over(t, 0.2, 0.36) - 0.6 * over(t, 0.4, 0.6),
    roll: 5 * wave(t, 0.3) * (over(t, 0.4, 0.5) - over(t, 0.5, 0.95)),
    shut: t > 0.2 ? 1 : 0,
  })),
  // The round dance: two hops to the side, arms up, and a turn.
  dance: film(1.6, true, (t) => {
    const beat = (t % 0.4) / 0.4;
    const side = Math.floor(t / 0.4) % 2 ? 1 : -1;
    return { hop: Math.sin(beat * Math.PI) * 2.4, squash: Math.max(0, 0.6 - beat * 3) + Math.max(0, beat * 4 - 3.4), tilt: side * Math.sin(beat * Math.PI) * 10, roll: -side * Math.sin(beat * Math.PI) * 9, arms: 0.75 + 0.25 * wave(t, 0.8), step: side * Math.sin(beat * Math.PI) * 0.5, spin: 360 * over(t, 0.85, 1.55) };
  }),
  sneeze: film(1.8, false, (t) => ({
    lean: -14 * (over(t, 0.2, 0.9) - over(t, 0.95, 1.05)) + 24 * (over(t, 0.95, 1.05) - over(t, 1.15, 1.6)),
    nod: -12 * (over(t, 0.3, 0.9) - over(t, 0.95, 1.05)) + 16 * (over(t, 0.95, 1.05) - over(t, 1.15, 1.5)),
    arms: 0.4 * (over(t, 0.3, 0.9) - over(t, 1.2, 1.6)),
    hop: 1.2 * (over(t, 0.95, 1.02) - over(t, 1.02, 1.15)),
    shut: t > 0.45 && t < 1.35 ? 1 : 0,
  })),
};

const rig = capling();
for (const place of places)
  save({
    id: 'capling',
    rig,
    skins,
    clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])),
    options: Object.fromEntries(Object.values(HATS).map((name) => [name.slice(4), [name]])),
    code: new URL('src/models/', place),
    assets: new URL('assets/deepwild/', place),
    source: 'design/mushroom-halls/capling.mjs',
  });
spawnEgg('capling', ['#5a1214', '#c32826', '#ec5a48', '#f4ecd8']);
