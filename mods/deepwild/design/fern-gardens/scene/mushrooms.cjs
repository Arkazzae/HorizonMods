const { encodePng } = require('../../../../furnitureanddecor/design/lib/png.mjs');
// Original 16 px atlas per mushroom. Each pixel corresponds to one model unit.
const fs = require('node:fs');
const dir = 'dist/fern-gardens/scene/DeepwildFungi/',
  ns = dir + 'assets/minecraft/',
  deep = 'dist/fern-gardens/scene/deepwild/assets/deepwild/';
function save(file, content) {
  fs.mkdirSync(require('path').dirname(file), { recursive: true });
  fs.writeFileSync(file, content);
}
const json = (f, c) => save(f, JSON.stringify(c, null, 2) + '\n');
json(dir + 'pack.mcmeta', {
  pack: { description: 'Deepwild | 3D Mushrooms • Grzyby 3D', min_format: [104, 0], max_format: [104, 0] },
});
const packs = {
  red_mushroom: ['84141a a61920 b51f23 cb2629 db3635 e4473b eed8af fff4d7', 'ae8862 d5aa77 edcc99 f7e1b5'],
  brown_mushroom: ['644037 714a3f 805747 91654d a87559 b68966 c79775 d4aa86', '93705d ab8165 c59c7b e0b694'],
  crimson_fungus: ['65101f 801627 951f24 a92820 c2341c d7521d ed6d17 ff9b30', '451625 61162c 83213c a34246'],
  warped_fungus: ['10464d 085357 006568 047579 008986 09a59a ce5526 f77930', '301a2c 452436 5c2944 893948'],
  glowcaps: ['123640 18515b 19696d 208384 35a8a0 58ccc0 97ddd3 c2f5df', '30554c 56867a 8eb6a1 b7d1b3'],
};
const rgb = (h) => h.split(' ').map((s) => [...s.match(/../g).map((k) => parseInt(k, 16)), 255]);
function texture(k) {
  const [p, t] = packs[k].map(rgb),
    png = Buffer.alloc(1024);
  const set = (x, y, rgb) => png.set(rgb, (y * 16 + x) * 4);
  for (let y = 0; y < 16; y++)
    for (let x = 0; x < 16; x++) {
      let n = (x * 7 + y * 41 + x * y * 3 + Math.floor(x / 2) * 3) % 17;
      let c;
      if (x < 8 && y < 8) c = p[3 + (n < 3 ? -1 : n > 12 ? 1 : 0) + (x + y < 7 ? 1 : 0)];
      else if (x < 8) c = p[Math.min(5, (y % 4 === 0 ? 3 : y % 4 === 3 ? 1 : 2) + (n % 3))];
      else if (y < 8) c = t[Math.max(0, Math.min(3, 1 + (x % 2) + (n < 3 ? 1 : 0) - (y > 5 ? 1 : 0)))];
      else if (k === 'glowcaps') c = p[6 + (n % 2)];
      else c = t[n % 4 === 1 ? 2 : 1];
      set(x, y, c);
    }
  let spots = {
    red_mushroom: [
      [1, 1],
      [2, 1],
      [1, 2],
      [5, 0],
      [4, 3],
      [5, 3],
      [4, 4],
      [0, 5],
      [2, 6],
      [1, 8],
      [2, 8],
      [2, 9],
      [5, 10],
      [4, 12],
      [0, 13],
      [3, 14],
    ],
    brown_mushroom: [
      [1, 1],
      [2, 1],
      [1, 2],
      [3, 2],
      [5, 4],
      [4, 4],
      [0, 8],
      [1, 8],
      [3, 10],
      [5, 13],
    ],
    crimson_fungus: [
      [0, 1],
      [1, 1],
      [1, 2],
      [3, 4],
      [4, 4],
      [4, 0],
      [4, 1],
      [0, 8],
      [1, 9],
      [1, 10],
      [4, 8],
      [5, 9],
      [2, 12],
      [0, 13],
      [4, 14],
      [6, 12],
    ],
    warped_fungus: [
      [1, 4],
      [1, 3],
      [2, 3],
      [4, 0],
      [5, 1],
      [4, 1],
      [0, 0],
      [5, 5],
      [6, 5],
      [0, 9],
      [1, 9],
      [1, 10],
      [4, 8],
      [5, 8],
      [4, 13],
      [1, 14],
      [6, 14],
    ],
    glowcaps: [
      [1, 1],
      [1, 2],
      [2, 1],
      [3, 3],
      [4, 0],
      [0, 4],
      [5, 5],
      [0, 10],
      [2, 8],
      [4, 9],
      [4, 10],
      [1, 13],
      [5, 14],
    ],
  }[k];
  spots.forEach(([x, y], i) => set(x, y, p[6 + Number(i % 3 !== 0)]));
  return encodePng(16, 16, png);
}
const D = ['up', 'down', 'north', 'south', 'west', 'east'];
function model(k, potted = false) {
  let deepwild = k === 'glowcaps',
    texture = deepwild ? 'deepwild:block/river_caps' : 'minecraft:block/deepwild/' + k;
  let m = {
    parent: 'minecraft:block/block',
    ambientocclusion: true,
    textures: { particle: texture, skin: texture },
    elements: [],
  };
  function box(x0, y0, z0, x1, y1, z1, part, em = 0, flip = 0) {
    let w = x1 - x0,
      d = z1 - z0,
      h = y1 - y0;
    let faces = {};
    for (let f of D) {
      let a = ['west', 'east'].includes(f) ? d : w,
        b = ['up', 'down'].includes(f) ? d : h,
        tex = '#skin';
      let [u, v] =
        f === 'up' ? [0, 0] : f === 'down' ? [8, 8] : [0, (D.indexOf(f) + flip) % 2 === 0 ? 8 : 12];
      if (part === 'stem') [u, v] = [8 + (D.indexOf(f) % 3) * 2, 0];
      if (part === 'glow') [u, v] = [8, 8];
      if (part === 'pot') {
        tex = '#clay';
        [u, v] = [5, 10];
      }
      if (part === 'soil') {
        tex = '#dirt';
        [u, v] = [5, 5];
      }
      if (part === 'skirt') v = f === 'down' ? 8 : f === 'up' ? 0 : 10;
      faces[f] = { uv: [u, v, u + a, v + b], texture: tex };
      if (part === 'cap' && f === 'up' && flip) faces[f].rotation = 90 * flip;
    }
    if (potted && part !== 'pot' && part !== 'soil') {
      const narrow = (v) => (v - 8) * 0.875 + 8;
      x0 = narrow(x0);
      x1 = narrow(x1);
      z0 = narrow(z0);
      z1 = narrow(z1);
      y0 = 5 + y0 * 0.875;
      y1 = 5 + y1 * 0.875;
    }
    let e = { from: [x0, y0, z0], to: [x1, y1, z1], faces };
    if (em) e.light_emission = em;
    m.elements.push(e);
  }
  if (potted) {
    m.textures.clay = 'minecraft:block/flower_pot';
    m.textures.dirt = 'minecraft:block/dirt';
    box(5, 0, 5, 11, 5, 11, 'pot');
    box(6, 4.99, 6, 10, 5.02, 10, 'soil');
    for (let x of [5, 10]) box(x, 5, 5, x + 1, 6, 11, 'pot');
    for (let z of [5, 10]) box(6, 5, z, 10, 6, z + 1, 'pot');
  }
  if (deepwild) {
    for (let [x, z, height, size, width, rotation] of [
      [6, 9, 7, 6, 2, 0],
      [11.5, 6.5, 5, 5, 1, 1],
      [5, 3, 3, 4, 1, 3],
    ]) {
      const b = size / 2,
        w = width / 2;
      box(x - w, 0, z - w, x + w, height, z + w, 'stem');
      box(x - b + 0.5, height, z - b + 0.5, x + b - 0.5, height + 1, z + b - 0.5, 'glow', 9);
      box(x - b, height + 1, z - b, x + b, height + 3, z + b, 'cap', 0, rotation);
      if (size > 4)
        box(x - b + 1, height + 3, z - b + 1, x + b - 1, height + 4, z + b - 1, 'cap', 0, rotation);
    }
  } else if (k === 'brown_mushroom') {
    box(7, 0, 7, 9, 2, 9, 'stem');
    box(5, 2, 5, 11, 4, 11, 'cap');
  } else if (k === 'red_mushroom') {
    box(7, 0, 7, 9, 3, 9, 'stem');
    box(5, 3, 5, 11, 6, 11, 'cap');
  } else if (k === 'crimson_fungus') {
    box(7, 0, 7, 9, 4, 9, 'stem');
    box(4.5, 4, 4.5, 11.5, 6, 11.5, 'skirt');
    box(5.5, 6, 5.5, 10.5, 9, 10.5, 'cap');
  } else {
    box(7, 0, 7, 9, 5, 9, 'stem');
    box(4.5, 5, 4.5, 11.5, 8, 11.5, 'cap');
  }
  return m;
}
for (let k in packs) {
  if (k === 'glowcaps') {
    save(deep + 'textures/block/river_caps.png', texture(k));
    json(deep + 'models/block/glowcaps.json', model(k));
    json(deep + 'models/item/glowcaps.json', {
      parent: 'deepwild:block/glowcaps',
      display: { gui: { rotation: [30, 225, 0], translation: [0, 1, 0], scale: [0.97, 0.97, 0.97] } },
    });
    continue;
  }
  save(ns + 'textures/block/deepwild/' + k + '.png', texture(k));
  for (let pot of [false, true])
    json(ns + 'models/block/' + (pot ? 'potted_' : '') + k + '.json', model(k, pot));
  json(ns + 'models/item/' + k + '.json', {
    parent: 'minecraft:block/' + k,
    display: {
      gui: {
        rotation: [25, 225, 0],
        translation: [0, k === 'brown_mushroom' ? 6 : 4, 0],
        scale: [1.55, 1.55, 1.55],
      },
      ground: { translation: [0, 3, 0], scale: [0.75, 0.75, 0.75] },
      fixed: { rotation: [0, 180, 0], translation: [0, 4, 0], scale: [1.5, 1.5, 1.5] },
      firstperson_righthand: { rotation: [15, 30, 0], translation: [0, 5, 0], scale: [1.05, 1.05, 1.05] },
      thirdperson_righthand: { rotation: [20, 45, 0], translation: [0, 5, 0], scale: [0.85, 0.85, 0.85] },
    },
  });
}
