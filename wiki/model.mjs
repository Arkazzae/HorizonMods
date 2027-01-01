// Turns the models of the game into the flat faces that `site/draw.js` draws: blocks and items from
// their JSON, creatures from the Rust files that the generators of the mods write.
import { existsSync, readFileSync } from 'node:fs';
import './site/draw.js';
import { full, json, split, texture } from './vault.mjs';

const { HorizonDraw } = globalThis;
const root = new URL('../', import.meta.url);
const radians = (v) => (v * Math.PI) / 180;
export const colour = (n) => [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255);

/** Collects pictures so that faces can name them by number. */
function gallery() {
  const textures = [];
  const seen = new Map();
  return {
    textures,
    add(key, picture) {
      if (!seen.has(key)) {
        let clear = false;
        for (let i = 3; i < picture.data.length; i += 4) clear ||= picture.data[i] >= 26 && picture.data[i] <= 250;
        seen.set(key, textures.push({ ...picture, clear }) - 1);
      }
      return seen.get(key);
    },
  };
}

/* --------------------------------------------------------------- blocks */

/** A model with everything it inherits. */
function inherit(id) {
  const chain = [];
  for (let at = id; at; ) {
    const [ns, path] = split(at);
    const own = json(`assets/${ns}/models/${path}.json`);
    if (!own) {
      if (path.startsWith('builtin/')) chain.push({ generated: path === 'builtin/generated' });
      break;
    }
    chain.push(own);
    at = own.parent;
  }
  const pick = (key) => chain.find((m) => m[key] !== undefined)?.[key];
  return {
    generated: chain.some((m) => m.generated),
    elements: pick('elements'),
    gui: chain.find((m) => m.display?.gui)?.display.gui,
    side: pick('gui_light') !== 'front',
    textures: Object.assign({}, ...chain.map((m) => m.textures ?? {}).reverse()),
  };
}
function look(textures, name) {
  let at = name;
  for (let n = 0; n < 9 && at?.[0] === '#'; n++) at = textures[at.slice(1)]?.sprite ?? textures[at.slice(1)];
  return at && at[0] !== '#' ? full(at) : null;
}

// Corners of each side as seen from outside: top left, top right, bottom left. Then the picture it gets on its own.
const SIDES = {
  up: [(a, b) => [[a[0], b[1], a[2]], [b[0], b[1], a[2]], [a[0], b[1], b[2]]], (a, b) => [a[0], a[2], b[0], b[2]]],
  down: [(a, b) => [[a[0], a[1], b[2]], [b[0], a[1], b[2]], [a[0], a[1], a[2]]], (a, b) => [a[0], 16 - b[2], b[0], 16 - a[2]]],
  north: [(a, b) => [[b[0], b[1], a[2]], [a[0], b[1], a[2]], [b[0], a[1], a[2]]], (a, b) => [16 - b[0], 16 - b[1], 16 - a[0], 16 - a[1]]],
  south: [(a, b) => [[a[0], b[1], b[2]], [b[0], b[1], b[2]], [a[0], a[1], b[2]]], (a, b) => [a[0], 16 - b[1], b[0], 16 - a[1]]],
  west: [(a, b) => [[a[0], b[1], a[2]], [a[0], b[1], b[2]], [a[0], a[1], a[2]]], (a, b) => [a[2], 16 - b[1], b[2], 16 - a[1]]],
  east: [(a, b) => [[b[0], b[1], b[2]], [b[0], b[1], a[2]], [b[0], a[1], b[2]]], (a, b) => [16 - b[2], 16 - b[1], 16 - a[2], 16 - a[1]]],
};

/** Three corners of a picture turned by quarter turns. */
function corners([u0, v0, u1, v1], turns) {
  const ring = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
  const at = (i) => ring[(i + 4 - turns) % 4];
  return [...at(0), ...at(1), ...at(3)];
}

function spin(p, { origin, axis, angle, x, y, z, rescale }) {
  const turns = axis ? [[axis, angle]] : [['x', x], ['y', y], ['z', z]].filter(([, v]) => v);
  let q = p.map((v, i) => v - origin[i]);
  for (const [name, degrees] of turns) {
    const k = 'xyz'.indexOf(name);
    const [i, j] = [(k + 1) % 3, (k + 2) % 3];
    const [s, c] = [Math.sin(radians(degrees)), Math.cos(radians(degrees))];
    const size = rescale ? 1 / Math.max(Math.abs(s), Math.abs(c)) : 1;
    const next = [...q];
    next[i] = (q[i] * c - q[j] * s) * size;
    next[j] = (q[i] * s + q[j] * c) * size;
    q = next;
  }
  return q.map((v, i) => v + origin[i]);
}

/** Faces of a block model around the middle of its block, in sixteenths. `place` turns it as a block state does. */
function addBlock(out, id, tints = [], place = {}) {
  const model = inherit(id);
  if (!model.elements) return model;
  const quarter = HorizonDraw.times(HorizonDraw.turn([0, -radians(place.y ?? 0), 0]), HorizonDraw.turn([-radians(place.x ?? 0), 0, 0]));
  for (const e of model.elements)
    for (const [name, face] of Object.entries(e.faces ?? {})) {
      const key = look(model.textures, face.texture[0] === '#' ? face.texture : '#' + face.texture);
      const picture = key && texture(key);
      if (!picture) continue;
      const [shape, own] = SIDES[name];
      const p = shape(e.from, e.to)
        .map((c) => (e.rotation ? spin(c, e.rotation) : c))
        .flatMap((c) => HorizonDraw.apply(quarter, ...c.map((v) => v - 8)));
      const scale = [picture.width / 16, picture.height / 16];
      out.faces.push({
        bone: 0,
        t: out.gallery.add(key, picture),
        p,
        uv: corners(face.uv ?? own(e.from, e.to), (face.rotation ?? 0) / 90).map((v, i) => v * scale[i & 1]),
        ...(tints[face.tintindex] && { c: tints[face.tintindex] }),
        ...((e.shade === false || e.light_emission) && { flat: true }),
      });
    }
  return model;
}
const scene = () => ({ gallery: gallery(), faces: [] });
const finish = ({ gallery: { textures }, faces }, more = {}) => ({ textures, faces, ...more });

/* A chest is drawn by code in the game. This is its shape with the chest's own picture. */
function chest(out) {
  const picture = texture('minecraft:entity/chest/normal');
  const t = out.gallery.add('chest', picture);
  const box = ([x, y, z], [w, h, d], [u, v]) => {
    const [a, b] = [[x - 8, y - 8, z - 8], [x + w - 8, y + h - 8, z + d - 8]];
    const at = { up: [u + d + w, v, w, d], down: [u + d, v, w, d], west: [u, v + d, d, h], north: [u + d, v + d, w, h], east: [u + d + w, v + d, d, h], south: [u + 2 * d + w, v + d, w, h] };
    for (const [name, [s, r, sw, sh]] of Object.entries(at))
      out.faces.push({ bone: 0, t, p: SIDES[name][0](a, b).flat(), uv: [s + sw, r + sh, s, r + sh, s + sw, r] });
  };
  box([1, 0, 1], [14, 10, 14], [0, 19]);
  box([1, 9, 1], [14, 5, 14], [0, 0]);
  box([7, 7, 0], [2, 4, 1], [0, 0]);
}

/* So is a decorated pot: four pictures around it, and a neck from a picture of its own. */
function pot(out) {
  const [side, base] = ['side', 'base'].map((name) => {
    const picture = texture('minecraft:entity/decorated_pot/decorated_pot_' + name);
    return out.gallery.add('pot_' + name, picture);
  });
  const put = (t, name, [a, b], [u, v, w, h]) => out.faces.push({ bone: 0, t, p: SIDES[name][0](a, b).flat(), uv: [u, v, u + w, v, u, v + h] });
  const around = ['west', 'north', 'east', 'south'];
  const body = [[-7, -8, -7], [7, 8, 7]];
  for (const name of around) put(side, name, body, [1, 0, 14, 16]);
  put(base, 'up', body, [0, 13, 14, 14]);
  put(base, 'down', body, [14, 13, 14, 14]);
  const neck = [[-3, 8, -3], [3, 9, 3]];
  const rim = [[-4, 9, -4], [4, 12, 4]];
  around.forEach((name, i) => (put(base, name, neck, [i * 6, 11, 6, 1]), put(base, name, rim, [i * 8, 8, 8, 3])));
  put(base, 'up', rim, [8, 0, 8, 8]);
  put(base, 'down', rim, [16, 0, 8, 8]);
}

/* ---------------------------------------------------------------- items */

const GRASS = colour(0x7cbd6b);
const tint = (t) => {
  const n = typeof t.value === 'number' ? t.value : Array.isArray(t.value) ? null : t.default;
  if (Array.isArray(t.value)) return t.value.slice(0, 3);
  return typeof n === 'number' ? colour(n) : GRASS;
};

/** What an item looks like in a slot, out of all the ways its definition lists. */
function slot(model) {
  const kind = model.type.replace('minecraft:', '');
  if (kind === 'model' || kind === 'special') return [model];
  if (kind === 'composite') return model.models.flatMap(slot);
  if (kind === 'condition') return slot(model.on_false);
  if (kind === 'select') {
    const gui = model.property.endsWith('display_context') && model.cases.find((c) => [c.when].flat().includes('gui'));
    return slot(gui ? gui.model : (model.fallback ?? model.cases[0].model));
  }
  if (kind === 'range_dispatch') return slot(model.entries[0]?.model ?? model.fallback);
  return model.model || model.fallback ? slot(model.model ?? model.fallback) : [];
}

/** `{ flat: pictures }` for a drawn item, `{ scene, gui }` for one with a body, or null. */
export function item(id) {
  const [ns, path] = split(id);
  const definition = json(`assets/${ns}/items/${path}.json`);
  if (!definition) return null;
  const out = scene();
  const layers = [];
  let gui;
  for (const part of slot(definition.model)) {
    const tints = (part.tints ?? []).map(tint);
    if (part.type.endsWith('special')) {
      if (part.model.type.endsWith('chest')) chest(out);
      if (part.model.type.endsWith('decorated_pot')) pot(out);
      gui ??= inherit(part.base).gui;
      continue;
    }
    const model = addBlock(out, part.model, tints);
    gui ??= model.gui;
    if (!model.elements)
      for (let n = 0; model.textures['layer' + n]; n++) {
        const picture = texture(look(model.textures, '#layer' + n));
        if (picture) layers.push({ ...picture, tint: tints[n] });
      }
  }
  if (out.faces.length) return { scene: finish(out), gui };
  return layers.length ? { flat: layers } : null;
}

/** Turns and sizes an item as its model asks for in a slot. `size` is the side of the slot in pixels. */
export function inSlot(gui, size) {
  const { rotation: [x, y, z], translation, scale } = { rotation: [30, 225, 0], translation: [0, 0, 0], scale: [0.625, 0.625, 0.625], ...gui };
  const k = size / 16;
  const { times, turn } = HorizonDraw;
  const turned = times(turn([radians(x), 0, 0], translation.map((v) => v * k)), times(turn([0, radians(y), 0]), turn([0, 0, radians(z)])));
  return turned.map((v, i) => (i < 9 ? v * k * scale[i % 3] : v));
}

/** A block as it stands in the world, in the state it has when nobody says anything. */
export function block(id) {
  const [ns, path] = split(id);
  const states = json(`assets/${ns}/blockstates/${path}.json`);
  if (!states) return null;
  const out = scene();
  const add = (v) => {
    const one = [v].flat()[0];
    addBlock(out, one.model, [GRASS], one);
  };
  if (states.variants) {
    const keys = Object.keys(states.variants);
    const score = (k) => ['facing=south', 'half=lower', 'half=bottom', 'open=true', 'axis=y', 'part=main', 'waterlogged=false'].filter((w) => k.includes(w)).length;
    add(states.variants[keys.reduce((a, b) => (score(b) > score(a) ? b : a))]);
  } else states.multipart.filter((p) => !p.when).forEach((p) => add(p.apply));
  return out.faces.length ? finish(out) : null;
}

/* ------------------------------------------------------------- creatures */

const TILE = 16;
const numbers = (line, name) => {
  const list = line.match(new RegExp(`\\b${name}: (\\[[^\\]]*\\])`))[1];
  const [, value, count] = list.match(/^\[(.+); (\d+)\]$/) ?? [];
  return count ? Array(+count).fill(+value) : JSON.parse(list);
};
const part = (rust, name) => {
  const from = rust.search(new RegExp(`^ {4}${name}: &\\[`, 'm'));
  return rust.slice(from, rust.indexOf('\n    ],', from)).split('\n').slice(1);
};
// Normal of a side, whether it looks that way, the axis its picture runs along and the one it goes down along.
const FACES = [[1, true, 0, 2], [1, false, 0, 2], [0, true, 2, 1], [0, false, 2, 1], [2, true, 0, 1], [2, false, 0, 1]];

/** As `strips` in shared/mobs/mesh.rs: pieces of a side no longer than a tile, with the pixels at both ends. */
function strips(low, high, window, axis) {
  if (window === 'whole') return [[low, high, 0, TILE]];
  if (window) return [[low, high, window[axis], window[axis] + window[axis + 2]]];
  const out = [];
  for (let at = low; at < high - 0.001; at += TILE) {
    const length = Math.min(at + TILE, high) - at;
    const first = length === TILE ? 0 : Math.min(((low % TILE) + TILE) % TILE, TILE - length);
    out.push([at, at + length, first, first + length]);
  }
  return out;
}

/** A creature with its bones, looks and clips, or null when it has no model of the shared kind. */
export function creature(mod, id) {
  const file = ['', 'src/generated/'].map((folder) => new URL(`mods/${mod}/mod/src/models/${folder}${id}.rs`, root)).find((f) => existsSync(f));
  if (!file) return null;
  const rust = readFileSync(file, 'utf8');
  if (!/^ {4}bones: &\[/m.test(rust)) return null;
  const size = (name) => rust.match(new RegExp(`^ {4}${name}: (?:Some\\()?(\\[[^\\]]*\\])`, 'm'))?.[1];
  const atlas = JSON.parse(size('atlas'));
  const glowAtlas = size('glow_atlas') && JSON.parse(size('glow_atlas'));
  const paints = part(rust, 'paints').map((l) => ({
    tile: l.match(/tile: Some\((\d+)\)/)?.[1],
    game: l.match(/game: Some\(\("([^"]+)", (\w+)\)\)/)?.slice(1),
    shine: l.match(/Shine \{ tile: (\d+), level: (\d+)/)?.slice(1).map(Number) ?? (l.match(/Full\((\d+)\)/) ? [+l.match(/Full\((\d+)\)/)[1], 15] : null),
    full: l.includes('Glow::Game'),
  }));
  const faces = part(rust, 'faces').map((l) => ({
    ...paints[l.match(/paint: (\d+)/)[1]],
    window: l.includes('Whole') ? 'whole' : l.includes('Window') ? JSON.parse(l.match(/Window\((\[.*?\])\)/)[1]) : null,
  }));
  const skins = JSON.parse(rust.match(/skins: &(\[.*?\])/s)[1]);
  const picture = (skin, glow) => texture(`${mod}:entity/${id}${skin ? '_' + skins[skin] : ''}${glow ? '_glow' : ''}`);

  const bones = [];
  const cubes = [];
  for (const line of part(rust, 'bones')) {
    const name = line.match(/Bone \{ name: "([^"]+)"/)?.[1];
    if (name) bones.push({ name, parent: +(line.match(/parent: Some\((\d+)\)/)?.[1] ?? -1), pivot: numbers(line, 'pivot'), shift: numbers(line, 'shift'), turn: numbers(line, 'turn').map(radians) });
    for (const [cube] of line.matchAll(/Cube \{[^}]*\}/g))
      cubes.push({ bone: bones.length - 1, from: numbers(cube, 'from'), to: numbers(cube, 'to'), grow: +(cube.match(/grow: ([-\d.]+)/)?.[1] ?? 0), faces: numbers(cube.replaceAll('UNSEEN', '65535'), 'faces') });
  }
  for (const option of part(rust, 'options')) {
    if (!/on: false/.test(option)) continue;
    for (const bone of option.match(/bones: &\[([^\]]*)\]/)?.[1].split(',').filter((v) => v.trim()) ?? []) bones[+bone].hidden = true;
  }
  const rest = bones.map((b) => ({ name: b.name, parent: b.parent, turn: b.turn, at: b.pivot.map((v, i) => v - (b.parent < 0 ? 0 : bones[b.parent].pivot[i]) + b.shift[i]), ...(b.hidden && { hidden: true }) }));

  const out = scene();
  for (const { bone, from, to, grow, faces: sides } of cubes) {
    const [low, high] = [from.map((v) => v - grow), to.map((v) => v + grow)];
    FACES.forEach(([normal, outward, across, down], side) => {
      const flat = high[normal] - low[normal] < 0.01;
      const face = faces[sides[side]];
      if (!face || high[across] - low[across] < 0.01 || high[down] - low[down] < 0.01 || (flat && !outward)) return;
      const level = (outward ? high : low)[normal];
      const pivot = bones[bone].pivot;
      const point = (a, d) => {
        const p = [0, 0, 0];
        p[across] = a - pivot[across];
        p[down] = d - pivot[down];
        p[normal] = level - pivot[normal];
        return p;
      };
      const rows = down === 1 ? strips(-high[1], -low[1], face.window, 1).map(([a, b, v0, v1]) => [-a, -b, v0, v1]) : strips(low[2], high[2], face.window, 1);
      for (const [a0, a1, u0, u1] of strips(low[across], high[across], face.window, 0))
        for (const [d0, d1, v0, v1] of rows) {
          // The light needs the outer side, so the picture runs clockwise when seen from there.
          const clockwise = { 0: true, 1: false, 2: false, 3: true, 4: true, 5: false }[side];
          const [s, e, p, q] = clockwise ? [a0, a1, u0, u1] : [a1, a0, u1, u0];
          const base = { bone, p: [...point(s, d0), ...point(e, d0), ...point(s, d1)] };
          const uv = [p, v0, q, v0, p, v1];
          const on = (tile, [columns]) => uv.map((v, i) => v + TILE * (i & 1 ? Math.floor(tile / columns) : tile % columns));
          if (face.game) {
            const own = texture(face.game[0].replace(/^(\w+:)?textures\//, '$1').replace(/\.png$/, ''));
            if (own) out.faces.push({ ...base, t: out.gallery.add(face.game[0], own), uv: uv.map((v, i) => (v * (i & 1 ? own.height : own.width)) / 16), c: colour(Number(face.game[1])), ...(face.full && { glow: 1 }) });
          } else if (face.tile !== undefined) out.faces.push({ ...base, t: 'skin', uv: on(+face.tile, atlas) });
          if (face.shine && glowAtlas) out.faces.push({ ...base, t: 'glow', uv: on(face.shine[0], glowAtlas), glow: 0.35 + (face.shine[1] / 15) * 0.65, lift: true });
        }
    });
  }
  const looks = skins.map((name, i) => {
    const own = picture(i) ?? picture(0);
    return { name, skin: own && out.gallery.add('skin' + i, own), glow: glowAtlas ? out.gallery.add('glow' + i, picture(i, true) ?? picture(0, true)) : null };
  });
  // A glowing pixel lies on top of the same face without light.
  const all = out.faces.filter((f) => !f.lift || looks[0].glow !== null);

  const clips = [...rust.matchAll(/Clip \{ name: "([^"]+)", seconds: [\d.]+, looped: (\w+)/g)].flatMap(([, name, loop]) => {
    const clip = json(`assets/${mod}/neoforge/animations/entity/${id}/${name}.json`);
    if (!clip) return [];
    const tracks = clip.animations.flatMap(({ bone, target, keyframes }) => {
      const at = bones.findIndex((b) => b.name === bone);
      const kind = { rotation: 'r', position: 'p', scale: 's' }[target.replace('minecraft:', '')];
      if (at < 0 || !kind) return [];
      // A clip counts height downwards, and a size of one as nothing.
      const value = { r: (v) => v.map(radians), p: ([x, y, z]) => [x, -y, z], s: (v) => v.map((n) => n - 1) }[kind];
      return [[at, kind, keyframes.map((k) => [k.timestamp, ...value(k.target).map((v) => +v.toFixed(4))])]];
    });
    return [{ name, loop: loop === 'true', length: clip.length, tracks }];
  });
  return { ...finish({ ...out, faces: all }), bones: rest, looks, clips, scale: +rust.match(/^ {4}scale: ([\d.]+)/m)[1] };
}

/** The same creature in one of its looks, ready to draw. */
export const wearing = (model, look = 0) => globalThis.HorizonDraw.wear(model, model.looks[look]);
