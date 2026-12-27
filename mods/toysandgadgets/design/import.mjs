import { deflateSync, crc32 } from 'node:zlib';
// Refresh just the six ported tools, their moving parts and the small material palette.
import { readFileSync, writeFileSync } from 'node:fs';
import { items, footwear } from './items.mjs';
const mcc = process.argv[2] + '/mod/assets/merrychristmascraft';
const read = (p) => readFileSync(mcc + '/' + p);
const models = {},
  textures = {};
function texture(s) {
  const path = s.replace('merrychristmascraft:', '');
  if (!textures[path]) textures[path] = read('textures/' + path + '.png').toString('base64');
  return path;
}
function copy(id, file) {
  const model = JSON.parse(read('models/' + file + '.json'));
  const faces = ['east', 'west', 'up', 'down', 'south', 'north'];
  models[id] = {
    display: model.display,
    boxes: model.elements.map(({ from, to, rotation, faces: map }) => [
      from,
      to,
      rotation || null,
      faces.map((side) => {
        const f = map[side];
        if (!f) return null;
        return [
          texture(f.texture.startsWith('#') ? model.textures[f.texture.slice(1)] : f.texture),
          f.uv || [0, 0, 16, 16],
          f.rotation || 0,
        ];
      }),
    ]),
  };
}
for (const { id } of items.filter((i) => !footwear.includes(i.id))) {
  copy(id, 'item/' + id + '_model');
  texture('item/' + id);
}
for (const [, id] of readFileSync('mod/src/gear_models.rs', 'utf8').matchAll(/^\s+\w+\s+"(\w+)",/gm)) {
  if (!['skate', 'slime_boot'].includes(id)) copy(id, 'gear/' + id);
}
for (const name of ['iron', 'steel', 'leather', 'walnut', 'brass', 'bore', 'cream', 'snow'])
  texture('block/gear_' + name);
const num = (n) => {
  const out = Buffer.alloc(4);
  out.writeUInt32BE(n);
  return out;
};
function chunk(id, body) {
  const data = Buffer.concat([Buffer.from(id), body]);
  return Buffer.concat([num(body.length), data, num(crc32(data))]);
}
function pixels(colors) {
  const rgb = colors.map((c) => Buffer.from(c, 'hex'));
  const scan = [];
  for (let y = 0; y < 16; y++) {
    scan.push(Buffer.of(0));
    for (let x = 0; x < 16; x++) {
      const k = (x * 17 + y * 31 + x * y * 3) % 23;
      scan.push(rgb[k < 2 ? 0 : k < 7 ? 1 : k < 21 ? 2 : 3]);
    }
  }
  return Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'),
    chunk('IHDR', Buffer.concat([num(16), num(16), Buffer.of(8, 2, 0, 0, 0)])),
    chunk('IDAT', deflateSync(Buffer.concat(scan))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}
const palette = {
  skate_red: ['76212a', 'a72a31', 'c94437', 'e85c49'],
  gel: ['4d9946', '66b94b', '7acc59', 'a5e576'],
  gel_dark: ['23734b', '309151', '40a753', '61c75b'],
  gel_light: ['76c451', '9fe26a', 'aff581', 'dafb99'],
  gel_eye: ['0b3728', '154733', '1e5031', '205637'],
};
for (const [id, p] of Object.entries(palette)) textures['block/' + id] = pixels(p).toString('base64');
for (const [id, body] of Object.entries({ models, textures }))
  writeFileSync(
    'design/assets/' + id + '.json',
    '{\n' +
      Object.entries(body)
        .map(([id, obj]) => JSON.stringify(id) + ':' + JSON.stringify(obj))
        .join(',\n') +
      '\n}\n',
  );
for (const sound of [
  'hook/fly1',
  'hook/winch',
  'hook/bite1',
  'hook/slip1',
  'glider/open',
  'gun/snow1',
  'gun/musket1',
]) {
  writeFileSync(
    'design/assets/' + sound.split('/')[1] + '.ogg',
    readFileSync(process.argv[2] + '/sounds/assets/merrychristmascraft_sounds/sounds/' + sound + '.ogg'),
  );
}
