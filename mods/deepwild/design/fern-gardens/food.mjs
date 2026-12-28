import fs from 'node:fs';
import { dirname } from 'node:path';
import { shapes } from '../../../foodandfestivities/design/food/shapes.mjs';
import { swatch } from '../../../foodandfestivities/design/food/swatches.mjs';
import { polarTiles } from '../../../foodandfestivities/design/food/polar.mjs';
import { artPalette } from '../../../foodandfestivities/design/food/vanilla-art.mjs';
import { vanillaModels } from '../../../foodandfestivities/design/food/export-vanilla.mjs';
import { texturePng } from '../../../furnitureanddecor/design/lib/png.mjs';
const dir = 'dist/fern-gardens/assets/',
  save = (f, d) => {
    fs.mkdirSync(dirname(dir + f), { recursive: true });
    fs.writeFileSync(dir + f, d);
  };
const write = (msg, v) => save(msg + '.json', JSON.stringify(v, null, 2) + '\n');
const ink = {
  ...artPalette,
  K: '#152a24',
  C: '#136164',
  D: '#258581',
  E: '#55bda3',
  F: '#b4f7cf',
  Z: '#784028',
};
const arts = {
  glowcap_skewer: `
............bb
.........bbcdb
........cffbc.
.......cfweec.
.......ceoecb.
.....bbbcocb..
....cfwdbbb...
...cfyeecb....
...ceoecb.....
..bbcccbb.....
.cfwebbb......
cfyeecb.......
ceedbb........
.bbb..........
`,
  fern_rolls: `
....gggg......
..gglwwfg.ggg.
.gLwSSpfgglLgg
glWPsRswgwwfgK
glwsssffgSsfgK
GgfffeglgsSfgK
gGglGggglwwegK
gGgGlgKggggggK
KgGggKKgGlggKK
.KKKKKggGgKgK.
.....KKggKKK..
.......KK.....
`,
  snatcher_juice: `
.....bbbb.....
.....ceeb.....
....uIIIiu....
....uUiiUu....
.....uIiu.....
....uiWiiu....
...uWWiIIiu...
..uIfyYYyafu..
.uiWyOaaOosiu.
.uIsSOOsRssUu.
.uiSssRmsRmUu.
.uUmmRrssrriu.
..uiRrrrrrUu..
...uUiIIiUu...
....uuuuuu....
`,
  stuffed_cap: `
......g..gg.....
....ggLgglGg....
....glLfSLGbb...
..bcffwPSSlfcb..
.bdefRssflYwfdc.
bdeefGfSSwffedcb
bcdeeffffffedccb
cbbccdeeeedccbbc
dcbcccddddccbbcd
edbbccccccccbbde
.cdbbbbbbbbbbdc.
..cdefffffffec..
...bcccdddccb...
....bbbbbbbb....
`,
  fern_shoot: `
.......gggg...
.....ggLLllg..
....gLLggGlg..
....glgglgGg..
....glglgGGg..
.....glgggg...
..g...glg...g.
.gLg..gGg.ggLg
.gllg.glggLlg.
..gGlgglgGgg..
...ggGglgg....
.....glGg.....
....gGlg......
....ggg.......
`,
  snatcher_fruit: `
...gg...g.....
..glLg.glgg...
...glggGlLlg..
...gglglgggg..
..rSppSSSRr...
.rSPSssSRRsr..
rSpSsRRsRsSpr.
rSSsRrsRRRsSr.
rSsRRsRrRrRRr.
.rsRrsRRrrRr..
.rRRrRrrrRrr..
..rRrrrRrrr...
...rrrRrrr....
......rr......
`,
  glowcap: `
.....CCCC.....
...CCFEEEC....
..CEEFEEEDCC..
.CFEEDDEDFFEC.
.CEEDEEEDEEDC.
KDDDDDDDDDDDKK
KCCCDCCCCCCCKK
.CFFFFFFFFFFC.
..CCFEEvFCCC..
....KEFvK.....
....KEFvK.....
....KvvTK.....
....KTTTK.....
.....KKK......
`,
};
const parts = (...ps) => ps;
const foods = [
  {
    id: 'glowcap_skewer',
    ns: 'deepwild',
    parts: [
      [[7, 0, 7, 9, 16, 9, 'plate']],
      ...[4, 8, 12].map((y, i) => [
        [6, y - 1, 6, 10, y + 1, 10, 'pixel_f'],
        [5, y, 5, 11, y + 2, 11, 'loaf_gold'],
        [6, y + 2, 6, 10, y + 3, 10, 'fried'],
        [5.3, y + 1, 10, 6.3, y + 1.97, 11.02, 'pixel_w'],
        [10, y + 0.05, 6, 11.02, y + 1, 8, 'roll_crust'],
      ]),
    ],
  },
  {
    id: 'fern_rolls',
    ns: 'foodandfestivities',
    parts: [
      shapes.plate,
      ...[
        [3, 3],
        [9, 3],
        [3, 9],
        [9, 9],
      ].map(([x, z]) => [
        [x, 2, z, x + 4, 6, z + 4, 'vine'],
        [x, 6, z, x + 4, 7, z + 4, 'leaf'],
        [x + 1, 7, z, x + 3, 8, z + 4, 'pixel_f'],
        [x, 7, z + 1, x + 4, 8, z + 3, 'fish_flesh'],
        [x + 1, 8, z + 1, x + 3, 9, z + 3, 'pixel_S'],
        [x + 3, 7, z + 3, x + 4, 9, z + 4, 'leaf'],
        [x + 2, 4, z + 4, x + 3, 6, z + 4.03, 'leaf'],
      ]),
    ],
  },
  {
    id: 'snatcher_juice',
    ns: 'foodandfestivities',
    parts: [
      [
        ...shapes.syrup_glass.slice(0, 1),
        [5, 7, 5, 11, 8, 11, 'glass'],
        [6, 8, 6, 10, 10, 10, 'glass'],
        [6, 10, 6, 10, 11, 10, 'glass'],
      ],
      [
        [4, 1, 4, 12, 6, 12, 'apple_skin'],
        [3.98, 1.1, 10.96, 5, 5.92, 12.02, 'pixel_p'],
        [4, 6, 4, 12, 7, 12, 'apple_shine'],
        [5.01, 2, 11, 6, 5, 12.02, 'pixel_P'],
        [6, 5, 11, 7, 6, 12.02, 'pixel_w'],
        [9, 3, 11, 10, 4, 12.02, 'pixel_p'],
        [4.1, 2, 4, 5, 4, 4.01, 'pixel_R'],
        [3.98, 2, 5, 4.01, 5, 6, 'pixel_S'],
        [5, 4, 3.98, 6, 6, 4, 'pixel_p'],
        ...shapes.syrup_cork,
      ],
    ],
  },
  {
    id: 'stuffed_cap',
    ns: 'foodandfestivities',
    parts: [
      shapes.plate,
      ...[0, 1, 2, 3].map((q) => {
        let boxes = parts(
          [4, 2, 4, 8, 3, 8, 'pixel_f'],
          [4, 3, 3, 8, 6, 8, 'roll_crust'],
          [3, 3, 4, 4, 6, 8, 'roll_crust'],
          [4, 6, 3, 8, 7, 5, 'loaf_gold'],
          [3, 6, 5, 5, 7, 8, 'loaf_gold'],
          [5, 6, 5, 8, 7, 8, 'fried'],
          [6, 7, 5, 8, 8, 7, q % 2 ? 'fish_flesh' : 'apple_shine'],
          [5, 7, 7, 7, 8, 8, 'leaf'],
          [6, 8, 6, 7, 9, 7, 'pixel_L'],
        );
        return boxes
          .map(([x, y, z, X, Y, Z, t]) => (q % 2 ? [16 - X, y, z, 16 - x, Y, Z, t] : [x, y, z, X, Y, Z, t]))
          .map(([x, y, z, X, Y, Z, t]) => (q >= 2 ? [x, y, 16 - Z, X, Y, 16 - z, t] : [x, y, z, X, Y, Z, t]));
      }),
    ],
  },
];

for (let [id, art] of Object.entries(arts)) {
  let ns = foods.find((f) => f.id === id)?.ns || 'deepwild',
    rows = art.trim().split('\n'),
    pixels = Array(256).fill(null),
    w = Math.max(...rows.map((s) => s.length));
  if (w > 16 || rows.length > 16) throw Error(id);
  rows.forEach((s, y) =>
    [...s].forEach((v, x) => {
      if (v !== '.') {
        if (!ink[v]) throw Error(v);
        pixels[x + ((16 - w) >> 1) + (y + ((16 - rows.length) >> 1)) * 16] = ink[v];
      }
    }),
  );
  const png = texturePng([pixels]);
  save(ns + '/textures/item/icon/' + id + '.png', png);

  const mdl = (s) => ({ type: 'minecraft:model', model: ns + ':item/' + id + s });
  write(ns + '/models/item/' + id, {
    parent: 'minecraft:item/generated',
    textures: { layer0: ns + ':item/icon/' + id },
  });
  write(ns + '/items/' + id, {
    model: foods.some((f) => f.id === id)
      ? {
          type: 'minecraft:select',
          property: 'minecraft:display_context',
          cases: [{ when: 'gui', model: mdl('') }],
          fallback: mdl('_held'),
        }
      : mdl(''),
  });
}
function material(m) {
  const colors = polarTiles[m] || swatch(m);
  return colors
    ? texturePng([colors])
    : fs.readFileSync('mods/foodandfestivities/design/food/gear_' + m + '.png');
}
for (let f of foods) {
  const meshes = vanillaModels([f], (i) => [i.parts.flat()]),
    mesh = meshes[f.id],
    samples = new Set();
  mesh.parent = 'minecraft:block/block';
  mesh.display = {
    firstperson_righthand: { rotation: [12, 20, -8], translation: [1, 3, 1], scale: [0.64, 0.64, 0.64] },
    thirdperson_righthand: { rotation: [30, 5, 0], translation: [0, 3, 1], scale: [0.55, 0.55, 0.55] },
  };
  for (const [index, b] of f.parts.flat().entries()) {
    const el = mesh.elements[index],
      key = el.faces.up.texture.slice(1);
    if (!samples.has(key)) {
      samples.add(key);
      mesh.textures[key] = f.ns + ':item/garden/' + key;
      save(f.ns + '/textures/item/garden/' + key + '.png', material(b[6]));
    }
    for (const side of ['up', 'down']) {
      const [x, y, X, Y] = el.faces[side].uv;
      const z = Math.floor(b[2]);
      el.faces[side].uv = [x, z, X, z + Y - y];
    }
  }
  mesh.textures.particle = mesh.textures[mesh.elements[0].faces.up.texture.slice(1)];
  write(f.ns + '/models/item/' + f.id + '_held', mesh);
}
