// node export.mjs: writes the blocks of the Storm Caves, with their models, textures, loot, recipes and tags, into the mod.
import assert from 'node:assert';
import { readFileSync } from 'node:fs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { put } from '../../../../shared/mobs/rig.mjs';
import { FLORA, ICONS, PIXELS } from './flora.mjs';
import './mirrors.mjs';
import { BEAM, COMMON, GLOW } from './palette.mjs';
import { GLASS, ROCKS, VEINS } from './veins.mjs';

const mod = new URL('../../mod/', import.meta.url);
const drawn = new URL('../../../../dist/storm-caves/assets/deepwild/models/block/', import.meta.url);
const assets = new URL('assets/deepwild/', mod);
const data = new URL('data/deepwild/', mod);
const json = (base, path, value) => put(base, path + '.json', JSON.stringify(value, null, 2) + '\n');
/** For the large files that nobody reads. */
const packed = (base, path, value) => put(base, path + '.json', JSON.stringify(value) + '\n');
const own = (path) => 'deepwild:' + path;
const tile = (name) => own('block/' + name);
const names = ['en_us', 'pl_pl'].map((lang) => JSON.parse(readFileSync(new URL(`lang/${lang}.json`, assets))));
const named = (key) => assert(names.every((all) => all[key]), key + ' has no name');

const model = (name, value) => packed(assets, 'models/block/' + name, value);
const picture = (name, px, [w, h] = [16, 16]) => put(assets, `textures/block/${name}.png`, encodePng(w, h, px));
const texturesOf = (name) => JSON.parse(readFileSync(new URL(name + '.json', drawn))).textures;
/** A model that fulgurite.mjs draws. */
const shape = (name, more) => ({ parent: 'minecraft:block/block', ambientocclusion: false, render_type: 'minecraft:cutout', textures: texturesOf(name), elements: FLORA[name], ...more });
const solid = (id, shows = id) => json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: tile(shows) } });
const shown = [];
const thing = (id, more) => ({ type: 'minecraft:item', name: own(id), ...more });
/** What a block needs besides its models. `loot` are the entries of what it drops, by itself when it is left out. */
function block(id, definition, states, loot = [thing(id)]) {
  if (definition.item !== false) shown.push(id);
  named('block.deepwild.' + id);
  json(data, 'horizon/block/' + id, definition);
  packed(assets, 'blockstates/' + id, states);
  const pools = [{ rolls: 1, condition: { type: 'minecraft:survives_explosion' }, entries: loot }];
  json(data, 'loot_table/blocks/' + id, { type: 'minecraft:block', ...(loot.length && { pools }) });
}
const parts = (boxes) => boxes.map((box) => box.map((v) => v / 16));
const either = (...entries) => [{ type: 'minecraft:alternatives', children: entries }];
const kept = (id) => thing(id, { condition: 'minecraft:tool/can_silk_touch' });
const flag = { type: 'boolean' };
const values = (...all) => ({ type: 'enum', values: all });

/* -------------------------------------------------------------- tubes */

// See storm/light.rs. The crust and the dull glass are one model, and over it lies one with only the glass, which glows
// in the colour of the hour.
const hex = (list) => list.split(' ').map((h) => parseInt(h, 16));
const glass = hex(COMMON.glass);
const HOURS = Object.keys(GLOW);
for (const name of ['fulgurite', 'fulgurite_glass']) {
  picture(name, PIXELS[name]);
  for (const [glow, { ramp }] of Object.entries(GLOW)) {
    const to = hex(ramp);
    const px = Buffer.alloc(1024);
    for (let i = 0; i < 256; i++) {
      const step = glass.indexOf(PIXELS[name].readUInt32BE(i * 4) >>> 8);
      if (step >= 0) px.writeUInt32BE(to[step] * 256 + 255, i * 4);
    }
    picture(`${name}_${glow}`, px);
  }
}
const WAYS = ['up', 'down', 'north', 'south', 'east', 'west'];
const only = (side) => Object.fromEntries(WAYS.map((way) => [way, String(way === side)]));
const grown = (at, by) => at.map((v) => v + by);
const tubes = [];
for (const part of ['core', ...WAYS, 'tip', 'stub']) {
  const name = 'fulgurite_' + part;
  // A tube that only goes up or down is an open end.
  const when = part === 'core' ? null : part === 'tip' ? only('up') : part === 'stub' ? only('down') : { [part]: 'true' };
  const base = shape(name);
  model(name, base);
  tubes.push({ ...(when && { when }), apply: { model: tile(name) } });
  for (const [glow, { emission }] of Object.entries(GLOW)) {
    model(`${name}_${glow}`, {
      ...base,
      textures: Object.fromEntries(Object.entries(base.textures).map(([key, picture]) => [key, `${picture}_${glow}`])),
      elements: base.elements.map((e) => ({ ...e, from: grown(e.from, -0.02), to: grown(e.to, 0.02), light_emission: emission, shade_direction_override: 'up' })),
    });
    tubes.push({ when: { ...when, glow }, apply: { model: tile(`${name}_${glow}`) } });
  }
}
const joined = Object.fromEntries(WAYS.map((way) => [way, flag]));
const glow = values('dark', ...HOURS);
const ARM = { up: [5, 12, 5, 11, 16, 11], down: [5, 0, 5, 11, 4, 11], north: [5, 5, 0, 11, 11, 4], south: [5, 5, 12, 11, 11, 16], east: [12, 5, 5, 16, 11, 11], west: [0, 5, 5, 4, 11, 11] };
const SORTED = [...WAYS].sort();
const tubeShapes = Object.fromEntries(
  Array.from({ length: 64 }, (_, bits) => SORTED.map((_, i) => Boolean((bits >> i) & 1))).map((on) => [on.join(','), parts([[4, 4, 4, 12, 12, 12], ...SORTED.filter((_, i) => on[i]).map((way) => ARM[way])])]),
);
const broken = [
  { type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min: 1, max: 3 } },
  { type: 'minecraft:apply_bonus', enchantment: 'minecraft:fortune', formula: 'minecraft:uniform_bonus_count', parameters: { bonusMultiplier: 1 } },
  { type: 'minecraft:limit_count', limit: { max: 4, min: 1 } },
];
const shards = thing('fulgurite_shard', { modifier: broken });
const LIT = ['down', 'east', 'glow', 'north', 'south', 'up', 'west'];
block(
  'fulgurite',
  {
    template: 'minecraft:glass',
    properties: { occludes: false, hardness: 0.3, sounds: 'minecraft:amethyst_block', random_ticks: true },
    shapes: { properties: SORTED, values: tubeShapes },
    state_properties: { ...joined, glow },
    default_state: { glow: 'dark' },
    // Only the open ends are lamps. The rest lies in the rock, and shaders take only so many lamps from one place.
    state_light: {
      properties: LIT,
      values: Object.fromEntries(WAYS.filter((way) => way !== 'down').flatMap((way) => HOURS.map((hour) => [LIT.map((key) => (key === 'glow' ? hour : String(key === way))).join(','), GLOW[hour].light]))),
      default: 0,
    },
  },
  { multipart: tubes },
  either(kept('fulgurite'), shards),
);
model('fulgurite_item', shape('fulgurite_core', { elements: ['core', 'up', 'down'].flatMap((part) => FLORA['fulgurite_' + part]) }));
solid('fulgurite', 'fulgurite_item');

/* -------------------------------------------------------------- veins */

// In the ground the glass lies inside a whole block of what is there, one block for every kind of rock, like an ore. Many
// drawings share one sheet: an animated picture costs the game some work in every frame, and a few are cheaper than two
// hundred. No sheet is larger than 64 pixels, for the game gives every picture of a block as much room as the largest one.
const PIECES = Object.entries(VEINS).flatMap(([form, all]) => ['straight', 'corner', 'tee', 'end'].flatMap((piece) => all[piece].map((_, i) => ({ form, piece, name: `${form}_${piece}${i}` }))));
const pixel = (name, u, v) => PIXELS[name].readUInt32BE((v * 16 + u) * 4);
const MASKS = { end: 1, corner: 3, straight: 5, tee: 7 };
const FORMS = Object.keys(VEINS);
// Where four arms meet, an end lies over a tee.
const TILES = [
  ...PIECES.map(({ form, piece, name }) => ({ form, mask: MASKS[piece], at: (kind, tail) => (u, v) => pixel(`${kind}_${name}${tail}`, u, v) })),
  ...FORMS.map((form) => ({ form, mask: 15, at: (kind, tail) => (u, v) => pixel(`${kind}_${form}_end0${tail}`, 15 - v, u) || pixel(`${kind}_${form}_tee0${tail}`, u, v) })),
];
const FULL = 16;
/** Sheets with every drawing, sixteen on each. `layers` are the kinds of pictures that follow each other. */
function sheets(layers) {
  const all = layers.flatMap(({ kind, tail, paint }) => TILES.map((t) => ({ read: t.at(kind, tail), paint })));
  return Array.from({ length: Math.ceil(all.length / FULL) }, (_, k) => {
    const part = all.slice(k * FULL, (k + 1) * FULL);
    const [across, down] = sizeOf(part.length);
    const px = Buffer.alloc(across * down * 1024);
    part.forEach(({ read, paint }, n) => {
      for (let v = 0; v < 16; v++) for (let u = 0; u < 16; u++) {
        const c = read(u, v);
        if (c) px.writeUInt32BE(paint(c), ((Math.floor(n / across) * 16 + v) * across * 16 + (n % across) * 16 + u) * 4);
      }
    });
    return { px, size: [across * 16, down * 16] };
  });
}
/** How many drawings lie beside and below each other when there are so many on a sheet. */
const sizeOf = (many) => (many <= 4 ? [2, 2] : many <= 8 ? [4, 2] : [4, 4]);
const plain = (c) => c;
for (const rock of Object.keys(ROCKS)) sheets([{ kind: 'crack', tail: '_' + rock, paint: plain }]).forEach(({ px, size }, k) => picture(`vein_crack_${rock}_${k}`, px, size));
/** How bright the glass is between two beats, in red, green and blue, and how the beat goes through it. */
const REST = [0.6, 0.62, 0.68];
const BEATS = ['a', 'b', 'c', 'd'];
const STEPS = 8;
const TICKS = 9;
const swell = (step) => (0.5 + 0.5 * Math.cos((step / STEPS) * 2 * Math.PI)) ** 1.7;
const lit = (by) => (c) => [24, 16, 8].reduce((sum, shift, i) => sum + Math.round(((c >>> shift) & 255) * (REST[i] + (1 - REST[i]) * by)) * 2 ** shift, 255);
/** Lightning in the glass: white, with a cold edge. */
const STRUCK = hex('b8d0ff f8fbff ffffff ffffff');
const struck = (c) => STRUCK[Object.values(GLASS).map((ramp) => hex(ramp).indexOf(c >>> 8)).find((step) => step >= 0)] * 256 + 255;
const TAILS = Object.keys(GLASS);
const glassAt = (by) => sheets(TAILS.map((tail) => ({ kind: 'glass', tail, paint: lit(by) })));
const frames = Array.from({ length: STEPS }, (_, step) => glassAt(swell(step)));
glassAt(0.12).forEach(({ px, size }, k) => picture('vein_still_' + k, px, size));
sheets(TAILS.map((tail) => ({ kind: 'glass', tail, paint: struck }))).forEach(({ px, size }, k) => picture('vein_flash_' + k, px, size));
BEATS.forEach((beat, i) => frames[0].forEach(({ size: [w, h] }, k) => {
  picture(`vein_${beat}_${k}`, Buffer.concat(frames.map((f) => f[k].px)), [w, h * STEPS]);
  // The beat runs away from the sky, so every phase is a little later than the one before.
  const order = Array.from({ length: STEPS }, (_, step) => (step + STEPS - (i * STEPS) / BEATS.length) % STEPS);
  put(assets, `textures/block/vein_${beat}_${k}.png.mcmeta`, JSON.stringify({ animation: { interpolate: true, frametime: TICKS, width: w, height: h, frames: order } }) + '\n');
}));

// Every drawing is a face on the north side of its block. The block states turn it to the side where it belongs, and the
// picture itself is mirrored or turned by a quarter, which gives all eight ways to lay it.
const DIRS = { up: [0, 1, 0], down: [0, -1, 0], north: [0, 0, -1], south: [0, 0, 1], east: [1, 0, 0], west: [-1, 0, 0] };
const wayOf = (v) => WAYS.find((way) => DIRS[way].every((c, i) => c === v[i]));
/** How the game turns a model: first `x` times up to north, then `y` times north to east. */
const turn = (way, x, y) => {
  let [a, b, c] = DIRS[way];
  for (let i = 0; i < x; i++) [b, c] = [c, -b];
  for (let i = 0; i < y; i++) [a, c] = [-c, a];
  return wayOf([a + 0, b + 0, c + 0].map((v) => v || 0));
};
assert.deepEqual([turn('up', 1, 0), turn('north', 1, 0), turn('north', 0, 1), turn('up', 1, 1)], ['north', 'down', 'east', 'east']);
// From outside, the left edge of the north side is in the east.
const EDGES = ['up', 'west', 'down', 'east'];
/** The edges that a drawing joins after it was mirrored and then turned clockwise. */
const laid = (mask, quarter, flip) => [0, 1, 2, 3].filter((i) => (mask >> i) & 1).map((i) => (flip ? (4 - i) % 4 : i)).map((i) => EDGES[(i + quarter) % 4]);
const TURNS = { north: [[0, 0], [2, 2]], south: [[0, 2], [2, 0]], east: [[0, 1], [2, 3]], west: [[0, 3], [2, 1]], up: [0, 1, 2, 3].map((y) => [3, y]), down: [0, 1, 2, 3].map((y) => [1, y]) };
for (const [side, all] of Object.entries(TURNS)) for (const [x, y] of all) assert.equal(turn('north', x, y), side);
/** Every way to draw these edges on a side: a drawing, how its picture is laid, and how the block is turned. */
const layings = (side, wanted) => TILES.flatMap(({ form, mask }, n) => [0, 1].flatMap((quarter) => [0, 1].flatMap((flip) => TURNS[side].flatMap(([x, y]) => {
  const on = laid(mask, quarter, flip).map((way) => turn(way, x, y));
  return on.length === wanted.length && on.every((way) => wanted.includes(way)) ? [{ form, n, quarter, flip, x, y }] : [];
}))));
const MANY = 9;
/** A few of them, every drawing in turn, and never the same one twice while others are left. */
const some = (all, salt) => {
  const byTile = new Map();
  for (const l of all) byTile.set(l.n, [...(byTile.get(l.n) ?? []), l]);
  const picked = [];
  for (let round = 0; picked.length < Math.min(MANY, all.length); round++) for (const list of byTile.values()) if (round < list.length && picked.length < MANY) picked.push(list[(round + salt * 3 + list[0].n) % list.length]);
  return picked;
};
const used = new Set();
const layer = (kind, { n, quarter, flip, x, y }) => {
  const name = `vein/${kind}_${n}_${quarter}${flip}`;
  used.add(name);
  return { model: tile(name), ...(x && { x: x * 90 }), ...(y && { y: y * 90 }) };
};
const pale = (rock) => '_pale' in GLASS && (rock === 'sand' || rock === 'white');
const plans = Object.fromEntries(WAYS.map((side) => {
  const near = WAYS.filter((way) => way !== side && DIRS[way].every((v, i) => v !== -DIRS[side][i] || v === 0));
  return [side, Array.from({ length: 15 }, (_, i) => i + 1).map((bits) => {
    const wanted = near.filter((_, i) => (bits >> i) & 1);
    return { when: Object.fromEntries(near.map((way) => [way, String(wanted.includes(way))])), ways: some(layings(side, wanted), bits) };
  })];
}));
for (const all of Object.values(plans)) for (const { ways } of all) assert(ways.length, 'a vein has no drawing');
const RIM = {
  sand: 'sand', red_sand: 'clay', sandstone: 'sand', smooth_sandstone: 'sand', red_sandstone: 'clay', smooth_red_sandstone: 'clay',
  terracotta: 'clay', orange_terracotta: 'clay', yellow_terracotta: 'clay', white_terracotta: 'white',
  stone: 'stone', andesite: 'stone', diorite: 'white', granite: 'granite', tuff: 'tuff', deepslate: 'slate',
};
const SOFT = ['sand', 'red_sand'];
const HARD = Object.keys(RIM).filter((rock) => !SOFT.includes(rock));
const MOUTHS = [...new Set(Object.values(RIM))];
for (const rim of MOUTHS) {
  picture('vein_mouth_' + rim, PIXELS['vein_mouth_' + rim]);
  for (const way of WAYS) {
    const base = shape('fulgurite_mouth_' + way);
    model(`vein/mouth_${rim}_${way}`, { ...base, textures: { ...base.textures, all: tile('vein_mouth_' + rim), particle: tile('vein_mouth_' + rim) } });
  }
}
/**
 * How strong the glass of a vein shines by itself. The block gives no light: a shader pack would take the whole rock for a
 * lamp, and the game would work out the light anew around every block of a vein when the sky over it opens or closes.
 */
const SHINE = 14;
// Only while lightning runs through it, for a quarter of a second, a few blocks of a vein light up the passage: its ends and
// forks. The names are in the order of the alphabet.
const FORKS = Array.from({ length: 64 }, (_, bits) => SORTED.map((_, i) => String(Boolean((bits >> i) & 1)))).filter((on) => [1, 3, 4, 5].includes(on.filter((v) => v === 'true').length));
const FLASHES = { properties: ['beat', ...SORTED], values: Object.fromEntries(FORKS.map((on) => [['flash', ...on].join(','), 11])), default: 0 };
const column = (rock) => (rock.startsWith('smooth_') ? rock.slice(7) + '_top' : rock);
for (const [rock, rim] of Object.entries(RIM)) {
  const id = 'fulgurite_' + rock;
  const soft = SOFT.includes(rock);
  const mouths = WAYS.flatMap((way, i) => [
    { when: { [way]: 'true' }, apply: { model: tile(`vein/mouth_${rim}_${way}`) } },
    // A dead end shows as a mouth on the side that it points to.
    { when: only(way), apply: { model: tile(`vein/mouth_${rim}_${WAYS[i ^ 1]}`) } },
  ]);
  const veins = WAYS.flatMap((side) => plans[side].flatMap(({ when, ways }) => [
    { when, apply: ways.map((way) => layer('crack_' + rim, way)) },
    ...['still', ...BEATS, 'flash'].map((beat) => ({ when: { ...when, beat }, apply: ways.map((way) => layer(beat + (pale(rim) ? '_pale' : ''), way)) })),
  ]));
  block(
    id,
    {
      template: 'minecraft:' + (soft ? 'dirt' : rock),
      properties: { hardness: soft ? 0.5 : rock === 'deepslate' ? 3 : 1.2, ...(soft && { sounds: 'minecraft:sand' }) },
      state_properties: { ...joined, beat: values('still', ...BEATS, 'flash') },
      default_state: { beat: 'still' },
      state_light: FLASHES,
    },
    { multipart: [{ apply: { model: 'minecraft:block/' + rock } }, ...veins, ...mouths] },
    either(kept(id), shards),
  );
}
/** The sheet of a drawing, and where it lies there. */
const placeOf = (n, all, flip) => {
  const k = Math.floor(n / FULL);
  const [across, down] = sizeOf(Math.min(FULL, all - k * FULL));
  const [i, j] = [(n % FULL) % across, Math.floor((n % FULL) / across)];
  const [w, h] = [16 / across, 16 / down];
  return { k, uv: [(i + flip) * w, j * h, (i + 1 - flip) * w, (j + 1) * h] };
};
const OUT = { crack: -0.02, glass: -0.03 };
for (const name of used) {
  const [, kind, n, quarter, flip] = name.match(/^vein\/(.+)_(\d+)_(\d)(\d)$/);
  const crack = kind.startsWith('crack_');
  const beat = kind.replace('_pale', '');
  const { k, uv } = crack ? placeOf(+n, TILES.length, +flip) : placeOf(+n + (kind === beat ? 0 : TILES.length), TILES.length * TAILS.length, +flip);
  const all = tile(`vein_${crack ? kind : beat}_${k}`);
  const z = crack ? OUT.crack : OUT.glass;
  model(name, {
    render_type: 'minecraft:cutout',
    textures: { all, particle: all },
    elements: [{
      from: [0, 0, z], to: [16, 16, z],
      ...(!crack && beat !== 'still' && { light_emission: SHINE }),
      // Lightning is as bright on every side of a block.
      ...(beat === 'flash' && { light_emission: 15, shade_direction_override: 'up' }),
      faces: { north: { uv, texture: '#all', cullface: 'north', ...(+quarter && { rotation: 90 }) } },
    }],
  });
}
// In the hand a vein runs down three sides of its rock.
const straight = TILES.findIndex((t) => t.mask === 5);
for (const [rock, rim] of Object.entries(RIM)) {
  const id = 'fulgurite_' + rock;
  const crack = placeOf(straight, TILES.length, 0);
  const glass = placeOf(straight + (pale(rim) ? TILES.length : 0), TILES.length * TAILS.length, 0);
  const cube = (by, texture, uv, more) => ({ from: [-by, -by, -by], to: [16 + by, 16 + by, 16 + by], ...more, faces: Object.fromEntries(WAYS.map((way) => [way, { uv, texture }])) });
  model(id + '_item', {
    parent: 'minecraft:block/block',
    render_type: 'minecraft:cutout',
    textures: { rock: 'minecraft:block/' + column(rock), crack: tile(`vein_crack_${rim}_${crack.k}`), glass: tile('vein_still_' + glass.k), particle: 'minecraft:block/' + column(rock) },
    elements: [cube(0, '#rock', [0, 0, 16, 16]), cube(0.02, '#crack', crack.uv), cube(0.03, '#glass', glass.uv)],
  });
  solid(id, id + '_item');
}

/* -------------------------------------------------- light and shards */

// The light under an open end, block by block.
const beams = { 'glow=dark': { model: 'minecraft:block/air' } };
/** Light between two edges, strongest in the middle. */
function gleam([colour, alpha], fade = (near) => near ** 1.2) {
  const px = Buffer.alloc(1024);
  for (let v = 0; v < 16; v++)
    for (let u = 0; u < 16; u++) {
      const near = 1 - Math.abs(u - 7.5) / 8;
      px.writeUInt32BE(colour * 256 + Math.round(alpha * fade(near) * (0.86 + 0.14 * (((u * 5) % 3) / 2))), (v * 16 + u) * 4);
    }
  return px;
}
for (const [hour, look] of Object.entries(BEAM)) {
  const name = 'shaft_' + hour;
  picture(name, gleam(look));
  const face = { uv: [0, 0, 16, 16], texture: '#all' };
  const sheet = { from: [0, 0, 8], to: [16, 16, 8], shade: false, light_emission: 15, faces: { north: face, south: face } };
  model(name, {
    render_type: 'minecraft:translucent',
    ambientocclusion: false,
    textures: { all: tile(name), particle: tile(name) },
    elements: [0, 45, 90, -45].map((angle) => ({ ...sheet, ...(angle && { rotation: { origin: [8, 8, 8], x: 0, y: angle, z: 0 } }) })),
  });
  beams['glow=' + hour] = { model: tile(name) };
}
block(
  'shaft',
  {
    template: 'minecraft:glass',
    item: false,
    properties: { occludes: false, hardness: 0, sounds: 'minecraft:amethyst_block', replaceable: true },
    shapes: { default: [] },
    collision_shapes: { default: [] },
    state_properties: { glow, lamp: flag },
    state_light: { properties: ['glow', 'lamp'], values: Object.fromEntries(HOURS.map((hour) => [hour + ',true', GLOW[hour].light])), default: 0 },
  },
  { variants: beams },
  [],
);

// A broken tube: sand baked onto the outside, glass inside, and a twig.
const SHARD = `
................
...........ddc..
..........deec..
.........ddeb...
...54...ddcb1...
...343.4dcb1....
....2344cb21....
.....23dcb1.....
.....34cb21.....
....34dcb1......
...34dcb21......
...3dcb21.......
..34cb21........
..3cb21.........
..2221..........
................`.trim().split('\n');
const INK = { ...Object.fromEntries([...'abcde'].map((c, i) => [c, glass[i]])), ...Object.fromEntries([...'12345'].map((c, i) => [c, hex(COMMON.crust)[i]])) };
const icon = Buffer.alloc(1024);
SHARD.forEach((row, v) => [...row].forEach((c, u) => c !== '.' && icon.writeUInt32BE(INK[c] * 256 + 255, (v * 16 + u) * 4)));
put(assets, 'textures/item/fulgurite_shard.png', encodePng(16, 16, icon));
json(assets, 'models/item/fulgurite_shard', { parent: 'minecraft:item/generated', textures: { layer0: own('item/fulgurite_shard') } });
json(assets, 'items/fulgurite_shard', { model: { type: 'minecraft:model', model: own('item/fulgurite_shard') } });
model('fulgurite_shard', shape('fulgurite_stub'));
block(
  'fulgurite_shard',
  {
    template: 'minecraft:moss_carpet',
    properties: { occludes: false, hardness: 0.1, sounds: 'minecraft:amethyst_cluster' },
    shapes: { default: parts([[4, 0, 4, 12, 13, 12]]) },
    collision_shapes: { default: [] },
  },
  { variants: { '': [0, 90, 180, 270].map((y) => ({ model: tile('fulgurite_shard'), ...(y && { y }) })) } },
);

/* ------------------------------------------------------------ lights */

// The fluff of a day lamp fills up from below. What is full has the other colours.
const FULL_LAMP = 4;
/** Where the middle of a pixel is, in sixteenths of a block: the picture stands from 1.5, and the ball from 3. */
const heightOf = (u, v) => (u < 10 ? 11 - v : 8.5 - v);
for (let charge = 0; charge <= FULL_LAMP; charge++) {
  const line = charge === FULL_LAMP ? 16 : charge === 0 ? 0 : 2.5 + charge * 2;
  const px = Buffer.alloc(1024);
  for (let v = 0; v < 16; v++) for (let u = 0; u < 16; u++) {
    const edge = line + [0, 1, 0, -1, 1][u % 5];
    px.writeUInt32BE(PIXELS[charge && heightOf(u, v) < edge ? 'fluff_full' : 'fluff'].readUInt32BE((v * 16 + u) * 4), (v * 16 + u) * 4);
  }
  picture('fluff_' + charge, px);
  const base = shape('day_lamp');
  const textures = { ...base.textures, fluff: tile('fluff_' + charge) };
  const name = 'day_lamp_' + charge;
  model(name, { ...base, textures });
  if (charge) model(name + '_lit', { ...base, textures, elements: base.elements.map((e) => (e.faces.north.texture === '#fluff' ? { ...e, light_emission: 15, shade_direction_override: 'up' } : e)) });
}
picture('day_lamp', PIXELS.day_lamp);
const charges = Array.from({ length: FULL_LAMP + 1 }, (_, i) => String(i));
block(
  'day_lamp',
  {
    template: 'minecraft:glass',
    properties: { occludes: false, hardness: 1.5, sounds: 'minecraft:lantern' },
    shapes: { default: parts([[3, 0, 3, 13, 12, 13], [6, 12, 6, 10, 14, 10]]) },
    state_properties: { charge: values(...charges), lit: flag },
    default_state: { charge: '0', lit: 'false' },
    state_light: { properties: ['charge', 'lit'], values: Object.fromEntries(charges.slice(1).map((n) => [n + ',true', 15])), default: 0 },
  },
  { variants: Object.fromEntries(charges.flatMap((n) => ['false', 'true'].map((on) => [`charge=${n},lit=${on}`, { model: tile(`day_lamp_${n}${on === 'true' && n !== '0' ? '_lit' : ''}`) }]))) },
);
solid('day_lamp', 'day_lamp_4');

// The glass has its own name: what is called fulgurite carries daylight, and shaders look at the name.
picture('shard_glass', PIXELS.fulgurite_glass);
const sconce = shape('shard_sconce');
const held = sconce.elements.map((e) => ({ ...e, faces: Object.fromEntries(Object.entries(e.faces).map(([way, f]) => [way, { ...f, texture: f.texture.replace('fulgurite', 'shard') }])) }));
model('shard_sconce', {
  ...sconce,
  textures: { particle: tile('day_lamp'), all: tile('day_lamp'), shard_glass: tile('shard_glass') },
  elements: held.map((e) => (e.faces.north.texture === '#shard_glass' ? { ...e, light_emission: 12, shade_direction_override: 'up' } : e)),
  // In the inventory it turns its glass to the player.
  display: { gui: { rotation: [30, 45, 0], translation: [1.5, -0.5, 0], scale: [0.95, 0.95, 0.95] }, fixed: { rotation: [0, 180, 0], translation: [0, 0, -4] } },
});
const WALL = { north: [[5, 4, 9, 11, 15, 16], 180], east: [[0, 4, 5, 7, 15, 11], 270], south: [[5, 4, 0, 11, 15, 7], 0], west: [[9, 4, 5, 16, 15, 11], 90] };
block(
  'shard_sconce',
  {
    template: 'minecraft:moss_carpet',
    properties: { occludes: false, hardness: 0.3, sounds: 'minecraft:lantern', light: 9 },
    shapes: { properties: ['facing'], values: Object.fromEntries(Object.entries(WALL).map(([way, [box]]) => [way, parts([box])])) },
    collision_shapes: { default: [] },
    state_properties: { facing: values(...Object.keys(WALL)) },
    default_state: { facing: 'north' },
  },
  { variants: Object.fromEntries(Object.entries(WALL).map(([way, [, y]]) => ['facing=' + way, { model: tile('shard_sconce'), ...(y && { y }) }])) },
);
solid('shard_sconce');

/* ------------------------------------------------ mirrors and beams */

// See storm/beam.rs. A beam is a little narrower than the light it comes from, for it has to fit on a mirror. None of its
// cards lies along another axis of the world: shaders tell by that which way it goes.
const LIGHTS = Object.fromEntries(Object.entries({ ...BEAM, signal: [0xffebc2, 34] }).map(([glow, [colour, alpha]]) => [glow, [colour, Math.round(alpha * 1.6)]]));
const CARDS = [-67.5, -22.5, 22.5, 67.5];
const HALF = 6;
const ray = (glow, elements) => ({ render_type: 'minecraft:translucent', ambientocclusion: false, textures: { all: tile('beam_' + glow), particle: tile('beam_' + glow) }, elements });
const turned = (axis, angle) => ({ rotation: { origin: [8, 8, 8], x: 0, y: 0, z: 0, [axis]: angle } });
const GLEAM = { shade: false, light_emission: 15 };
/** The picture is as wide as the beam, whatever part of it a strip shows. */
const across = (v) => ((v + HALF) / (2 * HALF)) * 16;
const both = (ways, uv, more) => Object.fromEntries(ways.map((way) => [way, { uv, texture: '#all', ...more }]));
const STRIPS = [-6, -3, 0, 3];
/**
 * The light inside a mirror comes in from two sides and ends at the silver. Every card is cut into strips, and each of them
 * is as long as the silver there is far. `end` is where the middle of the beam meets it.
 */
const legs = {
  // From above and from the east.
  mirror_up: CARDS.flatMap((angle) => STRIPS.flatMap((s) => {
    const end = 9.7 - (s + 1.5) * Math.cos((angle * Math.PI) / 180);
    return [
      { ...GLEAM, from: [8 + s, end, 8], to: [11 + s, 16, 8], ...turned('y', angle), faces: both(['north', 'south'], [across(s), 0, across(s + 3), 8]) },
      { ...GLEAM, from: [end, 8 + s, 8], to: [16, 11 + s, 8], ...turned('x', angle), faces: both(['north', 'south'], [across(s), 0, across(s + 3), 8], { rotation: 90 }) },
    ];
  })),
  // From the north and from the west.
  mirror_side: CARDS.flatMap((angle) => STRIPS.flatMap((s) => {
    const end = 7.3 - (s + 1.5) * Math.cos((angle * Math.PI) / 180);
    return [
      { ...GLEAM, from: [8 + s, 8, 0], to: [11 + s, 8, end], ...turned('z', angle), faces: both(['up', 'down'], [across(s), 0, across(s + 3), 8]) },
      { ...GLEAM, from: [0, 8, 8 + s], to: [end, 8, 11 + s], ...turned('x', angle), faces: both(['up', 'down'], [across(s), 0, across(s + 3), 8], { rotation: 90 }) },
    ];
  })),
};
for (const [glow, look] of Object.entries(LIGHTS)) {
  picture('beam_' + glow, gleam(look, (near) => 0.55 * near ** 1.2 + 0.85 * near ** 5));
  // Cards that cross would hide parts of each other, so they end in the middle.
  const halves = CARDS.flatMap((angle) => [-HALF, 0].map((s) => ({ ...GLEAM, from: [8 + s, 0, 8], to: [8 + s + HALF, 16, 8], ...turned('y', angle), faces: both(['north', 'south'], [across(s), 0, across(s + HALF), 16]) })));
  model('beam_' + glow, ray(glow, halves));
  for (const [name, elements] of Object.entries(legs)) model(`${name}_${glow}`, ray(glow, elements));
}
const ALL = Object.keys(LIGHTS);
// It only marks its way. The caves stay dark, and a room with two mirrors isn't as bright as the desert above.
const faint = (hour) => (hour === 'flash' ? 11 : Math.round(GLOW[hour].light * 0.4));
const LYING = { y: {}, z: { x: 90 }, x: { x: 90, y: 90 } };
block(
  'beam',
  {
    template: 'minecraft:glass',
    item: false,
    properties: { occludes: false, hardness: 0, sounds: 'minecraft:amethyst_block', replaceable: true, push_reaction: 'POPPED', random_ticks: true },
    shapes: { default: [] },
    collision_shapes: { default: [] },
    state_properties: { axis: values(...Object.keys(LYING)), glow: values(...ALL), lamp: flag },
    default_state: { axis: 'y', glow: 'day', lamp: 'false' },
    state_light: { properties: ['glow', 'lamp'], values: Object.fromEntries(HOURS.map((hour) => [hour + ',true', faint(hour)])), default: 0 },
  },
  { variants: Object.fromEntries(Object.entries(LYING).flatMap(([axis, turn]) => ALL.map((glow) => [`axis=${axis},glow=${glow}`, { model: tile('beam_' + glow), ...turn }]))) },
  [],
);

for (const name of ['mirror', 'mirror_back', 'catcher_eye', 'catcher_case', 'catcher_case_on', 'catcher_lens']) picture(name, PIXELS[name]);
// Its drawing looks north, between north and west once it is turned.
const upright = shape('mirror_side');
model('mirror_up', shape('mirror_up'));
model('mirror_side', { ...upright, elements: upright.elements.map((e) => ({ ...e, ...turned('y', 45) })) });
// By where they look: the model, and how far it is turned when it stands and when it hangs, upside down.
const AIMS = {
  north: ['mirror_up', 270, 270], east: ['mirror_up', 0, 0], south: ['mirror_up', 90, 90], west: ['mirror_up', 180, 180],
  north_east: ['mirror_side', 90, 180], south_east: ['mirror_side', 180, 270], south_west: ['mirror_side', 270, 0], north_west: ['mirror_side', 0, 90],
};
const plates = Object.entries(AIMS).flatMap(([aim, [name, stands, hung]]) => [false, true].flatMap((hangs) => {
  const y = hangs ? hung : stands;
  const turn = { ...(hangs && { x: 180 }), ...(y && { y }) };
  const when = { aim, hangs: String(hangs) };
  return [{ when, apply: { model: tile(name), ...turn } }, ...ALL.map((glow) => ({ when: { ...when, glow }, apply: { model: tile(`${name}_${glow}`), ...turn } }))];
}));
const standing = [[3, 0, 3, 13, 2, 13], [3, 2, 3, 13, 14, 13]];
const hanging = standing.map(([a, low, b, c, high, d]) => [a, 16 - high, b, c, 16 - low, d]);
block(
  'mirror',
  {
    template: 'minecraft:glass',
    properties: { occludes: false, hardness: 0.5, sounds: 'minecraft:lantern', random_ticks: { property: 'glow', values: ALL } },
    shapes: { properties: ['hangs'], values: { false: parts(standing), true: parts(hanging) } },
    state_properties: { aim: values(...Object.keys(AIMS)), glow: values('dark', ...ALL), hangs: flag },
    default_state: { aim: 'north', glow: 'dark', hangs: 'false' },
    state_light: { properties: ['glow'], values: Object.fromEntries(HOURS.map((hour) => [hour, faint(hour)])), default: 0 },
  },
  { multipart: plates },
);
solid('mirror', 'mirror_side');

// The eye of both is drawn on the south side.
const EYES = { south: {}, west: { y: 90 }, north: { y: 180 }, east: { y: 270 }, up: { x: 90 }, down: { x: 270 } };
for (const name of ['light_catcher', 'light_catcher_on', 'light_sender', 'light_sender_on']) {
  const base = shape(name);
  // The lens lies over the rest and is the only part that shines.
  model(name, { ...base, elements: base.elements.map((e) => (e.faces.south?.texture === '#catcher_lens' ? { ...e, light_emission: 14, shade_direction_override: 'up' } : e)) });
}
const POWERS = Array.from({ length: 16 }, (_, i) => String(i));
block(
  'light_catcher',
  {
    template: 'minecraft:iron_block',
    properties: { hardness: 1.5, explosion_resistance: 6, requires_tool: false, sounds: 'minecraft:copper_block', redstone_conductor: false },
    state_properties: { facing: values(...WAYS), power: values(...POWERS) },
    default_state: { facing: 'north', power: '0' },
    state_light: { properties: ['power'], values: Object.fromEntries(POWERS.slice(1).map((n) => [n, 5])), default: 0 },
  },
  { variants: Object.fromEntries(WAYS.flatMap((way) => POWERS.map((n) => [`facing=${way},power=${n}`, { model: tile(n === '0' ? 'light_catcher' : 'light_catcher_on'), ...EYES[way] }]))) },
);
solid('light_catcher');
const LEVEL = ['north', 'south', 'east', 'west'];
block(
  'light_sender',
  {
    template: 'minecraft:glass',
    properties: { occludes: false, hardness: 1.5, explosion_resistance: 6, sounds: 'minecraft:copper_block' },
    shapes: { default: parts([[0, 0, 0, 16, 14, 16], [3, 14, 3, 13, 16, 13]]) },
    state_properties: { facing: values(...LEVEL), lit: flag },
    default_state: { facing: 'north', lit: 'false' },
    state_light: { properties: ['lit'], values: { true: 5 }, default: 0 },
  },
  { variants: Object.fromEntries(LEVEL.flatMap((way) => ['false', 'true'].map((on) => [`facing=${way},lit=${on}`, { model: tile(on === 'true' ? 'light_sender_on' : 'light_sender'), ...EYES[way] }]))) },
);
solid('light_sender');

/* --------------------------------------------- lightning in a bottle */

/** An item that isn't a block. */
function item(id, definition) {
  named('item.deepwild.' + id);
  json(assets, 'models/item/' + id, { parent: 'minecraft:item/generated', textures: { layer0: own('item/' + id) } });
  json(assets, 'items/' + id, { model: { type: 'minecraft:model', model: own('item/' + id) } });
  json(data, 'horizon/item/' + id, definition);
  shown.push(id);
}
put(assets, 'textures/item/bottled_lightning.png', ICONS.bottled_lightning);
item('bottled_lightning', { template: 'minecraft:feather', max_stack_size: 16 });
put(assets, 'textures/item/static_fluff.png', ICONS.static_fluff);
item('static_fluff', { template: 'minecraft:feather' });

/* ------------------------------------------------------- the plants */

// See storm/plants.rs.
for (const name of ['storm_flower', 'storm_sparks', 'living_stones']) picture(name, PIXELS[name]);
const flower = shape('storm_flower_open');
const isSpark = (e) => Object.values(e.faces).some((face) => face.texture === '#storm_sparks');
model('storm_flower_clear', shape('storm_flower_shut'));
model('storm_flower_rain', { ...flower, elements: flower.elements.filter((e) => !isSpark(e)) });
model('storm_flower_storm', { ...flower, elements: flower.elements.map((e) => (isSpark(e) ? { ...e, light_emission: 15, shade_direction_override: 'up' } : e)) });
const SKIES = ['clear', 'rain', 'storm'];
const turnedBy = (name, ...angles) => angles.map((y) => ({ model: tile(name), ...(y && { y }) }));
const plant = (sounds, box) => ({ template: 'minecraft:moss_carpet', properties: { occludes: false, hardness: 0, sounds, random_ticks: true, push_reaction: 'POPPED' }, shapes: { default: parts([box]) }, collision_shapes: { default: [] } });
block(
  'storm_flower',
  { ...plant('minecraft:azalea_leaves', [4, 0, 4, 12, 14, 12]), state_properties: { weather: values(...SKIES) }, default_state: { weather: 'clear' } },
  { variants: Object.fromEntries(SKIES.map((sky) => ['weather=' + sky, turnedBy('storm_flower_' + sky, 0, 90, 180, 270)])) },
);
solid('storm_flower', 'storm_flower_rain');
for (const name of ['shut', 'open']) model('living_stones_' + name, shape('living_stones_' + name));
block(
  'living_stones',
  { ...plant('minecraft:stone', [1, 0, 1, 15, 4, 15]), state_properties: { blooming: flag }, default_state: { blooming: 'false' } },
  { variants: Object.fromEntries(['false', 'true'].map((on) => ['blooming=' + on, turnedBy(on === 'true' ? 'living_stones_open' : 'living_stones_shut', 0, 90, 180, 270)])) },
);
solid('living_stones', 'living_stones_open');

/* ---------------------------------------------- the pots of hermits */

// Two new patterns for the pots of the game. hermit.mjs draws them.
for (const name of ['storm', 'sun']) {
  json(data, 'decorated_pot_pattern/' + name, { asset_id: own(name + '_pottery_pattern') });
  item(name + '_pottery_sherd', { template: 'minecraft:archer_pottery_sherd', components: { 'minecraft:provides_pottery_pattern': own(name) } });
}
for (const tag of ['decorated_pot_sherds', 'decorated_pot_ingredients']) json(mod, 'data/minecraft/tags/item/' + tag, { values: ['storm', 'sun'].map((name) => own(name + '_pottery_sherd')) });

/* ----------------------------------------------- recipes, tags, tab */

json(data, 'recipe/fulgurite', { type: 'minecraft:crafting_shaped', category: 'building', key: { '#': own('fulgurite_shard') }, pattern: ['##', '##'], result: { id: own('fulgurite') } });
const crafted = (id, count, pattern, key) => json(data, 'recipe/' + id, { type: 'minecraft:crafting_shaped', category: 'misc', key, pattern, result: { id: own(id), ...(count > 1 && { count }) } });
crafted('day_lamp', 1, ['c#c', '#w#', 'c#c'], { '#': own('fulgurite_shard'), c: 'minecraft:copper_ingot', w: '#deepwild:lamp_fluff' });
json(data, 'tags/item/lamp_fluff', { values: ['#minecraft:wool', own('static_fluff')] });
json(data, 'recipe/bottled_lightning', { type: 'minecraft:crafting_shapeless', category: 'misc', ingredients: ['minecraft:glass_bottle', ...Array(4).fill(own('static_fluff'))], result: { id: own('bottled_lightning') } });
json(data, 'recipe/light_blue_dye_from_storm_flower', { type: 'minecraft:crafting_shapeless', category: 'misc', group: 'light_blue_dye', ingredients: [own('storm_flower')], result: { id: 'minecraft:light_blue_dye' } });
crafted('shard_sconce', 2, ['#', 'c'], { '#': own('fulgurite_shard'), c: 'minecraft:copper_ingot' });
const metal = { '#': own('fulgurite_shard'), c: 'minecraft:copper_ingot' };
crafted('mirror', 2, ['#i', 'c '], { ...metal, i: 'minecraft:iron_ingot' });
crafted('light_catcher', 1, ['ccc', '#rr', 'ccc'], { ...metal, r: 'minecraft:redstone' });
crafted('light_sender', 1, ['c#c', 'cr#', 'ccc'], { ...metal, r: 'minecraft:redstone' });
const hosts = (rocks) => rocks.map((rock) => 'fulgurite_' + rock);
json(mod, 'data/minecraft/tags/block/mineable/shovel', { values: hosts(SOFT).map(own) });
const pickaxe = 'data/minecraft/tags/block/mineable/pickaxe';
const tools = JSON.parse(readFileSync(new URL(pickaxe + '.json', mod)));
json(mod, pickaxe, { ...tools, values: [...new Set([...tools.values, ...['fulgurite', 'fulgurite_shard', 'day_lamp', 'shard_sconce', 'mirror', 'light_catcher', 'light_sender', ...hosts(HARD)].map(own)])] });

// The creative tab is written by design/build.py, which runs before this.
const tab = 'horizon/creative_tab/deepwild';
const items = JSON.parse(readFileSync(new URL(tab + '.json', data)));
json(data, tab, { ...items, items: [...new Set([...items.items, ...shown.map(own)])] });
console.log(`Wrote the Storm Caves: ${shown.length} things in the creative tab, ${used.size} models of veins.`);
