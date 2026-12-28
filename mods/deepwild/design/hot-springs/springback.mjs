// The Springback: a lizard that carries a hot spring. Three basins of travertine step down its back, and its hide runs
// through the rings of a pool, from rust at the head to scalding blue at the tail. Every pixel is a sixteenth of a block.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { Rig, clamp, clip, hash, ink, patch, put, ramps, save } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

const dist = new URL('../../../../dist/hot-springs/', import.meta.url);

/* ------------------------------------------------------------- palettes */

const FACE = { eye: '15121a 2c2733 f7f8ec', iris: 'a9561a e2932f ffcf68', mouth: '4b1d1f 8c3a44 d0707a', vent: '3a1710 b4501d ffb347', blush: 'e58a5a f2a878' };
const SKINS = {
  default: {},
  // Springs with purple mats.
  dusk: {
    rust: '451a35 662849 8b3a5d b05272 cd7489 e6a1a8',
    ochre: '6e2f33 944540 b9614f d68365 eba985 f8cfae',
    algae: '6b4a26 8f6a33 b28c47 cfac63 e4ca88 f3e4b3',
    azure: '173f52 1f6470 2f8b8d 56b1a6 93d6c1 d3f3e2',
    iris: '6d3a86 a667b8 dca6e2',
    blush: 'd98a8d e6a8a4',
  },
  // Out in the cold: the basins freeze over and the colour drains out of the hide.
  cold: {
    rust: '3e3b46 565462 71717f 8f919d afb2ba d0d4d8',
    ochre: '46444c 605f69 7c7d88 9a9ca5 b8bcc2 d7dbde',
    algae: '424a50 5b656c 77838a 96a2a8 b4bfc3 d5dcde',
    crust: '5c6672 808c98 a5b1bb c6d0d7 e2e9ed f9fcfd',
    azure: '30465c 45617a 5f8098 82a2b5 aac4d1 d6e6ec',
    belly: '6d6f7a 8f929c b0b4bb d0d4d8 e9ecee',
    water: '7595ab 93b2c4 b0cbd8 cbdfe7 e2eff3 fbfeff',
    vent: '23262e 3b404b 5a6270',
    iris: '55606c 818d99 b1bcc5',
    blush: '9396a2 a3a7b1',
  },
};
const skins = Object.fromEntries(
  Object.entries(SKINS).map(([name, skin]) => [name, Object.assign(ramps({ ...COMMON, ...FACE, ...skin }), { dull: name === 'cold' })]),
);
/** Light levels of the water, the tip of the tail and the vent. */
const GLOW = { water: 9, tail: 7, vent: 12 };

/* ------------------------------------------------------------- pictures */

const SHADE = { up: 1, down: -1, left: 0, right: 0, front: 0, back: -1 };
// Where a ring ends, on the way from the nose to the tail.
const ENDS = [['rust', 3], ['ochre', -3], ['algae', -10], ['crust', -15.5], ['azure', -99]];
/** The hide. The rings meet in teeth, the flanks have a row of pale scales, and the belly is cream. */
const hide = (middle, seed) => (u, v, w, h, side, [x, y, z]) => {
  const tooth = hash(Math.floor(x), Math.floor(y), 3) * 2.6 - 1.3;
  const [ring] = ENDS.find(([, end]) => z + tooth > end);
  if (side === 'down') return ink('belly', 1 + (patch(u, v, seed) > 0 ? 1 : 0));
  const flank = side === 'left' || side === 'right';
  if (flank && h > 2 && v === h - 1) return ink('belly', 2);
  const scale = flank && v === 1 && Math.floor(z) % 3 === 0;
  const step = middle + SHADE[side] + (patch(u, v, seed) < 0 ? -1 : 0) + (scale ? 2 : 0) - (flank && v === h - 2 ? 1 : 0);
  return ink(ring, step, ring === 'azure' ? GLOW.tail : 0);
};

/** Travertine: thin layers on the sides with a few stains, a pale edge on top. */
const crust = (seed) => (u, v, w, h, side, [x, y, z]) => {
  if (side === 'up') return ink('crust', 4 + (patch(u, v, seed) > 0 ? 1 : 0));
  const layer = ink('crust', (Math.floor(y) % 2 ? 4 : 3) - (side === 'back' || side === 'down' ? 1 : 0));
  return v === h - 1 && h > 1 && hash(Math.floor(x), Math.floor(z), seed) > 0.7 ? ink('ochre', 4) : layer;
};
/** The floor of a basin that was emptied: a rusty ring around bare white. */
const floor = (u, v, w, h) => {
  const edge = Math.min(u, v, w - 1 - u, h - 1 - v);
  return edge === 0 ? ink('crust', 4) : edge === 1 ? ink('rust', 3) : ink('ochre', 3);
};
/** Water that is deep in the middle, with a few glints. */
const pool = (seed) => (u, v, w, h) => {
  const edge = Math.min(u, v, w - 1 - u, h - 1 - v);
  const glint = hash(u, v, seed) > 0.86;
  return ink('water', glint ? 5 : edge === 0 ? 3 : 2, GLOW.water);
};
/** Drips of travertine under a lip. Each number is how long a column is. */
const drips = (long) => (u, v) => {
  const n = long[u];
  if (v >= n) return null;
  return v === n - 1 && n > 2 ? ink('rust', 4) : ink('crust', v === 0 ? 4 : 3);
};
/** Water that runs over a lip. */
const spill = (seed) => (u, v, w, h) => (v === h - 1 && u % 2 ? null : ink('water', 3 + (hash(u, v, seed) > 0.55 ? 1 : 0) + (v === 0 ? 1 : 0), GLOW.water));
/** A little geyser of travertine, with a few rusty runs under its mouth. */
const cone = (u, v, w, h, side) => {
  if (side === 'up') return u === 1 && v === 1 ? ink('vent', 2, GLOW.vent) : ink('crust', (u + v) % 2 ? 5 : 4);
  return (u + side.length) % 3 === 0 ? ink('rust', 4) : ink('crust', v ? 3 : 5);
};

// The face from the front, and the side of the head from the back to the front. Digits are steps of rust, `b` is a blush.
const BROW = ['44444444', '34444443', '33444433', '33333333', '33333333'];
const CHEEK = ['444444', '344444', '3433bb', '3244bb', '332222'];
const NOSE = ['555555', '244442', '422224'];
const drawn = (rows) => (u, v) => {
  const c = rows[v][u];
  return c === 'b' ? ink('blush', v % 2) : ink('rust', +c);
};
/** The head, with freckles and a pale mark between the eyes. */
const skull = (u, v, w, h, side, [x]) => {
  if (side === 'left' || side === 'right') return drawn(CHEEK)(u, v);
  if (side === 'down') return ink('mouth', 0);
  if (side !== 'up') return drawn(BROW)(u, v);
  if (Math.abs(x) < 1 && v > 2) return ink('ochre', v === h - 1 ? 5 : 4);
  return ink('rust', hash(Math.floor(Math.abs(x)), v, 24) > 0.78 ? 3 : 4);
};
const snout = (u, v, w, h, side, [x]) => {
  if (side === 'up') return Math.abs(x) < 1 ? ink('ochre', 5) : ink('rust', v === h - 1 && Math.abs(x) < 2 ? 1 : 5);
  if (side === 'front') return drawn(NOSE)(u, v);
  return ink('rust', [4, 4, 2][v]);
};
const jaw = (u, v, w, h, side) => (side === 'up' ? ink('mouth', 1) : side === 'down' ? ink('belly', 2) : ink('rust', side === 'front' ? 5 : 4));

/** An eyeball. The dark part runs around the outer corner, so it looks forward and out. */
const eyeball = (out) => (u, v, w, h, side) => {
  // Columns from the inner edge of the front around that corner.
  const k = side === 'front' ? (out > 0 ? u : 2 - u) : side === (out > 0 ? 'left' : 'right') ? 5 - u : -1;
  if (k < 0 || k > 4) return ink('rust', side === 'up' ? 5 : side === 'down' ? 1 : 4 - (v >> 1));
  if (v === 0 && k === 1) return ink('eye', 2);
  return v === 2 && k > 0 && k < 4 ? ink('iris', k === 2 ? 1 : 0) : ink('eye', v === 1 && k === 4 ? 1 : 0);
};
const lid = (u, v, w, h, side) => ink('rust', side === 'up' ? 5 : v === h - 1 ? 1 : 4);

const limb = (ramp, seed) => (u, v, w, h, side) => ink(ramp, 3 + SHADE[side] + (patch(u, v, seed) < 0 ? -1 : 0));
/** Feet that were dipped in travertine. */
const foot = (u, v, w, h, side) => ink('crust', side === 'up' ? 4 + (patch(u, v, 17) > 0 ? 1 : 0) : side === 'down' ? 2 : 3);
const toe = (u, v, w, h, side) => ink('crust', side === 'up' ? 5 : 4);
const nub = (u, v, w, h, side) => ink('crust', side === 'up' ? 5 : 4 - v);

/* --------------------------------------------------------------- bones */

const NECK = [0, 5, 5];
const TAIL = [[0, 5, -6], [0, 4, -11], [0, 3.5, -16]];
const LEGS = { fl: [1, 3], fr: [-1, 3], hl: [1, -4], hr: [-1, -4] };

function springback() {
  const rig = new Rig();
  rig
    .bone('body', null, [0, 4, 0])
    .box([-4, 2, -6], [4, 7, 5], hide(3, 1))
    .box([-3, 3, 5], [3, 7, 7], { back: null, rest: hide(3, 2) });

  // The head, with a jaw that opens and lids that close.
  rig
    .bone('head', 'body', NECK)
    .box([-4, 5, 6], [4, 10, 12], skull)
    .box([-1, 10, 7], [1, 11, 9], { down: null, rest: nub })
    .box([-3, 5, 12], [3, 8, 14], { back: null, rest: snout });
  rig.bone('jaw', 'head', [0, 5, 7]).box([-4, 4, 6], [4, 5, 12], jaw).box([-3, 4, 12], [3, 5, 14], { back: null, rest: jaw });
  rig.bone('tongue', 'head', [0, 5, 13]).box([-0.5, 5, 13], [0.5, 5.3, 18], () => ink('mouth', 2));
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const across = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const [a, b] = across(2.5, 5.5);
    rig.bone('eye_' + name, 'head', [s * 4, 9.5, 9.5]).box([a, 8, 8.5], [b, 11, 11.5], eyeball(s));
    rig.bone('lid_' + name, 'head', [s * 4, 11.1, 10]).box([a - 0.1, 8.1, 8.4], [b + 0.1, 11.1, 11.6], { down: null, rest: lid });
  }

  // Legs that stand out to the sides: a hip that climbs the flank, a thigh, a shin and a flat foot.
  for (const [name, [s, z]] of Object.entries(LEGS)) {
    const ramp = name[0] === 'f' ? 'rust' : 'ochre';
    const across = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const part = (x, y, d, paint) => {
      const [a, b] = across(...x);
      return leg.box([a, y[0], z + d[0]], [b, y[1], z + d[1]], paint);
    };
    const leg = rig.bone('leg_' + name, 'body', [s * 4, 4, z]);
    part([3, 5.4], [2.6, 5.9], [-2, 2], limb(ramp, 13));
    part([3, 7], [3, 5], [-1.5, 1.5], limb(ramp, 11));
    part([5, 7], [1, 3], [-1, 1], limb(ramp, 12));
    part([4.5, 7.5], [0, 1], [-1, 2], foot);
    for (const at of [4.5, 6.5]) part([at, at + 1], [0, 1], [2, 3], { back: null, rest: toe });
  }

  rig.bone('tail', 'body', TAIL[0]).box([-3, 2, -11], [3, 6, -6], { front: null, rest: hide(3, 13) });
  rig
    .bone('tail1', 'tail', TAIL[1])
    .box([-2, 2, -16], [2, 5, -11], { front: null, rest: hide(3, 14) })
    .box([-1, 5, -14], [1, 6, -12], { down: null, rest: nub });
  rig
    .bone('tail2', 'tail1', TAIL[2])
    .box([-1.5, 2, -21], [1.5, 5, -16], { front: null, rest: hide(3, 15) })
    .box([-0.5, 5, -19], [0.5, 6, -17], { down: null, rest: nub });
  rig.bone('tail3', 'tail2', [0, 3.5, -21]).box([-1, 2.5, -26], [1, 4.5, -21], { front: null, rest: hide(4, 16) });

  // The spring. A basin is a base, a rim that leaves out its corners, and water a little below the rim.
  const basin = (name, [x0, x1], [z0, z1], [low, top], seed) => {
    rig
      .bone(name, 'body', [(x0 + x1) / 2, low, (z0 + z1) / 2])
      .box([x0, low, z0], [x1, top - 1, z1], { up: floor, down: crust(seed), rest: crust(seed) })
      .box([x0 + 1, top - 1, z0], [x1 - 1, top, z0 + 1], crust(seed + 1))
      .box([x0 + 1, top - 1, z1 - 1], [x1 - 1, top, z1], crust(seed + 2))
      .box([x0, top - 1, z0 + 1], [x0 + 1, top, z1 - 1], crust(seed + 3))
      .box([x1 - 1, top - 1, z0 + 1], [x1, top, z1 - 1], crust(seed + 4));
    rig.bone('water_' + name, name, [0, top - 1, 0]).box([x0 + 1, top - 1, z0 + 1], [x1 - 1, top - 0.4, z1 - 1], { up: pool(seed), rest: null });
  };
  basin('high', [-4, 4], [0, 6], [7, 11], 40);
  basin('mid', [-5, 3], [-5, 0], [6, 9], 50);
  basin('low', [-3, 5], [-9, -5], [5, 7], 60);
  rig
    .bone('drips', 'body', [0, 7, 0])
    .card(0, 4.06, [3, 0], [7, 6], drips([1, 3, 2, 1, 4, 2]))
    .card(0, -4.06, [4, 0], [7, 6], drips([2, 1, 3, 1, 2, 1]))
    .card(0, -5.06, [3, -5], [6, 0], drips([2, 1, 3, 1, 2]))
    .card(0, 5.06, [2, -9], [5, -5], drips([1, 3, 2, 1]));
  rig
    .bone('spill', 'body', [0, 9, 0])
    .card(2, -0.08, [-3, 8], [0, 11], spill(81))
    .card(2, -5.08, [0, 6], [2, 9], spill(82));
  // The vent that steams.
  rig
    .bone('vent', 'high', [2.5, 10, 4])
    .box([1, 10, 2], [5, 11, 6], crust(75))
    .box([1.5, 11, 2.5], [4.5, 13, 5.5], { down: null, rest: cone });
  return rig;
}

/* --------------------------------------------------------------- clips */

const STEP = 0.05;
const wave = (t, period, late = 0) => Math.sin((t / period - late) * 2 * Math.PI);
const smooth = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
/** 0 before `from`, 1 after `to`. */
const over = (t, from, to) => smooth((t - from) / (to - from));
/** Up and down again. */
const bump = (t, from, to) => over(t, from, (from + to) / 2) - over(t, (from + to) / 2, to);

/**
 * A pose from a few numbers. `low` is how far the belly sinks, `lift` and `swing` move the legs in the order of LEGS,
 * `shut` closes the eyes, `curve` bends the whole animal sideways and `tail` its tail alone,
 * `reach` lunges forward and `swell` blows up the vent.
 */
function posed({ low = 0, tall = 0, lift = [0, 0, 0, 0], swing = [0, 0, 0, 0], splay = 0, shut = [0, 0], curve = 0, tail = [0, 0, 0], raise = 0, look = 0, nod = 0, tilt = 0, roll = 0, lick = 0, gape = 0, breath = 0, slosh = 0, reach = 0, swell = 0 }) {
  const turn = {
    body: [0, curve * 5, roll],
    head: [nod, look - curve * 9, tilt - roll * 0.6],
    jaw: [gape * 22, 0, 0],
    tail: [raise * 0.5, curve * -14 + tail[0], roll * -0.5],
    tail1: [raise * 0.8, curve * -16 + tail[1], 0],
    tail2: [raise, curve * -18 + tail[2], 0],
    tail3: [raise * 0.8, curve * -16 + tail[2] * 1.2, 0],
  };
  const move = { body: [0, tall - low + breath * 0.15, 0], head: [0, 0, reach * 0.3] };
  move.body[2] = reach;
  const long = Math.max(0.02, lick);
  const size = { tongue: [lick > 0.01 ? 1 : 0.02, 1, long], vent: [1 + swell, 1 + swell * 0.6, 1 + swell] };
  Object.entries(LEGS).forEach(([name, [s, z]], i) => {
    const front = z > 0 ? 1 : -1;
    // A leg swings around the hip and lifts sideways; when the belly sinks it slides out.
    turn['leg_' + name] = [0, swing[i] * -s + front * splay * -24 * s, s * (lift[i] * 26 + low * 7) - roll * 0.8];
    // The feet stay where they are while the body lunges.
    move['leg_' + name] = [0, low * 0.8 - tall * 0.6 + lift[i] * 0.6, reach * -0.9];
  });
  // An open lid is a thin plate inside the eyeball.
  for (const [i, name] of ['l', 'r'].entries()) {
    const some = over(shut[i], 0.02, 0.1);
    size['lid_' + name] = [0.8 + 0.2 * some, Math.max(0.03, shut[i]), 0.8 + 0.2 * some];
    move['lid_' + name] = [0, 0.5 * (some - 1), 0];
  }
  for (const [i, name] of ['high', 'mid', 'low'].entries()) turn['water_' + name] = [slosh * 3 * (i % 2 ? -1 : 1), 0, slosh * 5];
  return { turn, move, size };
}
const film = (seconds, loop, pose) => (rig) => {
  const n = Math.round(seconds / STEP);
  return clip(rig, loop, Array.from({ length: n + 1 }, (_, i) => [+(i * STEP).toFixed(3), posed(pose(i * STEP))]));
};
const blink = (t, at) => bump(t, at, at + 0.3);

const CLIPS = {
  idle: film(6, true, (t) => {
    const look = 22 * (over(t, 1.2, 1.5) - over(t, 2.4, 2.8)) - 18 * (over(t, 3.6, 3.9) - over(t, 5, 5.4));
    return {
      look,
      tilt: look * 0.25,
      shut: [blink(t, 0.6) + blink(t, 3.1), blink(t, 0.6) + blink(t, 4.4)],
      lick: bump(t, 1.7, 1.95) + bump(t, 2, 2.25),
      breath: wave(t, 2),
      tail: [wave(t, 6) * 4, wave(t, 6, 0.1) * 7, wave(t, 3, 0.2) * 9],
    };
  }),
  // Opposite legs go together and the spine bends towards the pair on the ground.
  walk: film(0.8, true, (t) => {
    const p = [0, 0.5, 0.5, 0];
    return {
      curve: wave(t, 0.8),
      swing: p.map((late) => wave(t, 0.8, late + 0.25) * 26),
      lift: p.map((late) => Math.max(0, wave(t, 0.8, late))),
      tail: [0, wave(t, 0.8, 0.15) * 6, wave(t, 0.8, 0.3) * 12],
      raise: 4,
      breath: Math.abs(wave(t, 0.8)),
      slosh: wave(t, 0.8, 0.1) * 0.6,
    };
  }),
  // The ground is too hot: two feet up, then the other two.
  dance: film(1.6, true, (t) => {
    const a = over(t, 0, 0.15) - over(t, 0.65, 0.8);
    const b = over(t, 0.8, 0.95) - over(t, 1.45, 1.6);
    const shiver = wave(t, 0.2) * (a + b);
    return {
      tall: 1.2 + 0.3 * (a + b),
      lift: [a * 1.5 + a * shiver * 0.2, b * 1.5 + b * shiver * 0.2, b * 1.5, a * 1.5],
      roll: (b - a) * 4,
      curve: (a - b) * 0.5,
      raise: 16 + shiver * 2,
      nod: -10,
      tilt: (a - b) * 6,
      tail: [0, (a - b) * 8, (a - b) * 14],
      slosh: (a - b) * 0.8,
    };
  }),
  // Flat on warm stone with its eyes shut. Only the tip of the tail is awake.
  bask: film(6, true, (t) => ({
    low: 2 + wave(t, 3) * 0.08,
    splay: 1,
    shut: [1 - 0.55 * bump(t, 3.4, 4.6), 1],
    nod: 3 + wave(t, 3) * 1.2,
    look: 6,
    tilt: 4,
    breath: wave(t, 3) * 1.6,
    curve: 0.7,
    tail: [6, 10, 14 + wave(t, 2) * 14 * bump(t, 0.4, 5.6)],
  })),
  // Afloat, with its chin up.
  soak: film(4, true, (t) => ({
    low: 2.5 + wave(t, 4) * 0.5,
    splay: 0.6,
    swing: [wave(t, 2) * 10, wave(t, 2, 0.5) * 10, wave(t, 2, 0.4) * 16, wave(t, 2, 0.9) * 16],
    lift: [0.3, 0.3, 0.2, 0.2],
    nod: -12 + wave(t, 4, 0.1) * 2,
    shut: [0.55, 0.55],
    curve: wave(t, 4) * 0.4,
    tail: [wave(t, 4, 0.1) * 8, wave(t, 4, 0.2) * 12, wave(t, 4, 0.3) * 16],
    raise: 3,
  })),
  // Snow and water fly off, from the head to the tail.
  shake: film(1.2, false, (t) => {
    const go = (from, to) => over(t, from, from + 0.12) * (1 - over(t, to - 0.25, to));
    return {
      roll: wave(t, 0.16) * 7 * go(0.12, 0.95),
      look: wave(t, 0.16, 0.2) * 20 * go(0, 0.8),
      shut: [go(0, 1), go(0, 1)],
      tall: 0.6 * go(0, 1.1),
      tail: [wave(t, 0.16, 0.3) * 8 * go(0.2, 1.05), wave(t, 0.16, 0.45) * 14 * go(0.25, 1.1), wave(t, 0.16, 0.6) * 22 * go(0.3, 1.2)],
      slosh: wave(t, 0.16) * go(0.1, 0.95),
    };
  }),
  // Somebody fills a bottle from its back.
  scoop: film(1.2, false, (t) => ({
    low: 1.2 * (over(t, 0, 0.15) - over(t, 0.8, 1.15)),
    look: 34 * (over(t, 0.2, 0.45) - over(t, 0.85, 1.15)),
    tilt: 10 * (over(t, 0.2, 0.45) - over(t, 0.85, 1.15)),
    shut: [0, 0.5 * bump(t, 0.5, 0.9)],
    slosh: wave(t, 0.4) * 1.6 * (1 - over(t, 0.2, 1)),
    raise: 8 * bump(t, 0, 0.5),
  })),
  // A quick bite: back, then forward with the mouth open.
  attack: film(0.7, false, (t) => ({
    low: 0.8 * bump(t, 0, 0.35),
    reach: -1.5 * bump(t, 0, 0.3) + 3.5 * bump(t, 0.18, 0.6),
    gape: 1.6 * bump(t, 0.12, 0.42),
    nod: -14 * bump(t, 0.08, 0.5),
    shut: [0.4 * bump(t, 0.2, 0.6), 0.4 * bump(t, 0.2, 0.6)],
    raise: 14 * bump(t, 0.05, 0.6),
    slosh: wave(t, 0.35) * (1 - over(t, 0.3, 0.7)),
  })),
  // It crouches, the vent swells, and a gulp of boiling water flies out of it.
  throw: film(1.5, false, (t) => ({
    low: 2 * (over(t, 0, 0.5) - over(t, 0.7, 0.85)),
    tall: 1.4 * bump(t, 0.72, 1.2),
    swell: 0.35 * (over(t, 0.15, 0.7) - over(t, 0.72, 0.8)) - 0.3 * bump(t, 0.74, 1.1),
    nod: 5 * (over(t, 0, 0.5) - over(t, 0.7, 0.9)) - 10 * bump(t, 0.72, 1.3),
    shut: [0.6 * bump(t, 0.4, 1), 0.6 * bump(t, 0.4, 1)],
    roll: wave(t, 0.12) * 1.5 * (over(t, 0.3, 0.6) - over(t, 0.7, 0.8)),
    raise: 18 * bump(t, 0.6, 1.4),
    slosh: wave(t, 0.4) * (over(t, 0.7, 0.8) - over(t, 0.9, 1.45)),
  })),
  // Too cold to move: curled up, shivering now and then.
  curl: film(4, true, (t) => {
    const shiver = wave(t, 0.1) * bump(t, 1.4, 2.4);
    return {
      low: 2,
      splay: -0.4,
      shut: [1, 1],
      curve: 1.6 + shiver * 0.04,
      look: -30,
      nod: 3,
      tail: [-22, -34, -38],
      roll: shiver * 0.8,
      breath: wave(t, 4),
    };
  }),
};

const rig = springback();
const clips = Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)]));
const model = { rig, skins, options: { water: ['water_high', 'water_mid', 'water_low', 'spill'] }, source: 'mods/deepwild/design/hot-springs/springback.mjs' };
// For the preview.
save({ ...model, id: 'springback', clips, code: new URL('src/models/', dist), assets: new URL('assets/deepwild/', dist) });
// In the game it belongs to Friends & Foes and keeps the id of the salamander it replaced. A mob in water plays `swim`.
const { soak: swim, ...rest } = clips;
const mod = new URL('../../../friendsandfoes/mod/', import.meta.url);
save({ ...model, id: 'sulfur_salamander', clips: { ...rest, swim }, code: new URL('src/models/', mod), assets: new URL('assets/friendsandfoes/', mod) });

// Its spawn egg: the rings of its hide around a basin of water, and its two eyes.
const EGG = [
  '................',
  '......CCCC......',
  '.....CWWWWC.....',
  '....CcwwwwcC....',
  '....OCCCCCCo....',
  '...OrRRRRRRro...',
  '...RKiRRRRiKr...',
  '..RrKKRRRRKKrr..',
  '..RRRRRRRRRRrr..',
  '..YRYYRYYRYYRy..',
  '..GYGGYGGGYGGg..',
  '..GGGGGGGGGGgg..',
  '..CGCCCGCCGCCc..',
  '...ACCACCCACa...',
  '....AAAAAAaa....',
  '................',
];
const EGG_INKS = { C: ['crust', 4], c: ['crust', 2], W: ['water', 4], w: ['water', 2], O: ['rust', 4], o: ['rust', 1], R: ['rust', 3], r: ['rust', 2], K: ['eye', 0], i: ['eye', 2], Y: ['ochre', 3], y: ['ochre', 1], G: ['algae', 3], g: ['algae', 1], A: ['azure', 3], a: ['azure', 1] };
const egg = Buffer.alloc(16 * 16 * 4);
EGG.forEach((row, y) =>
  [...row].forEach((c, x) => {
    if (c === '.') return;
    const [ramp, step] = EGG_INKS[c];
    egg.writeUInt32BE(skins.default[ramp][step] * 256 + 255, (y * 16 + x) * 4);
  }),
);
put(new URL('assets/friendsandfoes/', mod), 'textures/item/sulfur_salamander_spawn_egg.png', encodePng(16, 16, egg));
