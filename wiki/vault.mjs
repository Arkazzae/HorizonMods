// Files of the game and of all mods behind one path, `assets/<namespace>/…` or `data/<namespace>/…`.
// The game's own files are read from the copy installed on this computer and never stored in the repository.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { inflateRawSync, inflateSync } from 'node:zlib';
import { order } from './mods.mjs';

const root = new URL('../', import.meta.url);
const version = '26.4.1';
const game = process.env.MINECRAFT_DIR ?? `${homedir()}/.local/share/horizon-launcher/minecraft`;

/** The central directory of a ZIP file, by name. */
function openZip(path) {
  const file = readFileSync(path);
  let end = file.length - 22;
  while (file.readUInt32LE(end) !== 0x06054b50) end--;
  const entries = new Map();
  for (let n = file.readUInt16LE(end + 10), at = file.readUInt32LE(end + 16); n--; ) {
    const [name, extra, comment] = [28, 30, 32].map((o) => file.readUInt16LE(at + o));
    entries.set(file.toString('utf8', at + 46, at + 46 + name), { at: file.readUInt32LE(at + 42), size: file.readUInt32LE(at + 20), method: file.readUInt16LE(at + 10) });
    at += 46 + name + extra + comment;
  }
  return {
    names: [...entries.keys()],
    read(name) {
      const e = entries.get(name);
      if (!e) return null;
      const from = e.at + 30 + file.readUInt16LE(e.at + 26) + file.readUInt16LE(e.at + 28);
      const data = file.subarray(from, from + e.size);
      return e.method ? inflateRawSync(data) : data;
    },
  };
}

const jarPath = `${game}/versions/${version}/${version}.jar`;
if (!existsSync(jarPath)) throw Error(`Minecraft ${version} is not in ${game}. Set MINECRAFT_DIR to the folder with versions/ and assets/.`);
const jar = openZip(jarPath);

// Which mods put files into a namespace.
const owners = new Map();
for (const mod of order)
  for (const kind of ['assets', 'data']) {
    const dir = new URL(`mods/${mod}/mod/${kind}/`, root);
    if (existsSync(dir)) for (const ns of readdirSync(dir)) owners.set(`${kind}/${ns}`, [...(owners.get(`${kind}/${ns}`) ?? []), new URL(`${ns}/`, dir)]);
  }

/** Every file at this path: of the game first, then of each mod. */
function all(path) {
  const [kind, ns, ...rest] = path.split('/');
  const ours = (owners.get(`${kind}/${ns}`) ?? []).map((dir) => new URL(rest.join('/'), dir)).filter((f) => existsSync(f));
  return [jar.read(path), ...ours.map((f) => readFileSync(f))].filter(Boolean);
}
const cache = new Map();
const once = (key, make) => (cache.has(key) ? cache : cache.set(key, make())).get(key);

/** Splits `ns:path`, the game's own namespace when there is none. */
export const split = (id) => (id.includes(':') ? id.split(':') : ['minecraft', id]);
export const full = (id) => split(id).join(':');
export const json = (path) => once(path, () => { const f = all(path).at(-1); return f ? JSON.parse(f) : null; });

/** IDs under a folder of a mod's data, such as `horizon/item`. */
export function list(mod, folder, kind = 'data') {
  const out = [];
  const walk = (dir, ns, path) => {
    for (const e of existsSync(dir) ? readdirSync(dir, { withFileTypes: true }) : [])
      if (e.isDirectory()) walk(new URL(e.name + '/', dir), ns, path + e.name + '/');
      else if (e.name.endsWith('.json')) out.push(`${ns}:${path}${e.name.slice(0, -5)}`);
  };
  const base = new URL(`mods/${mod}/mod/${kind}/`, root);
  for (const ns of existsSync(base) ? readdirSync(base) : []) walk(new URL(`${ns}/${folder}/`, base), ns, '');
  return out.sort();
}

/** The items of a tag without its `#`, tags inside it included. */
export function tag(id, registry = 'item') {
  return once(`tag ${registry} ${id}`, () => {
    const [ns, path] = split(id);
    const values = all(`data/${ns}/tags/${registry}/${path}.json`).flatMap((f) => JSON.parse(f).values);
    return [...new Set(values.map((v) => v.id ?? v).flatMap((v) => (v[0] === '#' ? tag(v.slice(1), registry) : [full(v)])))];
  });
}

/* ---------------------------------------------------------------- names */

const index = JSON.parse(readFileSync(`${game}/assets/indexes/${readdirSync(`${game}/assets/indexes`).sort().at(-1)}`)).objects;
const asset = (path) => { const { hash } = index[path]; return readFileSync(`${game}/assets/objects/${hash.slice(0, 2)}/${hash}`); };
export const languages = ['pl', 'en'];
const words = { en: { ...json('assets/minecraft/lang/en_us.json') }, pl: JSON.parse(asset('minecraft/lang/pl_pl.json')) };
for (const key of owners.keys())
  if (key.startsWith('assets/') && key !== 'assets/minecraft')
    for (const [lang, file] of [['en', 'en_us'], ['pl', 'pl_pl']]) Object.assign(words[lang], json(`${key}/lang/${file}.json`));

/** A text of the game in both languages, or null. */
export const text = (key) => (words.en[key] ? { en: words.en[key], pl: words.pl[key] ?? words.en[key] } : null);

/* -------------------------------------------------------------- pictures */

/** Any PNG without interlacing as `{ width, height, data }` with four bytes for each pixel. */
export function decode(file) {
  const [width, height] = [file.readUInt32BE(16), file.readUInt32BE(20)];
  const [depth, type] = [file[24], file[25]];
  if (file[28]) throw Error('An interlaced PNG');
  const parts = [];
  let palette, clear;
  for (let at = 8; at < file.length; ) {
    const size = file.readUInt32BE(at);
    const body = file.subarray(at + 8, at + 8 + size);
    const name = file.toString('latin1', at + 4, at + 8);
    if (name === 'IDAT') parts.push(body);
    if (name === 'PLTE') palette = body;
    if (name === 'tRNS') clear = body;
    at += size + 12;
  }
  const raw = inflateSync(Buffer.concat(parts));
  const channels = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 }[type];
  const row = Math.ceil((width * channels * depth) / 8);
  const step = Math.max(1, (channels * depth) >> 3);
  const px = new Uint8Array(row * height);
  for (let y = 0; y < height; y++)
    for (let i = 0, filter = raw[y * (row + 1)]; i < row; i++) {
      const left = i < step ? 0 : px[y * row + i - step];
      const up = y ? px[(y - 1) * row + i] : 0;
      const corner = y && i >= step ? px[(y - 1) * row + i - step] : 0;
      const p = left + up - corner;
      const [a, b, c] = [Math.abs(p - left), Math.abs(p - up), Math.abs(p - corner)];
      px[y * row + i] = raw[y * (row + 1) + 1 + i] + [0, left, up, (left + up) >> 1, a <= b && a <= c ? left : b <= c ? up : corner][filter];
    }
  const sample = (x, y, c) => {
    const bit = (x * channels + c) * depth;
    const byte = px[y * row + (bit >> 3)];
    return depth >= 8 ? byte : (byte >> (8 - depth - (bit & 7))) & ((1 << depth) - 1);
  };
  const scale = depth < 8 ? 255 / ((1 << depth) - 1) : 1;
  const data = new Uint8ClampedArray(width * height * 4);
  for (let y = 0, o = 0; y < height; y++)
    for (let x = 0; x < width; x++, o += 4) {
      const v = Array.from({ length: channels }, (_, c) => sample(x, y, c));
      if (type === 3) data.set([...palette.subarray(v[0] * 3, v[0] * 3 + 3), clear?.[v[0]] ?? 255], o);
      else if (channels < 3) {
        const key = clear && clear.readUInt16BE(0) === v[0];
        data.set([v[0] * scale, v[0] * scale, v[0] * scale, key ? 0 : (v[1] ?? 255)], o);
      } else data.set([v[0], v[1], v[2], v[3] ?? 255], o);
    }
  return { width, height, data };
}

/** The first frame of a texture, `ns:block/stone`, or null. */
export const texture = (id) =>
  once('texture ' + id, () => {
    const [ns, path] = split(id);
    const file = all(`assets/${ns}/textures/${path}.png`).at(-1);
    if (!file) return null;
    const picture = decode(file);
    const meta = all(`assets/${ns}/textures/${path}.png.mcmeta`).at(-1);
    if (!meta || !JSON.parse(meta).animation) return picture;
    const side = JSON.parse(meta).animation.height ?? Math.min(picture.width, picture.height);
    return { width: picture.width, height: side, data: picture.data.slice(0, picture.width * side * 4) };
  });
