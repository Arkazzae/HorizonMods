// The new blocks of the crystal caves: clear crystal, crystals in 3D that grow on it, the petrified logs of the hanging
// trees and their saplings.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { fromRows, ink, put, ramps } from '../../../../shared/mobs/rig.mjs';
import { kit } from '../kit.mjs';
import { COLOURS } from './palette.mjs';

const assets = new URL('../../../../dist/crystal-caves/assets/deepwild/', import.meta.url);
export const { PIXELS, tile, shape } = kit(assets, ramps(COLOURS));

const key = (ramp, more = {}) => ({ ...Object.fromEntries([...'01234567'].map((d) => [d, ink(ramp, +d)])), ...more });
/* ---------------------------------------------------------- blocks */

// A block of crystal is as calm as ice: a few short streaks, hardly lighter than the rest. Branches and buried things show through it. Its shape
// comes from the light on its sides and from the crystals that grow on it.
const SOLID = [152, 154, 156, 158, 166, 205, 235, 255];
const glassy = (name, ramp, rows, flash = []) => {
  const picked = rows.map((row, v) => [...row].map((d, u) => (flash[v]?.[u] ?? '.').replace('.', d)));
  tile(name, fromRows(picked, key(ramp)));
  picked.forEach((row, v) => row.forEach((d, u) => (PIXELS[name][(v * 16 + u) * 4 + 3] = SOLID[d])));
  put(assets, `textures/block/${name}.png`, encodePng(16, 16, PIXELS[name]));
};
const STREAKS = {
  violet: [
    '3333333333333333',
    '3333333333344333',
    '3333333333443333',
    '3333333334433333',
    '3343333333333333',
    '3443333333333332',
    '4433333333333322',
    '4333333333333223',
    '3333333443333333',
    '3333334443333333',
    '3333344433333333',
    '3333344333333333',
    '3333333333333443',
    '3322333333334433',
    '3223333333344333',
    '3333333333333333',
  ],
  rose: [
    '3333333333333333',
    '3344433333333333',
    '3334444333333333',
    '3333344433333333',
    '3333333333332233',
    '3333333333333223',
    '3333333333333333',
    '4333333333344433',
    '4433333333334444',
    '3333333333333344',
    '3333322333333333',
    '3333332233333333',
    '3333333333333333',
    '3344333333333333',
    '3334443333334433',
    '3333333333333443',
  ],
  honey: [
    '3333333333343333',
    '3334333333343333',
    '3334333333344333',
    '3344333333334333',
    '3344333233333333',
    '3343333233333333',
    '3333333223333333',
    '3333333323333343',
    '3333333333333343',
    '3233333343333443',
    '3233333343333433',
    '3223333443333433',
    '3323333443333333',
    '3333333433333333',
    '3333333333332333',
    '3333333333332333',
  ],
};
// One block in a dozen catches the light.
const FLASH = {
  violet: ['', '', '..........5.....', '.........6......', '........67......', '.......66.......', '......56........', '......5.........'],
  rose: ['', '', '', '....5...........', '....66..........', '.....67.........', '......66........', '.......5........'],
  honey: ['', '', '........5.......', '........6.......', '.......66.......', '.......7........', '.......6........', '......56........', '......5.........'],
};
for (const ramp of ['violet', 'rose', 'honey']) {
  glassy(`${ramp}_crystal`, ramp, STREAKS[ramp]);
  glassy(`${ramp}_crystal_flash`, ramp, STREAKS[ramp], FLASH[ramp]);
}

// The trees have turned to stone, and crystal shows where the bark has split: `a`, `b` and `c` are its shades.
const WHOLE = {
  violet: [
    '3432103443213432',
    '3432103433213432',
    '3332113432203442',
    '4332122432103342',
    '4322123332114332',
    '4321134342124331',
    '3321134343024321',
    '3421124343034321',
    '2421123333033321',
    '2431023432133420',
    '2332013432123430',
    '3332013422123431',
    '3432113321033431',
    '3422103321034321',
    '3421104331134321',
    '3431103332134322',
  ],
  rose: [
    '2222333322211222',
    '3322233443322211',
    '4332222333322223',
    '3321122222233334',
    '2211123333222333',
    '2212222344332112',
    '3333221122333222',
    '2344332111222333',
    '3333222222333443',
    '2221122333443332',
    '1122233344332211',
    '2233332222111222',
    '3344322211233322',
    '3332221223344332',
    '2222233332221122',
    '1222334433221112',
  ],
  honey: [
    '3432134312432133',
    '3432134312432134',
    '3422134412332134',
    '3421234421332144',
    '4421224421342143',
    '4321223421342133',
    '4321323432342123',
    '4331323432241123',
    '3331332432241223',
    '3331342331231224',
    '3231342331231234',
    '3231342321331334',
    '3232343321332334',
    '3442243321432234',
    '3442143322432233',
    '3432144312432133',
  ],
};
const BARKS = {
  // Narrow plates and one long split.
  violet: ['spruce', [
    '3432103443213432',
    '3432103433213432',
    '33320a3432203442',
    '43320b2432103342',
    '4322ab2332114332',
    '4321ac2342124331',
    '3321bb1343024321',
    '3421ba1343034321',
    '2421b02333033321',
    '2431a02432133420',
    '2332003432123430',
    '3332013422123431',
    '3432113321033431',
    '3422103321034321',
    '3421104331134321',
    '3431103332134322',
  ]],
  // Bands around the trunk with slits between them, as cherries have.
  rose: ['cherry', [
    '2222333322211122',
    '3322233443322111',
    '4332222333322223',
    '3221112222233344',
    '22100abba1123333',
    '2110bcccba012332',
    '33210abba0112222',
    '4443321111222333',
    '3333222222333444',
    '2221122333443332',
    '1122233344332211',
    '2233332221111012',
    '33443221100abba1',
    '3333221110bccba1',
    '22222233221abb11',
    '1222334433221112',
  ]],
  // Deep furrows. One of them wanders and is full of honey.
  honey: ['acacia', [
    '3431012343210234',
    '3430123433210243',
    '3421134432101343',
    '2321ab4432101343',
    '2310bb3432112343',
    '3310bca332101343',
    '3421abb321012433',
    '34321abb21012432',
    '244320abb1023432',
    '2343210abb123431',
    '23433210bb134321',
    '13343210ab144321',
    '1234432100244320',
    '1234432100343210',
    '2344321012343110',
    '3443210123432100',
  ]],
};
// Cut through, the trunk shows its rings in agate. Letters are bark.
const RINGS = [
  'BCDCBCDDCBCDCBCD',
  'C55665556655565C',
  'D53334333334335B',
  'C63555655555535C',
  'B53522223222536D',
  'C54524454442535C',
  'D53624666642535B',
  'D63535677642545C',
  'C53524677652635C',
  'B53524666643536D',
  'C54524445442535C',
  'D53522322222535B',
  'C63555556555535C',
  'B53333433334335D',
  'C55565556655555C',
  'DCBCDCCBCDCBCDCB',
];
for (const [ramp, [wood, rows]] of Object.entries(BARKS)) {
  const bark = Object.fromEntries([...'012345'].map((d) => [d, ink(wood, +d)]));
  // Most of the bark is whole. A crack in every block would look like a pattern.
  const whole = fromRows(WHOLE[ramp], bark);
  const split = fromRows(rows, { a: ink(ramp, 2), b: ink(ramp, 4), c: ink(ramp, 6) });
  tile(`${ramp}_log`, whole);
  tile(`${ramp}_log_split`, (u, v) => split(u, v) ?? ([[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => split(u + a, v + b)) ? ink(wood, 0) : whole(u, v)));
  tile(`${ramp}_log_top`, fromRows(RINGS, key(ramp, { B: ink(wood, 1), C: ink(wood, 2), D: ink(wood, 3) })));
}

/* --------------------------------------------------- 3D crystals */

// Four sides of a prism next to each other, each in its own tone: lit, half lit, dark, half lit. The tip is at the top.
const PRISM = [
  '7666655554446555',
  '7665655454336555',
  '7655654444336554',
  '6655554443336544',
  '6755554443335544',
  '6755544443325544',
  '6554544343325544',
  '6554544333225443',
  '6554543333225443',
  '6544443333225443',
  '5544443332214433',
  '5564433332214433',
  '5544433232114433',
  '5443433222114332',
  '5443332221113332',
  '4433322111103322',
];
const EDGE = [230, 225, 222, 220, 224, 232, 244, 255];
for (const ramp of ['violet', 'rose', 'honey']) {
  const name = ramp + '_prism';
  tile(name, fromRows(PRISM, key(ramp)));
  PRISM.forEach((row, v) => [...row].forEach((d, u) => (PIXELS[name][(v * 16 + u) * 4 + 3] = EDGE[d])));
  put(assets, `textures/block/${name}.png`, encodePng(16, 16, PIXELS[name]));
}
const STRIP = { south: 0, east: 4, west: 8, north: 12 };
/** One step of a crystal. `row` is where its sides start in the drawing. */
const step = ([x0, z0, x1, z1], y0, y1, row, turn, cap = true) => ({
  from: [x0, y0, z0],
  to: [x1, y1, z1],
  rotation: turn,
  light_emission: 9,
  shade_direction_override: 'up',
  faces: {
    ...Object.fromEntries(Object.entries(STRIP).map(([side, u]) => { const w = Math.min(4, side === 'south' || side === 'north' ? x1 - x0 : z1 - z0); return [side, { uv: [u, row, u + w, Math.min(16, row + y1 - y0)], texture: '#all' }]; })),
    ...(cap && { up: { uv: [0, 0, Math.min(4, x1 - x0), 1], texture: '#all' } }),
  },
});
/** A crystal that stands at (x, z), leans towards `yaw` and ends the way its colour does. */
const grown = (ramp) => (x, z, w, long, yaw = 0, lean = 0) => {
  const turn = { origin: [x, 0, z], x: lean, y: yaw, z: 0 };
  const sized = (a) => [x - a / 2, z - a / 2, x + a / 2, z + a / 2];
  const body = step(sized(w), -1, long, Math.max(1, 14 - long), turn);
  // Violet comes to a needle, rose is cut short, honey is cut at a slant.
  if (long > 14) {
    // Too long for one drawing: a thick half and a slim one.
    const half = long / 2;
    return [step(sized(w), -1, half, 4, turn, true), ...grown(ramp)(x, z, w * 0.72, half, yaw, lean).map((e) => ({ ...e, from: [e.from[0], e.from[1] + half, e.from[2]], to: [e.to[0], e.to[1] + half, e.to[2]] }))];
  }
  if (ramp === 'violet') return [body, step(sized(w * 0.62), long, long + 2, 1, turn), step(sized(w * 0.28), long + 2, long + 4, 0, turn)];
  if (ramp === 'rose') return [body, step(sized(w * 0.66), long, long + 1.5, 0, turn)];
  return [body, step([x - w / 2, z - w / 2, x + w * 0.1, z + w / 2], long, long + 2, 1, turn), step([x - w / 2, z - w / 2, x - w * 0.2, z + w / 2], long + 2, long + 3.5, 0, turn)];
};
const PLANS = {
  // x, z, width, length, yaw, lean
  violet: {
    cluster: [[8, 8, 4, 10, 20, 4], [5, 7, 3, 6, -70, 24], [11, 6, 3, 7, 130, 22], [9, 11, 3, 5, 15, 30], [5, 11, 2, 4, -40, 38]],
    bud: [[8, 8, 3, 4, 30, 6], [5, 9, 2, 3, -60, 26], [11, 7, 2, 2, 110, 28]],
    spear: [[8, 8, 6, 24, 0, 0], [4, 10, 3, 9, -60, 8], [11, 5, 3, 7, 130, 9]],
    drops: [[7, 8, 4, 13, 10, 3], [11, 10, 3, 9, 60, 7], [4, 5, 3, 7, -130, 8], [11, 4, 2, 5, 140, 10]],
  },
  rose: {
    cluster: [[8, 8, 6, 8, 25, 5], [4, 8, 4, 5, -80, 22], [12, 7, 4, 6, 105, 20], [8, 12, 4, 4, 5, 28]],
    bud: [[7, 8, 4, 3, 20, 5], [11, 9, 3, 2, 80, 22]],
    spear: [[8, 8, 7, 19, 0, 0], [4, 5, 4, 8, -130, 7], [12, 10, 4, 6, 70, 9]],
    drops: [[7, 7, 5, 11, 15, 4], [11, 11, 4, 7, 50, 8], [4, 11, 3, 5, -50, 9], [11, 4, 3, 4, 140, 10]],
  },
  honey: {
    cluster: [[7, 7, 3, 12, 0, 0], [10, 7, 3, 9, 0, 0], [7, 10, 3, 8, 0, 0], [4, 8, 3, 6, 0, 0], [10, 10, 3, 5, 0, 0], [12, 5, 2, 4, 90, 8]],
    bud: [[7, 8, 3, 5, 0, 0], [10, 9, 2, 3, 0, 0], [5, 6, 2, 2, 0, 0]],
    spear: [[8, 8, 5, 26, 0, 0], [5, 9, 3, 14, 0, 0], [10, 5, 3, 11, 0, 0], [11, 10, 3, 7, 0, 0]],
    drops: [[7, 7, 3, 14, 0, 0], [10, 8, 3, 10, 0, 0], [5, 10, 3, 8, 0, 0], [11, 12, 2, 5, 0, 0], [4, 5, 2, 6, 0, 0]],
  },
};
/** The models, pointing up. In the game a block state turns them to a wall or a ceiling. */
export const MODELS = {};
for (const [ramp, plans] of Object.entries(PLANS))
  for (const [name, list] of Object.entries(plans)) MODELS[`${ramp}_${name}`] = shape(`${ramp}_${name}`, ramp + '_prism', list.flatMap((c) => grown(ramp)(...c)));

/* -------------------------------------------------------- saplings */

const stalk = (wood) => ({ x: ink(wood, 1), y: ink(wood, 3), z: ink(wood, 4) });
// Each one hangs with the outline of its tree: a cone, round clouds and flat shelves.
tile('violet_sapling', fromRows([
  '......xzy.......',
  '.....xx.yy......',
  '.......y........',
  '.......y........',
  '...5667y7654....',
  '..555443344332..',
  '...443.y.332....',
  '.......y........',
  '....566y654.....',
  '....5443332.....',
  '.......y........',
  '.....56765......',
  '......4332......',
  '.......5........',
  '.......4........',
  '................',
], key('violet', stalk('spruce'))));
tile('rose_sapling', fromRows([
  '.....x.zy.y.....',
  '......xzy.......',
  '.......zy.......',
  '.......zy.......',
  '.....xzyyx......',
  '..x.xy..xyx.y...',
  '..5xx....xxy6...',
  '.6555.xy.45655..',
  '655444yy.555443.',
  '5544336655444332',
  '.4433655544332..',
  '..32.5544332....',
  '.....444332.....',
  '......3322......',
  '.......2........',
  '................',
], key('rose', stalk('cherry'))));
tile('honey_sapling', fromRows([
  '....yzx.........',
  '...y.zx.........',
  '.....zy.........',
  '.....xzy........',
  '......xzy.......',
  '..x....xzy......',
  '...xy.xy.zy.....',
  '677666...xz.....',
  '.55443....zy....',
  '..332...666677..',
  '.......55555444.',
  '........443332..',
  '................',
  '................',
  '................',
  '................',
], key('honey', stalk('acacia'))));
