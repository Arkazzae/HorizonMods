// Builds the wiki into dist/wiki. Run it through tools/wiki, which first lets the mods write their resources.
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { encodePng } from '../mods/furnitureanddecor/design/lib/png.mjs';
import { art, signs } from './art.mjs';
import { creatures, potion, things } from './data.mjs';
import { mods } from './mods.mjs';
import { block, colour, inSlot, item, wearing } from './model.mjs';
import { site } from './pages.mjs';
import { split, texture } from './vault.mjs';

const { HorizonDraw } = globalThis;
const root = new URL('../', import.meta.url);
const out = new URL('dist/wiki/', root);
const files = new Map();
const put = (path, data) => void files.set(path, data);

/* --------------------------------------------------------------- icons */

const SIDE = 96;
const FINE = 4;
const water = { water: 0x385dc6, fire_resistance: 0xff9900, awkward: 0x385dc6 };

function flatIcon(layers) {
  const side = Math.max(...layers.map((l) => l.width));
  const data = new Uint8ClampedArray(side * side * 4);
  for (const l of layers)
    for (let y = 0; y < side; y++)
      for (let x = 0; x < side; x++) {
        const from = (Math.floor((y * l.height) / side) * l.width + Math.floor((x * l.width) / side)) * 4;
        const a = l.data[from + 3] / 255;
        const to = (y * side + x) * 4;
        const under = (data[to + 3] / 255) * (1 - a);
        if (!a) continue;
        for (let k = 0; k < 3; k++) data[to + k] = (l.data[from + k] * (l.tint?.[k] ?? 1) * a + data[to + k] * under) / (a + under);
        data[to + 3] = (a + under) * 255;
      }
  return encodePng(side, side, data);
}
const icons = new Map();
function icon(id) {
  if (icons.has(id)) return icons.get(id);
  const [plain, tint] = id.split('#');
  const kind = potion(plain);
  const look = kind || tint ? { flat: item('minecraft:potion').flat.map((l, i) => (i ? l : { ...l, tint: colour(Number(tint ?? water[kind])) })) } : item(plain);
  const path = `a/icon/${id.replace(':', '/').replace('#', '-')}.png`;
  if (!look) {
    console.warn(`! ${id} has no picture`);
    put(path, flatIcon([texture('minecraft:item/barrier')]));
  } else if (look.flat) put(path, flatIcon(look.flat));
  else {
    const sheet = HorizonDraw.sheet(SIDE * FINE, SIDE * FINE);
    HorizonDraw.draw(sheet, look.scene, inSlot(look.gui, SIDE * FINE));
    const { data } = HorizonDraw.shrink(sheet, FINE);
    put(path, encodePng(SIDE, SIDE, data));
  }
  icons.set(id, { src: '~/' + path, flat: !look || !!look.flat });
  return icons.get(id);
}

/* -------------------------------------------------------------- models */

/**
 * A model as a script, because pages opened from a disk may not fetch data. Numbers lose what nobody sees.
 * Textures go as packed pixels, because browsers that guard against tracking scramble what a page reads from a canvas.
 */
function script(key, scene, more = {}) {
  const short = (v) => Math.round(v * 1000) / 1000;
  const faces = scene.faces.map((f) => ({ ...f, p: f.p.map(short), uv: f.uv.map(short), ...(f.c && { c: f.c.map(short) }), lift: undefined }));
  const textures = scene.textures.map((t) => ({ width: t.width, height: t.height, clear: t.clear, pixels: deflateSync(t.data, { level: 9 }).toString('base64') }));
  put(`a/model/${key}.js`, `(globalThis.HorizonModels??={})[${JSON.stringify(key)}]=${JSON.stringify({ textures, faces, ...more })}`);
  return key;
}
function solid(thing) {
  const look = item(thing.id);
  const scene = look?.scene ?? (thing.block ? block(thing.id) : null);
  if (!scene) return null;
  const [pitch, yaw] = look?.scene ? (look.gui?.rotation ?? [30, 225]) : [20, 150];
  return script(`item/${thing.ns}/${thing.path}`, scene, { view: [pitch, yaw] });
}

/** A creature from the front and a little from above, as large as the picture allows. */
function shot(model, look, size) {
  const body = wearing(model, look);
  const calm = model.clips.find((c) => (model.calm ? c.name === model.calm : /^(idle|rest|walk)$/.test(c.name)));
  const bones = HorizonDraw.pose(model, calm, model.calm ? calm.length : 0.4);
  const turned = HorizonDraw.times(HorizonDraw.turn([0.3, 0, 0]), HorizonDraw.turn([0, -0.62, 0]));
  const [low, high] = HorizonDraw.bounds(body, bones.map((b) => b && HorizonDraw.times(turned, b)));
  const side = size * FINE;
  const scale = (side * 0.94) / Math.max(high[0] - low[0], high[1] - low[1]);
  const view = turned.map((v) => v * scale);
  [0, 1, 2].forEach((i) => (view[9 + i] = (-(low[i] + high[i]) / 2) * scale));
  const sheet = HorizonDraw.sheet(side, side);
  HorizonDraw.draw(sheet, body, view, bones);
  return encodePng(size, size, HorizonDraw.shrink(sheet, FINE).data);
}
const faces = new Map();
for (const c of creatures) {
  const path = `a/creature/${c.ns}/${c.path}`;
  const first = Math.max(0, c.path === 'sandman_red' ? c.model.looks.findIndex((l) => l.name === 'red') : 0);
  put(`${path}.png`, shot(c.model, first, 224));
  const looks = c.model.looks.map((l, i) => {
    put(`${path}-${i}.png`, shot(c.model, i, 64));
    return `~/${path}-${i}.png`;
  });
  script(`creature/${c.ns}/${c.path}`, c.model, { bones: c.model.bones.map(({ name, ...bone }) => bone), looks: c.model.looks, clips: c.model.clips, calm: c.model.calm, look: first, view: [17, -35] });
  faces.set(c, { portrait: `~/${path}.png`, looks });
}

/* --------------------------------------------------------------- pages */

const manifests = Object.fromEntries(mods.map((m) => [m.id, readFileSync(new URL(`mods/${m.id}/mod/horizon-mod.toml`, root), 'utf8')]));
const side = (id) => manifests[id].match(/^side = "(\w+)"/m)[1];
const version = { game: manifests.angler.match(/^game = "([^"]+)"/m)[1], horizon: readFileSync(new URL('README.md', root), 'utf8').match(/nightly-[\w-]+/)[0] };
const bodies = new Map([...things.values()].map((x) => [x.id, x.kind === 'egg' ? null : solid(x)]));
const tools = { icon, portrait: (c) => faces.get(c)?.portrait, looks: (c) => faces.get(c)?.looks ?? [], solid: (x) => bodies.get(x.id), side, version };

/** Addresses relative to where the page lies, so that it works from a disk and from any folder of a server. */
const settle = (path, text) => text.replaceAll('~/', '../'.repeat(path.split('/').length - 1) || './');
for (const lang of ['pl', 'en']) {
  const { pages, index } = site(lang, tools);
  for (const [path, text] of pages) put(path, settle(path, text));
  put(`a/search-${lang}.js`, `globalThis.HorizonIndex=${JSON.stringify(index)}`.replaceAll('"~/', '"'));
}
put('index.html', `<!doctype html><meta charset="utf-8"><title>HorizonMods wiki</title><script>location.replace((/^pl/i.test(navigator.language)?'pl':'en')+'/index.html')</script><p><a href="pl/index.html">Polski</a> · <a href="en/index.html">English</a></p>`);

/* ------------------------------------------------------------ pictures */

for (const [name, data] of Object.entries(art())) put(`a/art/${name}`, data);
for (const [name, data] of Object.entries(signs())) put(`a/${name}`, data);
for (const m of mods) {
  const banner = new URL(`docs/banners/${m.id}.png`, root);
  if (existsSync(banner)) put(`a/banner/${m.id}.png`, readFileSync(banner));
  const mark = new URL(`mods/${m.id}/mod/icon.png`, root);
  put(`a/mark/${m.id}.png`, existsSync(mark) ? readFileSync(mark) : files.get('a/favicon.png'));
}
const text = [...files].filter(([path]) => path.endsWith('.html')).map(([, t]) => t).join('');
for (const [, name] of new Set([...text.matchAll(/a\/img\/([\w/.-]+)/g)].map((m) => m[1])).entries()) put(`a/img/${name}`, readFileSync(new URL(`docs/${name}`, root)));

/* --------------------------------------------------- writing and checks */

rmSync(out, { recursive: true, force: true });
for (const [path, data] of files) {
  const file = new URL(path, out);
  mkdirSync(new URL('.', file), { recursive: true });
  writeFileSync(file, data);
}
cpSync(new URL('wiki/site/', root), new URL('a/', out), { recursive: true });
// Firefox takes no fonts from another folder of a disk, so the sheet carries them itself.
const sheet = readFileSync(new URL('wiki/site/style.css', root), 'utf8');
writeFileSync(new URL('a/style.css', out), sheet.replace(/url\((fonts\/[\w.-]+)\)/g, (_, font) => `url(data:font/${font.endsWith('ttf') ? 'ttf' : 'woff2'};base64,${readFileSync(new URL('wiki/site/' + font, root), 'base64')})`));
for (const font of readdirSync(new URL('a/fonts/', out))) if (!font.endsWith('.txt')) rmSync(new URL('a/fonts/' + font, out));

// Every address has to lead somewhere, and every anchor to a place on its page.
const exists = new Set([...files.keys(), ...readdirSync(new URL('wiki/site/', root), { recursive: true }).map((f) => 'a/' + f)]);
const anchors = new Map();
const idsOf = (path) => anchors.get(path) ?? anchors.set(path, new Set([...files.get(path).matchAll(/ id="([^"]+)"/g)].map((m) => m[1]))).get(path);
const broken = new Set();
for (const [path, page] of files) {
  if (!path.endsWith('.html')) continue;
  for (const [, target] of page.matchAll(/(?:href|src)="([^"]+)"/g)) {
    if (/^(?:https?:|data:)/.test(target)) continue;
    const [file, hash] = target.split('#');
    const to = file ? decodeURIComponent(new URL(file.split('?')[0], 'x:/' + path).pathname.slice(1)) : path;
    if (!exists.has(to)) broken.add(`${path} → ${target}`);
    else if (hash && !idsOf(to).has(hash)) broken.add(`${path} → ${target}`);
  }
}
const size = [...files.values()].reduce((n, d) => n + d.length, 0);
console.log(`${[...files.keys()].filter((p) => p.endsWith('.html')).length} pages, ${icons.size} icons, ${faces.size} creatures, ${(size / 1e6).toFixed(1)} MB in ${out.pathname}`);
if (broken.size) {
  console.error(`${broken.size} addresses lead nowhere:\n${[...broken].slice(0, 30).join('\n')}`);
  process.exitCode = 1;
}
