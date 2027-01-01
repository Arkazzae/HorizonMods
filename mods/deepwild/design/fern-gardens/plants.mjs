// The plants of Fern Gardens: textures, block models, block definitions and icons, all drawn by this script.
// One pixel is one sixteenth of a block everywhere, also on leaves that bend.
import assert from 'node:assert/strict';
import { mkdirSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { clamp, fromRows, hash, ink, put, ramps } from '../../../../shared/mobs/rig.mjs';

const mod = new URL('../../mod/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
// The last six come from tree-fern.mjs.
export const PLANTS = ['river_fern', 'glowcaps', 'lamp_plant', 'glowing_vines', 'willow_leaves', 'willow_fronds', 'blooming_azalea_leaves', 'tree_fern_log', 'stripped_tree_fern_log', 'tree_fern_leaves', 'tree_fern_fronds', 'fiddleheads', 'rock_fern'];
// Files of an earlier version would stay in the package.
for (const dir of ['blockstates/', 'items/', 'models/block/', 'models/item/', 'textures/block/', 'textures/item/']) {
  mkdirSync(new URL(dir, assets), { recursive: true });
  for (const file of readdirSync(new URL(dir, assets)))
    if (PLANTS.some((id) => file.startsWith(id))) rmSync(new URL(dir + file, assets));
}
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');

/** The greens keep to the hue of moss and azaleas, in their shadows too. */
const INK = ramps({
  fern: '22371f 31501f 436825 5a802c 77973a 96ad4b b4c466',
  leaf: '243b26 33532b 477031 638a38 87a544 b1bf5c',
  stalk: '33502b 4b6d33 6f8f40 9db355',
  amber: '9c451c cb6a20 ec922e fbbb4a ffdd7e fff5c4',
  cap: '0f4a4d 176468 218587 37a9a2 6fcfc0 b9f3df',
  stem: '55786c 7d9f8d a9c5ac d3e4c6',
  bell: '1f8279 36ad9e 63d6c0 a5efdb e2fff6',
  willow: '263f2a 335830 456f34 5f8839 7ea142 a2b652 c8d27c',
  azalea: '2f3f1c 425624 566f2a 6b8a30 86a53c',
  bloom: '83327f b04aa5 d76fc4 f09adb ffd3f0',
  bark: '2a1f19 3c2c21 52402d 6b5439 866c48 a08659',
  heart: '6b4a31 8a6541 a17c50 b18c5d bf9c6c cdae7f',
});

/* ------------------------------------------------------------ textures */

/** A square texture that takes pictures of any size. `draw` gives an ink or null for the pixel (u, v), v down. */
export class Sheet {
  constructor(name, size = 16) {
    Object.assign(this, { name, size, px: Buffer.alloc(size * size * 4), used: new Uint8Array(size * size) });
  }
  add(w, h, draw) {
    const { size, used } = this;
    for (let y = 0; y + h <= size; y++)
      next: for (let x = 0; x + w <= size; x++) {
        for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) if (used[(y + v) * size + x + u]) continue next;
        for (let v = 0; v < h; v++)
          for (let u = 0; u < w; u++) {
            const at = (y + v) * size + x + u;
            used[at] = 1;
            const c = draw(u, v, w, h);
            if (c) this.px.writeUInt32BE(INK[c.ramp][clamp(c.step, 0, INK[c.ramp].length - 1)] * 256 + 255, at * 4);
          }
        return { sheet: this, x, y, w, h };
      }
    throw Error(this.name + ' is full');
  }
  save(folder = 'block') {
    put(assets, `textures/${folder}/${this.name}.png`, encodePng(this.size, this.size, this.px));
  }
}
/** Lets a drawing set pixels in any order, `wrap` makes it repeat. */
export const canvas = (w, h, paint, wrap = false) => {
  const px = new Map();
  paint((x, y, ramp, step) => {
    if (wrap) [x, y] = [((x % w) + w) % w, ((y % h) + h) % h];
    if (x >= 0 && y >= 0 && x < w && y < h) px.set(y * w + x, ramp && ink(ramp, step));
  });
  return (u, v) => px.get(v * w + u) ?? null;
};

/* -------------------------------------------------------------- models */

const RAD = Math.PI / 180;
const times = (a, b) => a.map((row) => [0, 1, 2].map((c) => row.reduce((sum, v, k) => sum + v * b[k][c], 0)));
const turnX = (d, s = Math.sin(d * RAD), c = Math.cos(d * RAD)) => [[1, 0, 0], [0, c, -s], [0, s, c]];
export const turnY = (d, s = Math.sin(d * RAD), c = Math.cos(d * RAD)) => [[c, 0, s], [0, 1, 0], [-s, 0, c]];
const STILL = turnX(0);
/** Something that looks towards `yaw` and leans that way by `lean` degrees. */
export const leaning = (yaw, lean) => times(turnY(yaw), turnX(lean));
export const go = (at, m, p) => at.map((v, i) => v + m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2]);
/** The angles of the model format for a matrix: x first, then y, then z. */
const angles = (m) => ({
  x: Math.atan2(m[2][1], m[2][2]) / RAD,
  y: Math.asin(clamp(-m[2][0], -1, 1)) / RAD,
  z: Math.atan2(m[1][0], m[0][0]) / RAD,
});
const round = (v) => +v.toFixed(3) + 0;

/** Cards and boxes placed by a point and a matrix. A plant can be taller than a block, `rows` cuts it into blocks. */
export class Shape {
  elements = [];
  add(at, m, from, to, faces, extra) {
    const [a, b] = [from, to].map((p) => p.map((v, i) => at[i] + v));
    const middle = go(at, m, from.map((v, i) => (v + to[i]) / 2));
    this.elements.push({ at, a, b, m, faces, extra, middle });
  }
  /** A picture that stands on `at`, its left edge `left` pixels from there. `part` cuts rows out of it, from the bottom. */
  card(at, m, pic, { left = -pic.w / 2, part = [0, pic.h], cut = [0, pic.w], glow } = {}) {
    const box = [cut[0], pic.h - part[1], cut[1], pic.h - part[0]];
    const size = [left + cut[0], left + cut[1], part[1] - part[0]];
    const faces = { south: { pic, box }, north: { pic, box: [box[2], box[1], box[0], box[3]] } };
    this.add(at, m, [size[0], 0, 0], [size[1], size[2], 0], faces, { shade_direction_override: 'up', ...(glow && { light_emission: glow }) });
  }
  /** `pics` gives a picture for up, down and side; a face without one is left out. `glow` can differ by face. */
  box(at, m, from, to, pics, glow = {}) {
    const faces = {};
    for (const side of ['up', 'down', 'north', 'south', 'west', 'east']) {
      const kind = side === 'up' || side === 'down' ? side : 'side';
      const pic = pics[kind];
      if (pic) faces[side] = { pic, box: [0, 0, pic.w, pic.h], glow: glow[kind] };
    }
    this.add(at, m, from, to, faces, {});
  }
  model(row, particle, rows = 1) {
    const names = new Map();
    const elements = this.elements
      .filter(({ middle }) => clamp(Math.floor(middle[1] / 16), 0, rows - 1) === row)
      .map(({ at, a, b, m, faces, extra }) => {
        const down = (p) => p.map((v, i) => round(i === 1 ? v - row * 16 : v));
        const [from, to] = [down(a), down(b)];
        assert([...from, ...to].every((v) => v >= -16 && v <= 32), 'a part is too far from its block');
        const turn = angles(m);
        const still = Object.values(turn).every((v) => Math.abs(v) < 0.01);
        return {
          from,
          to,
          ...(still ? {} : { rotation: { origin: down(at), x: round(turn.x), y: round(turn.y), z: round(turn.z) } }),
          ...extra,
          faces: Object.fromEntries(
            Object.entries(faces).map(([side, { pic, box, glow }]) => {
              const { name, size } = pic.sheet;
              names.set(name, 'deepwild:block/' + name);
              const uv = box.map((v, i) => round(((v + (i % 2 ? pic.y : pic.x)) * 16) / size));
              return [side, { uv, texture: '#' + name, ...(glow && { light_emission: glow }) }];
            }),
          ),
        };
      });
    return {
      ambientocclusion: false,
      textures: { particle: 'deepwild:block/' + particle, ...Object.fromEntries(names) },
      elements,
    };
  }
}

/** A leaf that bends: every step of `leans` is a stretch with its own angle, folded along the rib by `fold` degrees. */
export function bent(shape, at, yaw, leans, pic, { fold = 0, length = pic.h, skip = 0 } = {}) {
  const step = length / leans.length;
  leans.forEach((lean, i) => {
    const m = leaning(yaw, lean);
    const part = [skip + Math.round(i * step), skip + Math.round((i + 1) * step)];
    if (fold) {
      shape.card(at, times(m, turnY(-fold)), pic, { part, cut: [0, pic.w / 2] });
      shape.card(at, times(m, turnY(fold)), pic, { part, cut: [pic.w / 2, pic.w] });
    } else shape.card(at, m, pic, { part });
    at = go(at, m, [0, part[1] - part[0], 0]);
  });
  return at;
}

/* -------------------------------------------------------------- blocks */

const KINDS = {
  // Stands on any block, so the upper parts of a tall plant fall with the lower ones.
  standing: { template: 'minecraft:moss_carpet', sounds: 'minecraft:azalea' },
  flower: { template: 'minecraft:poppy', sounds: 'minecraft:azalea' },
  hanging: { template: 'minecraft:glass', sounds: 'minecraft:cave_vines' },
  leaves: { template: 'minecraft:oak_leaves', sounds: 'minecraft:azalea_leaves' },
  log: { template: 'minecraft:oak_log' },
};
const TURNS = [0, 90, 180, 270];
export const every = (models) => models.flatMap((m) => TURNS.map((y) => ({ model: 'deepwild:block/' + m, ...(y && { y }) })));

/**
 * Leaves want shears or Silk Touch, and so does a plant that breaks into `pieces`. Everything else drops itself.
 * The parts of a tall plant drop one item together. Leaves now and then drop the `young` plant they grow from.
 */
function loot(id, kind, states, pieces, most = 3, young) {
  const item = (name, more) => ({ type: 'minecraft:item', name, ...more });
  const count = (min, max) => [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min, max } }];
  const whole = item('deepwild:' + id);
  if (kind !== 'leaves' && !pieces) {
    const parts = kind === 'standing' && states?.part.filter((part) => part.endsWith('bottom'));
    const lowest = parts && {
      type: 'minecraft:any_of',
      terms: parts.map((part) => ({ type: 'minecraft:match_block', blocks: 'deepwild:' + id, state: { part } })),
    };
    return { type: 'minecraft:block', pools: [{ rolls: 1, condition: lowest || { type: 'minecraft:survives_explosion' }, entries: [whole] }] };
  }
  const cut = { type: 'minecraft:any_of', terms: ['minecraft:tool/can_shear', 'minecraft:tool/can_silk_touch'] };
  const rest = pieces
    ? item('deepwild:' + pieces, { modifier: count(1, most) })
    : item('minecraft:stick', { condition: { type: 'minecraft:random_chance', chance: 0.04 }, modifier: count(1, 2) });
  return {
    type: 'minecraft:block',
    pools: [
      { rolls: 1, entries: [{ type: 'minecraft:alternatives', children: [{ ...whole, condition: cut }, rest] }] },
      ...(young
        ? [{ rolls: 1, condition: { type: 'minecraft:all_of', terms: [{ type: 'minecraft:inverted', term: cut }, { type: 'minecraft:random_chance', chance: 0.05 }] }, entries: [item('deepwild:' + young)] }]
        : []),
    ],
  };
}
/**
 * Writes what a block needs. `states` lists its properties, `variants` names a model or a list of them for each state.
 * The item shows `icon`, the shape `item` or else the block's own model. `grows` names the states that grow on their own.
 * `shapes` replaces `box` where the outline depends on a state. Without tools it breaks into one to `most` `pieces`.
 */
export function block(id, kind, { light = 0, box = [2, 0, 2, 14, 16, 14], shapes, states, variants, icon, item, pieces, most, young, grows }) {
  const { template, sounds } = KINDS[kind];
  const [leaves, log] = ['leaves', 'log'].map((k) => kind === k);
  json(data, 'horizon/block/' + id, {
    template,
    ...(!log && { properties: { ...(!leaves && { occludes: false }), hardness: leaves ? 0.2 : 0, sounds, light, random_ticks: grows } }),
    ...(leaves && { default_state: { persistent: 'true' } }),
    ...(!leaves && !log && { shapes: shapes ?? { default: [box.map((v) => v / 16)] }, collision_shapes: { default: [] } }),
    ...(states && {
      state_properties: Object.fromEntries(
        Object.entries(states).map(([k, values]) => [k, { type: 'enum', values }]),
      ),
      default_state: Object.fromEntries(Object.entries(states).map(([k, values]) => [k, values[0]])),
    }),
  });
  json(assets, 'blockstates/' + id, { variants });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: 'deepwild:item/' + id } });
  if (icon) {
    const sheet = new Sheet(id);
    sheet.add(16, 16, icon);
    sheet.save('item');
    json(assets, 'models/item/' + id, {
      parent: 'minecraft:item/generated',
      textures: { layer0: 'deepwild:item/' + id },
    });
  } else json(assets, 'models/item/' + id, item ? { parent: 'minecraft:block/block', ...item.model(0, id) } : { parent: 'deepwild:block/' + id });
  assert(PLANTS.includes(id) && names.every((all) => all['block.deepwild.' + id]), id + ' has no name');
  json(data, 'loot_table/blocks/' + id, loot(id, kind, states, pieces, most, young));
}
export const model = (name, shape, particle, row, rows) =>
  json(assets, 'models/block/' + name, shape.model(row ?? 0, particle, rows));

export const cube = (name) =>
  json(assets, 'models/block/' + name, {
    parent: 'minecraft:block/cube_all',
    render_type: 'minecraft:cutout',
    textures: { all: 'deepwild:block/' + name },
  });

/** A model of the game with our textures. */
export const plain = (name, parent, textures) =>
  json(assets, 'models/block/' + name, {
    parent: 'minecraft:block/' + parent,
    textures: Object.fromEntries(Object.entries(textures).map(([k, v]) => [k, 'deepwild:block/' + v])),
  });

/** A picture from rows of digits, each a step of `ramp`. Other letters come from `more`. */
export const drawn = (ramp, rows, more = {}) => {
  const [w, h] = [rows[0].length, rows.length];
  rows.forEach((row, i) => assert(row.length === w, `row ${i} has ${row.length} of ${w} pixels: ${row}`));
  return Object.assign(fromRows(rows, { ...Object.fromEntries([...'0123456'].map((d) => [d, ink(ramp, +d)])), ...more }), { w, h });
};

/* ---------------------------------------------------------- river fern */

/**
 * A frond from its foot up. `left` and `right` are its leaflets from the bottom: where each starts, how long it is and how
 * much it rises. They are two pixels thick, lit from above, and no two follow each other evenly.
 */
export const frond = (w, h, left, right, ramp = 'fern') =>
  canvas(w, h, (set) => {
    const rib = (w - 1) / 2;
    const dot = (x, up, step) => set(x, h - 1 - up, ramp, step);
    for (const [side, list] of [[-1, left], [1, right]])
      for (const [up, long, rise] of list) {
        const tone = (up > h * 0.62 ? 4 : up > h * 0.3 ? 3 : 2) + (side < 0 ? 1 : 0);
        for (let i = 1; i <= long; i++) {
          const y = up + Math.round((i * rise) / long);
          if (i < long) dot(rib + side * i, y - 1, tone - 2);
          dot(rib + side * i, y, tone - (i === 1 ? 1 : 0));
        }
      }
    for (let up = 0; up < h; up++) dot(rib, up, up < h * 0.25 ? 1 : up > h - 3 ? 4 : up > h * 0.7 ? 3 : 2);
  });
const LONG_FROND = [
  [[7, 3, 1], [10, 5, 1], [13, 5, 2], [16, 6, 2], [20, 6, 2], [23, 5, 2], [26, 6, 3], [30, 5, 2], [33, 4, 2], [36, 4, 2], [39, 2, 1], [42, 1, 1]],
  [[8, 4, 1], [11, 4, 1], [14, 6, 2], [18, 6, 2], [21, 5, 2], [24, 6, 3], [27, 5, 2], [31, 5, 2], [34, 3, 1], [37, 3, 2], [40, 2, 1]],
];
const MIDDLE_FROND = [
  [[5, 3, 1], [8, 4, 1], [11, 5, 2], [14, 5, 2], [18, 4, 2], [21, 5, 2], [24, 3, 1], [27, 3, 2], [30, 1, 1]],
  [[6, 4, 1], [9, 4, 1], [12, 5, 2], [16, 5, 2], [19, 4, 1], [22, 4, 2], [25, 3, 2], [29, 2, 1]],
];
const LOW_FROND = [
  [[3, 3, 1], [6, 4, 1], [9, 4, 2], [13, 3, 1], [16, 2, 1]],
  [[4, 3, 1], [7, 4, 2], [11, 4, 2], [14, 2, 1], [17, 1, 1]],
];

/** A young frond that is still rolled up. */
const FIDDLE = drawn('fern', ['.3445..', '33..54.', '32.34.5', '32.33.5', '.22..44', '..2344.', '....43.', '....43.', '....32.', '...32..', '...32..', '...32..', '...21..', '...21..']);

function riverFern() {
  const sheet = new Sheet('river_fern', 48);
  const [long, middle, low, young] = [
    sheet.add(13, 46, frond(13, 46, ...LONG_FROND)),
    sheet.add(11, 34, frond(11, 34, ...MIDDLE_FROND)),
    sheet.add(9, 20, frond(9, 20, ...LOW_FROND)),
    sheet.add(7, 14, FIDDLE),
  ];
  sheet.save();
  const foot = (yaw, out) => go([8, 0, 8], turnY(yaw), [0, 0, out]);
  const ring = (shape, pic, leans, yaws, out) =>
    yaws.forEach((yaw, i) => bent(shape, foot(yaw, out), yaw, leans.map((v) => v + 5 * hash(i, yaw)), pic, { fold: 22 }));
  const coil = (shape, yaw, out) => bent(shape, foot(yaw, out), yaw + 90, [0], young);

  const tall = new Shape();
  ring(tall, long, [3, 7, 14, 27, 50], [15, 140, 262], 0.5);
  ring(tall, middle, [14, 23, 38, 60, 88], [75, 200, 325], 1);
  ring(tall, low, [38, 56, 80, 104], [40, 110, 172, 232, 295, 355], 1);
  const short = new Shape();
  ring(short, middle, [6, 13, 25, 44, 72], [30, 150, 268], 0.5);
  ring(short, low, [24, 40, 64, 92], [90, 210, 330], 1);
  ring(short, low, [48, 66, 88, 108], [0, 60, 120, 180, 240, 300], 1);
  // Shears take the young shoots. They stand low, so only the bottom of a fern shows whether it has them.
  model('river_fern_short_bottom_cut', short, 'river_fern', 0, 2);
  model('river_fern_tall_bottom_cut', tall, 'river_fern', 0, 3);
  coil(short, 200, 2.5);
  coil(tall, 95, 3);
  coil(tall, 290, 2.5);

  const parts = { short_bottom: [short, 0, 2], short_top: [short, 1, 2], tall_bottom: [tall, 0, 3], tall_middle: [tall, 1, 3], tall_top: [tall, 2, 3] };
  for (const [part, [shape, row, rows]] of Object.entries(parts))
    model('river_fern_' + part, shape, 'river_fern', row, rows);
  const looks = (part) => (part.endsWith('bottom') ? [['shoots=grown', ''], ['shoots=cut', '_cut']] : [['', '']]);
  block('river_fern', 'standing', {
    states: { part: Object.keys(parts), shoots: ['grown', 'cut'], turn: ['0', '1', '2', '3'] },
    grows: { property: 'shoots', values: ['cut'] },
    variants: Object.fromEntries(
      Object.keys(parts).flatMap((part) =>
        looks(part).flatMap(([shoots, look]) =>
          TURNS.map((y, i) => [
            [`part=${part}`, shoots, `turn=${i}`].filter(Boolean).join(),
            { model: `deepwild:block/river_fern_${part}${look}`, ...(y && { y }) },
          ]),
        ),
      ),
    ),
    icon: canvas(16, 16, (set) => {
      const lay = (pic, w, h, x, y) => {
        for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) pic(u, v) && set(x + u, y + v, 'fern', pic(u, v).step);
      };
      const small = frond(7, 11, [[3, 3, 1], [7, 2, 1]], [[5, 3, 1], [9, 1, 1]]);
      lay(small, 7, 11, 0, 5);
      lay(small, 7, 11, 9, 5);
      lay(frond(9, 16, [[3, 3, 1], [7, 4, 2], [11, 3, 1]], [[5, 4, 1], [9, 3, 2], [13, 2, 1]]), 9, 16, 4, 0);
    }),
  });
}

/* ------------------------------------------------------------ glowcaps */

/** The caps keep the colours of the ones on a Moss Snail. Each has a calm middle, a dark rim and two or three pale flecks. */
const CAPS = {
  8: {
    up: ['12222221', '23345532', '23334432', '23333332', '25433332', '25433342', '23333322', '12222221'],
    down: ['23333332', '34244243', '32444423', '34455443', '34455443', '32444423', '34244243', '23333332'],
    side: ['22355322', '13344231'],
    crown: ['344432', '455433', '455333', '433354', '333344', '233322'],
    top: ['334433'],
  },
  6: {
    up: ['122221', '234532', '233432', '243332', '254332', '122221'],
    down: ['233332', '342243', '324423', '324423', '342243', '233332'],
    side: ['235322', '134421'],
    crown: ['3443', '4553', '3543', '2332'],
    top: ['3443'],
  },
  4: { up: ['2332', '3554', '3443', '2332'], down: ['2332', '3443', '3443', '2332'], side: ['2432'] },
  2: { up: ['45', '34'], down: ['33', '33'], side: ['23'] },
};
const STEMS = { 1: ['0', '2', '2', '2', '1', '1', '1'], 2: ['00', '21', '32', '32', '32', '21', '11'] };

function glowcaps() {
  const sheet = new Sheet('glowcaps', 32);
  const lay = (ramp, rows) => sheet.add(rows[0].length, rows.length, drawn(ramp, rows));
  const stem = Object.fromEntries(Object.entries(STEMS).map(([w, rows]) => [w, lay('stem', rows)]));
  const [big, middle, small, button] = [8, 6, 4, 2].map((w) => {
    const { up, down, side, crown, top } = CAPS[w];
    return { w, brim: { up: lay('cap', up), down: lay('cap', down), side: lay('cap', side) }, crown: crown && { up: lay('cap', crown), side: lay('cap', top) } };
  });
  sheet.save();
  const grow = (shape, x, z, high, { w, brim, crown }, yaw, lean) => {
    const [at, m, s] = [[x, 0, z], leaning(yaw, lean), w > 5 ? 1 : 0.5];
    const thick = brim.side.h;
    const pic = stem[s * 2];
    shape.box(at, m, [-s, 0, -s], [s, high, s], { side: { ...pic, h: Math.ceil(high) } });
    shape.box(at, m, [-w / 2, high, -w / 2], [w / 2, high + thick, w / 2], brim, { up: 5, side: 8, down: 14 });
    if (!crown) return;
    const c = w / 2 - 1;
    shape.box(at, m, [-c, high + thick, -c], [c, high + thick + 1, c], crown, { up: 5, side: 6 });
  };
  const groups = [
    [[6.5, 9.5, 7, big, 250, 5], [11.5, 4.5, 3, middle, 140, 7], [3.5, 3, 2, small, 220, 8], [13, 12, 2, button, 60, 10]],
    [[9.5, 6.5, 7, big, 140, 4], [4, 11.5, 3, middle, 310, 7], [12, 13, 2, small, 30, 9], [3, 4, 1, button, 0, 0]],
    [[4.5, 5, 4, middle, 220, 7], [11, 9.5, 7, middle, 50, 5], [5, 12.5, 2, small, 330, 8], [11, 2.5, 2, small, 150, 9]],
  ];
  const models = groups.map((group, i) => {
    const shape = new Shape();
    for (const one of group) grow(shape, ...one);
    model('glowcaps_' + (i + 1), shape, 'glowcaps');
    return 'glowcaps_' + (i + 1);
  });
  const rows = ['................', '................', '....bccdd.......', '...bcfcdcd......', '..bccccccfd.....', '..efeeeefee.....', '....dfdfd..bcd..', '.....yz...bfccd.', '.....yz...eeefe.', '.....yz.....z...', '.bcd.yz.....z...', '.efe.yz....yz...', '..z..yz....y....', '..z..yy...yy....', '..y..xy...x.....', '................'];
  block('glowcaps', 'flower', {
    light: 8,
    box: [2, 0, 2, 14, 11, 14],
    pieces: 'glowcap',
    variants: { '': every(models) },
    icon: fromRows(rows, { b: ink('cap', 2), c: ink('cap', 3), d: ink('cap', 2), e: ink('cap', 4), f: ink('cap', 5), x: ink('stem', 0), y: ink('stem', 2), z: ink('stem', 3) }),
  });
}

/* ---------------------------------------------------------- lamp plant */

/** A broad leaf, folded along a dark rib. Its left half catches the light. */
const BLADE = ['...4...', '..442..', '..4423.', '.44323.', '.443233', '4443233', '4442332', '.443232', '.34232.', '..3222.', '...2...'];

function lampPlant() {
  const sheet = new Sheet('lamp_plant', 32);
  const lay = (ramp, rows) => sheet.add(rows[0].length, rows.length, drawn(ramp, rows));
  const leaf = lay('leaf', BLADE);
  const stalk = lay('stalk', [...'2211211221']);
  const hood = { up: lay('leaf', ['343', '424', '333']), side: lay('leaf', ['343']) };
  // A round fruit from four boxes. What sticks out the most is the brightest.
  const dome = lay('amber', ['543', '443', '332']);
  const side = lay('amber', ['332']);
  const edge = lay('amber', ['3332', '4332', '3322', '2211']);
  const pole = { down: lay('amber', ['221', '232', '122']), side };
  const bud = { up: sheet.add(2, 2, () => ink('leaf', 3)), down: sheet.add(2, 2, () => ink('amber', 1)), side: sheet.add(2, 3, (u, v) => (v === 2 ? ink('amber', 2) : ink('leaf', 4 - v - u))) };
  sheet.save();

  const stem = (shape, yaw, parts) => {
    let at = go([8, 0, 8], turnY(yaw), [0, 0, 0.5]);
    for (const [long, lean] of parts) {
      const m = leaning(yaw, lean);
      shape.box(at, m, [-0.5, 0, -0.5], [0.5, long, 0.5], { side: { ...stalk, h: long } });
      at = go(at, m, [0, long, 0]);
    }
    return at;
  };
  const arch = (foot, reach) => [[foot, 5], [3, 24], [reach, 58], [2, 98]];
  const lantern = (shape, yaw, foot, reach) => {
    const [end, m] = [stem(shape, yaw, arch(foot, reach)), turnY(yaw)];
    const lit = { side: 15, up: 13, down: 15 };
    shape.box(end, m, [-1.5, -1, -1.5], [1.5, 0, 1.5], hood);
    shape.box(end, m, [-2, -5, -2], [2, -1, 2], { side: edge, up: edge, down: edge }, lit);
    shape.box(end, m, [-2.5, -4.5, -1.5], [2.5, -1.5, 1.5], { side: dome }, lit);
    shape.box(end, m, [-1.5, -4.5, -2.5], [1.5, -1.5, 2.5], { side: dome }, lit);
    shape.box(end, m, [-1.5, -5.5, -1.5], [1.5, -5, 1.5], pole, lit);
  };
  const rosette = (shape, from, count) => {
    for (let i = 0; i < count; i++) {
      const yaw = from + (i * 360) / count;
      bent(shape, go([8, 0, 8], turnY(yaw), [0, 0, 0.5]), yaw, i % 2 ? [38, 66] : [54, 82], leaf, { fold: 16 });
    }
  };
  const [three, two] = [new Shape(), new Shape()];
  lantern(three, 20, 9, 3);
  lantern(three, 150, 6, 3);
  lantern(three, 265, 4, 3);
  rosette(three, 85, 5);
  lantern(two, 60, 8, 3);
  lantern(two, 235, 5, 3);
  const end = stem(two, 330, [[5, 8], [3, 22], [1, 60]]);
  two.box(end, turnY(330), [-1, -3, -1], [1, 0, 1], bud, { side: 4 });
  rosette(two, 10, 5);
  model('lamp_plant_1', three, 'lamp_plant');
  model('lamp_plant_2', two, 'lamp_plant');
  const rows = ['.....tttt.......', '...tts..tt......', '..tt.....tt.....', '..t...t...t.....', '.ggg..t...t.....', '.abcb.t..ggg....', 'abdecbt..abcb...', 'acfedbt.abdecb..', 'abeecbt.acfedb..', '.abcb.t.abeecb..', '..bb.ht..abcb...', '.hh..ht...bb..h.', '.ihhhhthh..hhhi.', '..jhiihhihhhij..', '....jjhhhijj....', '......jjj.......'];
  const key = { t: ink('stalk', 1), s: ink('stalk', 2), g: ink('leaf', 3), h: ink('leaf', 3), i: ink('leaf', 4), j: ink('leaf', 1) };
  [...'abcdef'].forEach((k, i) => (key[k] = ink('amber', i)));
  block('lamp_plant', 'flower', {
    light: 10,
    box: [2, 0, 2, 14, 14, 14],
    variants: { '': every(['lamp_plant_1', 'lamp_plant_2']) },
    icon: fromRows(rows, key),
  });
}

/* ------------------------------------------------------- glowing vines */

/** Broad leaves like those of cave vines, in two kinds and two ends. */
const VINES = [
  ['..44...s........', '.4433..s........', '.443322t........', '..3322.t..33....', '...22..s.3332...', '.......t33322...', '.......s.3221...', '.......s..2.....', '..33...s........', '.3332..ts.......', '.33222t.s..44...', '..2221.t..4433..', '...1...s.44332..', '.......t223322..', '.......s...22...', '.......s........'],
  ['.......s..44....', '.......s.4433...', '.......t44332...', '.......t.3322...', '..33...s..22....', '.33322.s........', '.332222t........', '..2221.ts.......', '...1....s..33...', '........s.3332..', '.......t2233222.', '..44...s..3221..', '.4433..s...2....', '.443322t........', '..3322.s........', '...22..s........'],
  ['.......s........', '..44...s........', '.4433..s..33....', '.443322t.3332...', '..3322.t33322...', '...2...s.221....', '.......s........', '......44........', '......3.........'],
  ['.......s..44....', '.......s.4433...', '.......t44332...', '..33...s..22....', '.33322.s........', '..3222t.........', '...2...4........'],
];

function glowingVines() {
  const sheet = new Sheet('glowing_vines', 48);
  // The stem stays in the middle, so a vine goes on whichever way its next block is turned.
  const [one, other, last, tail] = VINES.map((rows) => sheet.add(16, 16, drawn('leaf', [...rows, ...Array(16 - rows.length).fill('.'.repeat(16))], { s: ink('stalk', 0), t: ink('stalk', 1) })));
  const calyx = { up: sheet.add(2, 2, () => ink('leaf', 3)), side: sheet.add(2, 1, () => ink('leaf', 2)) };
  const cup = { up: sheet.add(2, 2, () => ink('bell', 1)), side: sheet.add(2, 2, (u, v) => ink('bell', 1 + v + (u ? 0 : 1))) };
  const rim = {
    up: sheet.add(4, 4, () => ink('bell', 2)),
    side: sheet.add(4, 1, (u) => ink('bell', u % 3 ? 3 : 2)),
    down: sheet.add(4, 4, (u, v) => ink('bell', Math.min(u, v, 3 - u, 3 - v) ? 4 : 3)),
  };
  const thread = sheet.add(1, 4, () => ink('stalk', 1));
  sheet.save();
  const bell = (shape, yaw, y, out, drop) => {
    const at = go([8, y, 8], turnY(yaw), [0, 0, out]);
    const m = leaning(yaw, -8);
    shape.card([8, y, 8], leaning(yaw, 90), thread, { part: [0, out] });
    shape.box(at, m, [-0.5, -drop, -0.5], [0.5, 0, 0.5], { side: { ...thread, h: drop } });
    shape.box(at, m, [-1, -drop - 1, -1], [1, -drop, 1], calyx);
    shape.box(at, m, [-1, -drop - 3, -1], [1, -drop - 1, 1], cup, { side: 13, up: 9 });
    shape.box(at, m, [-2, -drop - 4, -2], [2, -drop - 3, 2], rim, { side: 15, up: 12, down: 15 });
  };
  const vines = (pics, bells) => {
    const shape = new Shape();
    pics.forEach((pic, i) => shape.card([8, 0, 8], turnY(45 + 90 * i), pic));
    for (const b of bells) bell(shape, ...b);
    return shape;
  };
  model('glowing_vines_1', vines([one, other], [[10, 13, 3, 1], [190, 7, 3, 1]]), 'glowing_vines');
  model('glowing_vines_2', vines([other, one], [[100, 10, 3, 2]]), 'glowing_vines');
  model('glowing_vines_tip', vines([last, tail], [[0, 12, 3, 1], [125, 10, 2, 2], [240, 9, 3, 3]]), 'glowing_vines');
  block('glowing_vines', 'hanging', {
    light: 8,
    box: [3, 0, 3, 13, 16, 13],
    states: { part: ['tip', 'body'] },
    variants: { 'part=body': every(['glowing_vines_1', 'glowing_vines_2']), 'part=tip': every(['glowing_vines_tip']) },
    icon: canvas(16, 16, (set) => {
      const pic = drawn('leaf', [...VINES[0].slice(0, 13), ...Array(3).fill('.'.repeat(16))], { s: ink('stalk', 0), t: ink('stalk', 1) });
      for (let v = 0; v < 16; v++) for (let u = 0; u < 16; u++) if (pic(u, v)) set(u, v, pic(u, v).ramp, pic(u, v).step);
      for (const [x, y] of [[9, 9], [3, 11], [12, 0]])
        ['.gg.', '.ab.', '.bc.', 'cddc'].forEach((row, v) =>
          [...row].forEach((c, u) => c !== '.' && set(x + u, y + v, c === 'g' ? 'leaf' : 'bell', c === 'g' ? 2 : 'abcd'.indexOf(c) + 1)),
        );
    }),
  });
}

/* -------------------------------------------------------------- willow */

/** Where the leaves of a twig start, on which side and how long they are. Two kinds, so a curtain doesn't look knitted. */
const SPRIGS = [
  [[0, 1, 5], [2, -1, 4], [7, 1, 4], [8, -1, 6], [13, 1, 5], [16, -1, 5], [19, 1, 4]],
  [[1, -1, 6], [5, 1, 5], [9, -1, 4], [11, 1, 5], [14, -1, 5], [18, 1, 5], [20, -1, 3]],
];
/** A thin twig in column `x` down to row `end`. It goes on below when `end` is `high`. */
const twig = (set, x, end, { first = 0, side = 1, bend = 0, tone = 3, high = 16 } = {}) => {
  const at = (v) => x + (v > 4 && v < 11 ? bend : 0);
  for (let v = 0; v < end; v++) set(at(v), v, 'willow', v % 7 === 3 ? 2 : 1);
  for (const [v, way, long] of SPRIGS[(x + first) % 2]) {
    if (v < first || v >= end - 1) continue;
    const s = way * side;
    const late = end < high && v / end > 0.5 ? 1 : 0;
    for (let k = 0; k < long && v + k < high; k++) {
      const out = k < 1 ? 1 : 2;
      set(at(v) + s * out, v + k, 'willow', tone + late + (k === long - 1 ? 1 : 0) - (s > 0 ? 0 : 1));
      if (k > 0 && k < long - 1) set(at(v) + s, v + k, 'willow', tone + late - 1 - (s > 0 ? 0 : 1));
    }
  }
  if (end < high - 1) for (let k = 0; k < 3; k++) set(at(end), end + k - 1, 'willow', tone + k);
};

/** Long leaves that hang side by side: `[x, y, length, tone, width]`. Each is dark where it starts and bright at its tip. */
const hang = (set, list) => {
  for (const [x, y, long, tone, wide = 2] of list)
    for (let k = 0; k < long; k++)
      for (let i = 0; i < wide; i++) {
        if (wide > 1 && (k === 0 ? i === 0 : k === long - 1 && i > 0)) continue;
        const slip = k > long * 0.6 ? 1 : 0;
        set(x + i + slip, y + k, 'willow', tone + (k < 2 ? -1 : k > long - 3 ? 1 : 0) - (i ? 1 : 0));
      }
};
/** The crown behind the fringes. The tile repeats. */
const foliage = canvas(
  16,
  16,
  (set) => {
    for (let x = 0; x < 16; x++) for (let y = 0; y < 16; y++) set(x, y, 'willow', [1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1][(x + (y > 8 ? 3 : 0)) % 16]);
    hang(set, [[0, 8, 8, 3], [6, 10, 7, 3], [11, 9, 8, 2], [3, 5, 8, 3], [8, 3, 8, 4], [14, 4, 8, 3], [1, 0, 8, 4], [5, -2, 7, 2], [11, 0, 8, 3]]);
    for (const [x, y] of [[4, 15], [10, 2], [13, 8], [2, 9]]) set(x, y);
  },
  true,
);
/** Hangs over a side of the crown. The leaves end unevenly and a few twigs reach below the block. */
const fringe = (twigs, shift) =>
  canvas(16, 24, (set) => {
    const around = (x, y, ramp, step) => set((((x + shift) % 16) + 16) % 16, y, ramp, step);
    for (const [x, end, side] of twigs) twig(around, x, end, { first: 9 + (x % 3), side, high: 24 });
    hang(around, [[1, 8, 9, 3], [6, 9, 8, 2], [10, 8, 10, 3], [14, 7, 8, 3], [3, 3, 9, 4], [8, 2, 9, 3], [12, 3, 8, 4], [0, 0, 8, 3], [5, -1, 8, 4], [10, -2, 8, 3], [14, -1, 7, 2]]);
  });

function willow() {
  const leaves = new Sheet('willow_leaves', 64);
  const tile = leaves.add(16, 16, foliage);
  const fringes = [
    fringe([[2, 21, 1], [8, 17, -1], [13, 23, -1]], 21),
    fringe([[4, 23, -1], [11, 19, 1]], 22),
    fringe([[1, 18, -1], [7, 22, 1], [14, 20, 1]], 23),
    fringe([[5, 19, 1], [12, 22, -1]], 24),
  ].map((draw) => leaves.add(16, 24, draw));
  leaves.save();
  // The fringes lean away from the block, so the crown has no flat sides and every layer covers the next one.
  const crown = new Shape();
  crown.box([0, 0, 0], STILL, [0, 0, 0], [16, 16, 16], { up: tile, down: tile, side: tile });
  fringes.forEach((pic, i) => {
    const lean = 9 + (i % 2) * 3;
    const [out, down] = [Math.sin(lean * RAD) * pic.h, Math.cos(lean * RAD) * pic.h];
    crown.card(go([8, 16.5 - down, 8], turnY(90 * i), [0, 0, 8.05 + out]), leaning(90 * i, -lean), pic);
  });
  model('willow_leaves', crown, 'willow_leaves');
  // The fringes would stick out of an inventory slot, so the item wears the top of one flat on its sides.
  const item = new Shape();
  item.box([0, 0, 0], STILL, [0, 0, 0], [16, 16, 16], { up: tile, down: tile, side: tile });
  item.box([0, 0, 0], STILL, [-0.1, 0, -0.1], [16.1, 16, 16.1], { side: { ...fringes[0], h: 16 } });
  block('willow_leaves', 'leaves', { variants: { '': every(['willow_leaves']) }, item });

  const sheet = new Sheet('willow_fronds', 48);
  // Twigs stand at the same distance from the middle on both sides, so they meet however a block is turned.
  const pair = (one, other) =>
    canvas(16, 16, (set) => {
      twig(set, 3, ...one);
      twig(set, 12, ...other);
    });
  const add = (...twigs) => sheet.add(16, 16, pair(...twigs));
  const body = [
    add([16, { side: 1, bend: 1 }], [16, { first: 2, side: -1 }]),
    add([16, { first: 2, side: 1 }], [16, { side: 1, bend: -1, tone: 2 }]),
    add([16, { side: -1, tone: 2 }], [16, { first: 3, side: 1, bend: 1 }]),
    add([16, { first: 1, side: -1, bend: -1 }], [16, { side: -1 }]),
  ];
  const tips = [
    add([12, { side: 1 }], [7, { first: 2, side: -1 }]),
    add([5, { side: -1 }], [13, { first: 1, side: 1 }]),
    add([9, { side: 1 }], [15, { side: -1, tone: 2 }]),
    add([13, { first: 1, side: -1 }], [4, { side: 1 }]),
  ];
  sheet.save();
  const curtains = (name, pics) =>
    [0, 2].map((from, i) => {
      const shape = new Shape();
      pics.slice(from, from + 2).forEach((pic, k) => shape.card([8, 0, 8], turnY(45 + 90 * k), pic));
      model(`${name}_${i + 1}`, shape, 'willow_fronds');
      return `${name}_${i + 1}`;
    });
  block('willow_fronds', 'hanging', {
    box: [1, 0, 1, 15, 16, 15],
    states: { part: ['tip', 'body'] },
    variants: {
      'part=body': every(curtains('willow_fronds', body)),
      'part=tip': every(curtains('willow_fronds_tip', tips)),
    },
    icon: canvas(16, 16, (set) => {
      twig(set, 2, 12, { side: 1 });
      twig(set, 8, 15, { first: 1, side: -1 });
      twig(set, 13, 10, { first: 2, side: -1 });
    }),
  });
}

/* -------------------------------------------------------------- azalea */

function azalea() {
  const id = 'blooming_azalea_leaves';
  // Clumps of leaves as on an azalea of the game, with more flowers. A flower is a ring around a dark middle.
  const SPRAYS = [['.33.', '3322', '2211'], ['33.', '3322', '.221', '..1.'], ['.332', '3222', '.211'], ['332', '221']];
  const spread = [
    [0, 0, 0], [5, 1, 1], [10, 15, 2], [13, 2, 3], [2, 4, 2], [8, 5, 0], [12, 6, 1], [15, 5, 3], [0, 8, 1], [5, 8, 3], [9, 9, 2], [14, 10, 0], [3, 12, 0], [7, 12, 1], [12, 13, 3], [0, 13, 3],
  ];
  const holes = [[4, 3], [9, 3], [1, 7], [7, 7], [8, 7], [15, 9], [4, 11], [12, 9], [11, 12], [2, 15], [6, 15], [12, 1]];
  const ring = ['cdc', 'bxc', 'aab'];
  const open = ['.cd.', 'cdxc', 'bccb', '.ab.'];
  const bud = ['cd', 'ab'];
  const clusters = [
    [[ring, 1, 1], [open, 4, 3], [bud, 1, 5], [open, 10, 7], [ring, 13, 10], [bud, 9, 11], [ring, 5, 11], [bud, 12, 2]],
    [[open, 6, 1], [ring, 9, 4], [bud, 5, 6], [ring, 1, 9], [open, 12, 11], [ring, 10, 14], [bud, 15, 8]],
  ];
  const models = clusters.map((flowers, i) => {
    const name = id + (i ? '_2' : '');
    const sheet = new Sheet(name);
    sheet.add(16, 16, canvas(16, 16, (set) => {
      // The second picture is the first one turned over and pushed along.
      const at = ([x, y]) => (i ? [20 - x, y + 5] : [x, y]);
      for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) set(x, y, 'azalea', [1, 1, 0, 1, 1, 1, 0, 1][(x + y * 3) % 8]);
      for (const [x, y, kind] of spread) SPRAYS[kind].forEach((row, v) => [...row].forEach((c, u) => c !== '.' && set(...at([x + u, y + v]), 'azalea', +c + (v === 0 && u === 1 && kind !== 2 ? 1 : 0))));
      for (const hole of holes) set(...at(hole));
      for (const [rows, x, y] of flowers) rows.forEach((row, v) => [...row].forEach((c, u) => c !== '.' && (c === 'x' ? set(x + u, y + v, 'azalea', 0) : set(x + u, y + v, 'bloom', 'abcd'.indexOf(c)))));
    }, true));
    sheet.save();
    cube(name);
    return name;
  });
  block(id, 'leaves', { variants: { '': every(models) } });
}

riverFern();
glowcaps();
lampPlant();
glowingVines();
willow();
azalea();
