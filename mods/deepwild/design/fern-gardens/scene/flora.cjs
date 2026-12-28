const { encodePng, decodePng } = require('../../../../furnitureanddecor/design/lib/png.mjs');
const fs = require('fs');
const base = 'dist/fern-gardens/scene/deepwild/assets/deepwild/',
  data = 'dist/fern-gardens/scene/deepwild/data/deepwild/';
function save(file, content) {
  fs.mkdirSync(require('path').dirname(file), { recursive: true });
  fs.writeFileSync(file, content);
}
const json = (f, c) => save(f + '.json', JSON.stringify(c, null, 2));
const leaf = ['173934', '23503d', '306746', '468249', '639951', '8abb58', 'afd46d', 'd0e789'];
const rgb = (hex) => hex.match(/../g).map((s) => parseInt(s, 16));
const garden = (k, light = 0, model, leaf = false) => {
  let ref = 'deepwild:block/' + k;
  json(data + 'horizon/block/' + k, {
    template: 'minecraft:' + (leaf ? 'glass' : 'poppy'),
    properties: { occludes: false, light },
    ...(leaf
      ? {}
      : { collision_shapes: { default: [] }, shapes: { default: [[0.08, 0, 0.08, 0.92, 1, 0.92]] } }),
  });
  json(base + 'models/block/' + k, model ?? { parent: 'minecraft:block/cross', textures: { cross: ref } });
  json(base + 'blockstates/' + k, { variants: { '': { model: ref } } });
  json(base + 'models/item/' + k, { parent: 'minecraft:item/generated', textures: { layer0: ref } });
  json(base + 'items/' + k, { model: { type: 'minecraft:model', model: 'deepwild:item/' + k } });
};
const store = (k, p) => save(base + 'textures/block/' + k + '.png', encodePng(16, 16, p));
for (let n of [2, 3]) {
  let H = 16 * n,
    p = Buffer.alloc(64 * H);
  function dab(x, y, i) {
    x = Math.round(x);
    y = Math.round(y);
    if (x < 0 || x >= 16 || y < 0 || y >= H) return;
    p.set([...rgb(leaf[Math.min(7, Math.max(0, i))]), 255], ((H - 1 - y) * 16 + x) * 4);
  }
  function frond(side, y0, dx, dy, x0, hue, hang = 0) {
    let last = 0;
    for (let i = 0; i < dy; i++) {
      let f = i / dy,
        u = x0 + side * Math.round(dx * f ** 1.25),
        y = y0 + i - Math.floor(hang * f ** 4);
      let tone = hue + Math.floor(2.5 * f),
        l = Math.ceil((0.4 + 0.7 * Math.sin(Math.PI * f)) * (dy > 16 ? 3 : 2) * (1 - 0.75 * f * f));
      dab(u, y, tone - 1);
      if (i > 1 && i % 3 !== 0) {
        let s = i % 3 === 1 ? 1 : -1;
        for (let b = 1; b <= l; b++) dab(u + s * b, y + Math.floor((b + 1) * 0.7), tone + (b == l ? 1 : 0));
      }
      if (last !== u && i > 0) dab(u, y - 1, tone);
      last = u;
    }
    dab(last, y0 + dy - hang, hue + 3);
  }
  frond(1, 0, 6, H - 7, 8, 2, 2);
  frond(-1, 0, 6, H - 4, 8, 1, 1);
  frond(-1, 0, 2, H - 2, 8, 3);
  frond(1, 0, 1, H - 9, 8, 2);
  frond(-1, 0, 6, Math.round(H * 0.56), 7, 1, 3);
  frond(1, 0, 6, Math.round(H * 0.6), 8, 3, 3);
  frond(1, 0, 6, Math.round(H * 0.36), 8, 2, 3);
  frond(-1, 0, 6, Math.round(H * 0.33), 7, 3, 2);
  for (let y = 0; y < 4; y++) for (let x = 6; x < 10; x++) dab(x, y, ((x + y) % 3) + 1);
  for (let j = 0; j < n; j++) {
    const name = 'river_fern_' + n + '_' + j,
      q = p.subarray(1024 * (n - 1 - j), 1024 * (n - j));
    store(name, q);
    garden(name);
  }
}
const m = process.env.MCC;
for (let [id, l] of [
  ['glowcaps', 8],
  ['lamp_plant', 10],
  ['glowing_vines', 8],
]) {
  const model = JSON.parse(
    fs
      .readFileSync(m + '/models/block/' + id + '.json', 'utf8')
      .replaceAll('merrychristmascraft:', 'deepwild:'),
  );
  for (let el of model.elements) if (el.light_emission) el.light_emission = l;
  garden(id, l, model);
  for (let k of [id, id + '_glow'])
    fs.copyFileSync(m + '/textures/block/' + k + '.png', base + 'textures/block/' + k + '.png');
}
const source = decodePng(fs.readFileSync(m + '/textures/block/willow_leaves.png')),
  leaves = Buffer.alloc(1024);
let greens = ['1e4537', '2a5a43', '42794f', '558c50', '6d9d52', '98b75c', 'b7c967', 'd2df92'];
for (let i = 0; i < 256; i++) {
  const pixel = source.at(i % 16, Math.floor(i / 16));
  if (!pixel) continue;
  const [r, g] = rgb(pixel.slice(1));
  let t = Math.max(0, Math.min(7, Math.floor(((r + g) * 0.5 - 72) / 23)));
  leaves.set([...rgb(greens[t]), 255], 4 * i);
}
store('willow_fronds', leaves);
garden(
  'willow_fronds',
  0,
  {
    parent: 'minecraft:block/cube_all',
    render_type: 'minecraft:cutout',
    textures: { all: 'deepwild:block/willow_fronds' },
  },
  true,
);
json(data + 'worldgen/feature/fern_gardens', { type: 'deepwild:fern_gardens' });
json(data + 'worldgen/placed_feature/fern_gardens', { feature: 'deepwild:fern_gardens', placement: [] });
