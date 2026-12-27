// Optional refresh from the owner's checkout. Keep the compact source snapshot
// in the gallery so inspecting and packaging it never requires the game tree.
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
const root = pathToFileURL(resolve(process.argv[2]) + '/');
const { Ent, punkt, TEX } = await import(new URL('tools/mobs/lib/prototype.mjs', root));
const { decodePng } = await import(new URL('tools/content/lib/png.mjs', root));
const assets = new URL('mod/assets/merrychristmascraft/', root);
const read = (path) => readFileSync(new URL(path, assets));
const dest = (name) => new URL(name, import.meta.url);
const textures = {},
  parts = {},
  entities = {};
function texture(key, pixels) {
  if (textures[key]) return;
  const palette = [null, ...new Set(pixels.filter(Boolean))];
  if (palette.length > 63) throw Error(key);
  textures[key] = [
    palette,
    pixels
      .map((c) => '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ-_'[palette.indexOf(c || null)])
      .join(''),
  ];
}
function png(key, path) {
  if (textures[key]) return;
  const image = decodePng(read('textures/' + path + '.png'), key);
  texture(
    key,
    Array.from({ length: 256 }, (_, i) => image.at(i % 16, i >> 4)),
  );
}
const catalog = readFileSync(dest('catalog.js'), 'utf8');
for (const [, id] of catalog.matchAll(/items\/(\w+)\.png/g)) {
  writeFileSync(dest('items/' + id + '.png'), read('textures/item/' + id + '.png'));
  png(id, 'item/' + id);
}
for (const name of [
  'rod_butt',
  'rod_reel',
  'rod_crank',
  'rod_spool',
  'rod_thick_eye',
  'rod_thick',
  'rod_thin_eye',
  'rod_thin',
  'rod_tip',
  'bobber',
  'album_body',
  'album_cover',
  'album_leaf',
  'album_line',
  'album_bobber',
  'fish_album_model',
]) {
  const path = (name === 'fish_album_model' ? 'item/' : 'gear/') + name;
  const data = JSON.parse(read('models/' + path + '.json'));
  parts[name] = data.elements.map(({ from, to, faces, rotation }) => {
    if (rotation) throw Error(path);
    const sides = ['east', 'west', 'up', 'down', 'south', 'north'].map((side) => {
      const face = faces[side];
      if (!face) return null;
      const key = face.texture.slice(1);
      png(key, data.textures[key].split(':')[1]);
      return [key, ...face.uv, face.rotation || 0];
    });
    return [from, to, sides];
  });
}
const layers = Object.keys(TEX);
for (const [id, n] of Object.entries({
  glow_fish: 'rybka',
  golden_glow_fish: 'rybka_zlota',
  blind_fish: 'rybka_glebinowa',
  anglerfish: 'zabnica',
  wolffish: 'zebacz',
  greenland_shark: 'rekin_polarny',
})) {
  const e = new Ent({ n });
  e.licz(0);
  const mesh = e.siatka,
    d = mesh.dane,
    quads = [];
  for (const { id: bone, od, ile } of mesh.kosci)
    for (let i = od * 9; i < (od + ile) * 9; i += 54) {
      const pos = (offset) => {
        const [x, y, z] = punkt(e.M[bone], d.slice(i + offset, i + offset + 3));
        return [-z, y, x].map((v) => +(v * 16).toFixed(5));
      };
      const name = layers[d[i + 5]];
      texture(name, TEX[name].c);
      const uv = (offset) => d[i + offset] * 16;
      quads.push([pos(0), pos(9), pos(45), [name, uv(3), uv(4), uv(21), uv(22), 0]]);
    }
  entities[id] = quads;
}
writeFileSync(
  dest('mcc.js'),
  '// Source models and 16 × 16 materials from MerryChristmasCraft. See import-mcc.mjs.\n' +
    Object.entries({ textures, parts, entities })
      .map(
        ([name, data]) =>
          'const ' +
          name +
          ' = {\n' +
          Object.entries(data)
            .map(([k, v]) => JSON.stringify(k) + ':' + JSON.stringify(v))
            .join(',\n') +
          '\n};',
      )
      .join('\n') +
    '\n',
);
