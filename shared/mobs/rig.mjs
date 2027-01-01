// Tools for models in the format of mod.rs that are drawn by a script: pictures are functions of the pixel, small ones
// are packed into an atlas, and one call writes the Rust model, the textures of every skin and the clips.
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { encodePng } from '../../mods/furnitureanddecor/design/lib/png.mjs';

export const put = (base, path, data) => {
  const file = new URL(path, base);
  mkdirSync(new URL('.', file), { recursive: true });
  writeFileSync(file, data);
};
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));

/** Colour ramps written as `'hex hex hex'`, from shadow to light. */
export const ramps = (colours) =>
  Object.fromEntries(Object.entries(colours).map(([k, v]) => [k, v.split(' ').map((c) => parseInt(c, 16))]));
/** One step of a ramp. Steps past its ends stay at the end. `glow` is a light level, 15 for full light. */
export const ink = (ramp, step, glow = 0) => ({ ramp, step, glow });

export const hash = (x, y, s = 0) => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(s, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Patches two or three pixels wide, a step lighter or darker. */
export const patch = (u, v, s) => {
  const n = hash((u + (v & 1)) >> 1, v, s);
  return n > 0.8 ? 1 : n < 0.2 ? -1 : 0;
};

/** A picture drawn by hand: a letter of `key` for each pixel, a dot for none. */
export const fromRows = (rows, key) => (u, v) => {
  const c = rows[v]?.[u];
  return !c || c === '.' ? null : key[c];
};

/* ----------------------------------------------------------- the atlas */

const SIDES = ['up', 'down', 'left', 'right', 'front', 'back'];
const UNSEEN = 65535;
const blank = () => ({ used: new Uint8Array(256), px: new Array(256).fill(null) });

/** Small pictures packed into tiles of 16 pixels. Equal pictures share a place. */
class Sheet {
  tiles = [];
  seen = new Map();
  add(w, h, pixels) {
    const key = w + 'x' + h + JSON.stringify(pixels);
    if (this.seen.has(key)) return this.seen.get(key);
    for (let tile = 0; ; tile++) {
      this.tiles[tile] ??= blank();
      const at = this.fit(this.tiles[tile].used, w, h);
      if (!at) continue;
      const place = { tile, window: [...at, w, h] };
      this.fill(place, pixels);
      this.seen.set(key, place);
      return place;
    }
  }
  fit(used, w, h) {
    for (let y = 0; y + h <= 16; y++)
      next: for (let x = 0; x + w <= 16; x++) {
        for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) if (used[(y + v) * 16 + x + u]) continue next;
        return [x, y];
      }
    return null;
  }
  fill({ tile, window: [x, y, w] }, pixels) {
    pixels.forEach((c, i) => {
      const at = (y + ((i / w) | 0)) * 16 + x + (i % w);
      this.tiles[tile].used[at] = 1;
      this.tiles[tile].px[at] = c;
    });
  }
  get size() {
    // The game takes no picture of a mob that is higher than 512 pixels.
    const columns = this.tiles.length > 4 * 32 ? 8 : Math.min(4, Math.max(1, this.tiles.length));
    return [columns, Math.ceil(this.tiles.length / columns)];
  }
  png(ramp, empty = false) {
    const [columns, rows] = this.size;
    const width = columns * 16;
    const data = Buffer.alloc(width * rows * 16 * 4);
    this.tiles.forEach(({ px }, i) =>
      px.forEach((c, k) => {
        if (!c || empty) return;
        const at = (((i / columns) | 0) * 16 + (k >> 4)) * width + (i % columns) * 16 + (k & 15);
        const steps = ramp[c.ramp];
        data.writeUIntBE(steps[clamp(c.step, 0, steps.length - 1)], at * 4, 3);
        data[at * 4 + 3] = 255;
      }),
    );
    return encodePng(width, rows * 16, data);
  }
}

/* --------------------------------------------------------------- bones */

/** Half of what a card measures across. */
export const THIN = 0.02;

/**
 * Bones with boxes. A picture is a function of the pixel, the size of the face, the name of its side and the place of the
 * pixel in the model; it gives an {@link ink} or null for a hole.
 */
export class Rig {
  bones = [];
  bone(name, parent, pivot, turn = [0, 0, 0]) {
    const at = parent === null ? -1 : this.bones.findIndex((b) => b.name === parent);
    if (parent !== null && at < 0) throw Error(name + ' has no parent ' + parent);
    const cubes = [];
    this.bones.push({ name, parent: at, pivot, turn, cubes });
    const api = {
      /** `paint` is one picture or one for each side; null leaves a side out. */
      box: (from, to, paint) => {
        const each = typeof paint === 'function' ? { rest: paint } : paint;
        cubes.push({ from, to, paint: SIDES.map((s) => (s in each ? each[s] : each.rest) ?? null) });
        return api;
      },
      /** A flat card across an axis, seen from both sides. */
      card: (axis, at, from, to, one, other = one) => {
        const [a, b] = [from.toSpliced(axis, 0, at - THIN), to.toSpliced(axis, 0, at + THIN)];
        const [p, q] = SIDES.slice(axis === 0 ? 2 : axis === 1 ? 0 : 4);
        return api.box(a, b, { [p]: one, [q]: other, rest: null });
      },
    };
    return api;
  }
}

/* -------------------------------------------------------------- output */

const number = (x) => {
  const v = +x.toFixed(3);
  return Number.isInteger(v) ? v + '.0' : String(v);
};
const vec = (p) => '[' + p.map(number).join(', ') + ']';

/** The middle of a pixel in the space of the model. */
const place = (u, v, s, from, to) => {
  if (s < 2) return [from[0] + u + 0.5, s ? from[1] : to[1], from[2] + v + 0.5];
  const y = to[1] - v - 0.5;
  return s < 4 ? [s === 2 ? to[0] : from[0], y, from[2] + u + 0.5] : [from[0] + u + 0.5, y, s === 4 ? to[2] : from[2]];
};

/**
 * Keyframes for a clip: `keys` are `[seconds, { turn, size, move }]`, each with a vector for every bone it moves. Up is
 * positive in `move`, as in the model. The game counts it downwards in a clip, so the file has the other sign.
 */
export function clip(rig, loop, keys) {
  const animations = [];
  for (const [target, kind] of [['rotation', 'turn'], ['scale', 'size'], ['position', 'move']])
    for (const bone of Object.keys(keys[0][1][kind] ?? {}).filter((name) => rig.bones.some((b) => b.name === name)))
      animations.push({
        bone,
        target,
        keyframes: keys.map(([timestamp, p]) => ({
          timestamp,
          target: p[kind][bone].map((v, i) => +(kind === 'move' && i === 1 ? 0 - v : v).toFixed(3)),
          interpolation: 'linear',
        })),
      });
  return { length: keys.at(-1)[0], loop, animations };
}

/**
 * Writes a model. `skins` are ramps by name, the first is the default; one with `dull` set doesn't glow. `clips` come
 * from {@link clip}. `options` are parts that can be taken off, `{ name: [bones] }`. `code` and `assets` are the folders
 * for the Rust file and for the textures and clips, and `source` is named in the Rust file.
 */
/**
 * `scale` is the size of the whole mob in the game, `pace` the blocks a second at which its walk goes as it was drawn, and
 * `lift` how many blocks the model is raised, for a mob that hangs.
 */
export function save({ id, rig, skins, clips, code, assets, source, options = {}, scale = 1, pace = 2, lift = 0 }) {
  const sheet = new Sheet();
  const glow = new Sheet();
  const twins = new Map();
  const paints = new Map();
  const faces = new Map();
  const intern = (map, line) => (map.has(line) || map.set(line, map.size), map.get(line));
  let quads = 0;
  const lines = rig.bones.map((b) => {
    const cubes = b.cubes.map(({ from, to, paint }) => {
      const ids = paint.map((picture, s) => {
        if (!picture) return UNSEEN;
        const [w, h] = [[0, 2], [2, 1], [0, 1]][s >> 1].map((k) => clamp(Math.round(to[k] - from[k]), 1, 16));
        const pixels = [];
        for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) pixels.push(picture(u, v, w, h, SIDES[s], place(u, v, s, from, to)));
        const spot = sheet.add(w, h, pixels);
        let shine = 'Glow::Never';
        if (pixels.some((c) => c?.glow)) {
          // A paint has one cut, so the glowing pixels sit in the same window of a tile of their own.
          if (!twins.has(spot.tile)) twins.set(spot.tile, glow.tiles.push(blank()) - 1);
          const tile = twins.get(spot.tile);
          glow.fill({ tile, window: spot.window }, pixels.map((c) => (c?.glow ? c : null)));
          const level = Math.max(...pixels.map((c) => c?.glow ?? 0));
          shine = level > 14 ? `Glow::Full(${tile})` : `Glow::Shine { tile: ${tile}, level: ${level} }`;
        }
        quads++;
        const line = `Paint { tile: Some(${spot.tile}), game: None, glow: ${shine} },`;
        return intern(faces, `Face { paint: ${intern(paints, line)}, cut: Cut::Window(${vec(spot.window)}) },`);
      });
      return `            Cube { from: ${vec(from)}, to: ${vec(to)}, grow: 0.0, faces: [${ids.join(', ')}] },`;
    });
    return [
      `        Bone { name: "${b.name}", parent: ${b.parent < 0 ? 'None' : `Some(${b.parent})`}, pivot: ${vec(b.pivot)}, shift: [0.0, 0.0, 0.0], turn: ${vec(b.turn)}, cubes: &[`,
      ...cubes,
      '        ] },',
    ].join('\n');
  });
  const names = Object.keys(skins);
  const choices = Object.entries(options).map(
    ([name, parts]) => `Choice { name: "${name}", on: true, bones: &[${parts.map((part) => rig.bones.findIndex((b) => b.name === part)).join(', ')}] }`,
  );
  const rust = [
    `// Written by ${source}.`,
    'use super::*;',
    `pub static ${id.toUpperCase()}: Model = Model {`,
    `    id: "${id}",`,
    `    scale: ${number(scale)}, lift: ${number(lift)}, pace: ${number(pace)},`,
    `    atlas: [${sheet.size.join(', ')}], glow_atlas: ${glow.tiles.length ? `Some([${glow.size.join(', ')}])` : 'None'},`,
    `    skins: &${JSON.stringify(names)}, quads: ${quads},`,
    `    options: &[${choices.join(', ')}],`,
    '    clips: &[',
    ...Object.entries(clips).map(([c, { length, loop }]) => `        Clip { name: "${c}", seconds: ${number(length)}, looped: ${loop} },`),
    '    ],',
    '    paints: &[',
    ...[...paints.keys()].map((l) => '        ' + l),
    '    ],',
    '    faces: &[',
    ...[...faces.keys()].map((l) => '        ' + l),
    '    ],',
    '    bones: &[',
    ...lines,
    '    ],',
    '};',
    '',
  ];
  put(code, `${id}.rs`, rust.join('\n'));
  names.forEach((name, i) => {
    const suffix = i ? '_' + name : '';
    put(assets, `textures/entity/${id}${suffix}.png`, sheet.png(skins[name]));
    if (glow.tiles.length) put(assets, `textures/entity/${id}${suffix}_glow.png`, glow.png(skins[name], skins[name].dull));
  });
  const folder = `neoforge/animations/entity/${id}/`;
  rmSync(new URL(folder, assets), { recursive: true, force: true });
  for (const [name, moves] of Object.entries(clips)) put(assets, folder + name + '.json', JSON.stringify(moves) + '\n');
  console.log(`${id}: ${rig.bones.length} bones, ${quads} faces, ${sheet.tiles.length} tiles`);
}

