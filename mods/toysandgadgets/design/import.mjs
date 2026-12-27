// Take a portable snapshot of the owner's cuboids and textures. No game install is needed to build the viewer.
import { readFileSync, existsSync, writeFileSync } from 'node:fs';
import { items, extra } from './items.mjs';
const mcc = process.argv[2] + '/mod/assets/merrychristmascraft';
const blocks = {
  dark_oak_planks: 'walnut',
  spruce_planks: 'pine',
  deepslate: 'iron',
  packed_ice: 'frost',
  blue_ice: 'ice',
  flowering_azalea_leaves: 'olive',
  azalea_leaves: 'olive',
  red_wool: 'ribbon',
  white_wool: 'cream',
  stripped_spruce_log: 'rod_wood',
  spruce_log: 'walnut',
  blackstone: 'bore',
  mangrove_planks: 'handle',
  gold_block: 'brass',
};
const models = {},
  textures = {};
function texture(path) {
  if (path.startsWith('minecraft:')) path = 'block/gear_' + blocks[path.split('/').pop()];
  path = path.replace('merrychristmascraft:', '');
  if (!textures[path]) textures[path] = readFileSync(mcc + '/textures/' + path + '.png', 'base64');
  return path;
}
const gear = [
  'glider_sail',
  'glider_sail_left',
  'glider_bar',
  'glider_strut',
  'glider_keel',
  'chain_link',
  'rope_light',
  'rope_dark',
];
for (const id of [...items.filter((i) => i.group !== 'Pomysły').map((i) => i.id), ...gear, ...extra]) {
  const options = gear.includes(id) ? ['gear/' + id] : ['item/' + id + '_model', 'block/' + id, 'item/' + id];
  const path = options.map((k) => mcc + '/models/' + k + '.json').find(existsSync);
  if (!path) throw Error('Missing source model ' + id);
  const model = JSON.parse(readFileSync(path));
  if (!model.elements) {
    models[id] = { sprite: texture(model.textures.layer0) };
    continue;
  }
  const faces = ['east', 'west', 'up', 'down', 'south', 'north'];
  models[id] = {
    boxes: model.elements.map(({ from, to, rotation, faces: map }) => [
      from,
      to,
      rotation || null,
      faces.map((side) => {
        const f = map[side];
        if (!f) return null;
        const path = f.texture.startsWith('#') ? model.textures[f.texture.slice(1)] : f.texture;
        return [texture(path), f.uv || [0, 0, 16, 16], f.rotation || 0];
      }),
    ]),
  };
}
for (const name of [
  'paint_red',
  'paint_blue',
  'paint_golden',
  'teal',
  'bore',
  'walnut',
  'pine',
  'brass',
  'iron',
  'steel',
  'cream',
  'sail',
  'leather',
  'snow',
  'ribbon',
  'vine',
  'glass',
])
  texture('block/gear_' + name);
for (const [id, body] of Object.entries({ models, textures }))
  writeFileSync(
    'design/assets/' + id + '.json',
    '{\n' +
      Object.entries(body)
        .map(([id, obj]) => JSON.stringify(id) + ':' + JSON.stringify(obj))
        .join(',\n') +
      '\n}\n',
  );
for (const sound of ['hook/fly1', 'hook/winch', 'hook/bite1', 'glider/open', 'gun/snow1']) {
  writeFileSync(
    'design/assets/' + sound.split('/')[1] + '.ogg',
    readFileSync(process.argv[2] + '/sounds/assets/merrychristmascraft_sounds/sounds/' + sound + '.ogg'),
  );
}
