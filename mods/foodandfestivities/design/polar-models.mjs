import {mkdirSync, readFileSync, writeFileSync} from 'node:fs';
import {dirname, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';
import {glassPane, vanillaModels} from './food/export-vanilla.mjs';
import {swatch} from './food/swatches.mjs';
import {polarItems, polarTiles} from './food/polar.mjs';
import './food/ferns.mjs';
import './food/mushrooms.mjs';
import './food/brood.mjs';
import './food/crystals.mjs';
import './food/fields.mjs';

// These fill the bowl, so each has a picture of its whole surface.
const surfaces = new Set(['chowder', 'forager', 'pizza_top']);
const soups = ['glacier_chowder', 'foragers_soup', 'burrower_broth', 'tomato_soup', 'bigos', 'strawberry_rice', 'popcorn'];

// Standalone art export. These designs do not register items or recipes.
const layered = new Set([
  'sugarice',
  'honey',
  'bowl_dark',
  'pine',
  'bun',
  'loaf_gold',
  'pancake',
  'pancake_in',
  'jam_dark',
  'roll_crust',
  'leather',
]);

function coordinates([x, , z, X, Y, Z, m], side, defaultUV) {
  const top = side === 'up',
    end = side === 'east' || side === 'west';
  const w = end ? Z - z : X - x,
    h = defaultUV[3] - defaultUV[1];
  let u = Math.min(16 - w, Math.floor(end ? z : x)),
    v = defaultUV[1];
  if (surfaces.has(m) && top) {
    // Align the three pieces of broth so the ingredients cross their seams.
    u = x;
    v = z;
  } else if (m.startsWith('soup_')) {
    // The picture of the pot begins where the broth does.
    u = top ? x - 3 : 1;
    v = top ? z - 3 : 1;
  } else if (m === 'cup') v = top ? 0 : 1;
  else if (m === 'copper' || m === 'tin_band') v = top ? 2 : 1;
  else if (m === 'plate' && top) v = z;
  else if (layered.has(m)) v = Math.min(16 - h, Math.max(0, top ? z - 2 : 9 - Y));
  return [u, v, u + w, v + h].map((n) => Number(n.toFixed(4)));
}

function texture(material) {
  if (material === 'pane') return glassPane();
  const pixels = polarTiles[material] ?? swatch(material);
  if (pixels) return texturePng([pixels]);
  return readFileSync(new URL('./food/gear_' + material + '.png', import.meta.url));
}

export function polarAssets() {
  const files = new Map();
  const models = vanillaModels(Object.values(polarItems), (item) => [item.parts.flat()]);
  for (const [id, model] of Object.entries(models)) {
    const item = polarItems[id],
      boxes = item.parts.flat();
    model.parent = 'minecraft:block/block';
    const bowl = {rotation: [24, 18, -6], translation: [-1.6, 5.5, 0], scale: [0.48, 0.48, 0.48]};
    model.display = {
      firstperson_righthand: {rotation: [12, 20, -8], translation: [1, 3, 1], scale: [0.64, 0.64, 0.64]},
      thirdperson_righthand: {rotation: [30, 5, 0], translation: [0, 3, 1], scale: [0.55, 0.55, 0.55]},
    };
    if (soups.includes(id)) {
      model.display.firstperson_righthand = bowl;
      model.display.firstperson_lefthand = bowl;
    }
    if (id === 'geode_cookie') {
      // Turns the crystals to whoever holds it.
      const open = {rotation: [8, -28, -4], translation: [0.5, 3.4, 0.5], scale: [0.5, 0.5, 0.5]};
      model.display.firstperson_righthand = open;
    }
    model.elements.forEach(({faces}, i) => {
      const box = boxes[i],
        key = faces.up.texture.slice(1);
      const path = 'item/polar/' + key;
      model.textures[key] = 'foodandfestivities:' + path;
      const filename = 'textures/' + path + '.png';
      if (!files.has(filename)) files.set(filename, texture(box[6]));
      for (const [side, face] of Object.entries(faces)) face.uv = coordinates(box, side, face.uv);
    });
    model.textures.particle = model.textures[model.elements[0].faces.up.texture.slice(1)];
    files.set('models/item/' + id + '_held.json', JSON.stringify(model, null, 2) + '\n');
  }
  return files;
}

if (import.meta.main) {
  const root = fileURLToPath(
    new URL('../../../dist/foodandfestivities-polar/assets/foodandfestivities/', import.meta.url),
  );
  for (const [path, data] of polarAssets()) {
    const output = resolve(root, path);
    mkdirSync(dirname(output), {recursive: true});
    writeFileSync(output, data);
  }
  console.log('Polar models and textures written to ' + root);
}
