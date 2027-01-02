// The two stations of the kitchen, a spruce table and a brick stove with a plate, and the copper pot that stands on it.
import { sheet } from '../../../shared/ui/draw.mjs';
const { icons: tiles, icon: tile } = sheet();
export { tiles };

// 0-6 spruce in shadow to light, as in the kitchen of Furniture & Decor.
const SPRUCE = '24170a 3a2612 4f3519 5f4424 70522e 7f5f38 8c6b42';
// The kitchen table keeps its shape: a light top, a drawer and an open shelf with a folded cloth. Nothing lies on it.
tile('kitchen_top', '8a4f28 b06d38 bb8346 d09a58 dcac66 eac283', `
1111111111111110
1455444444554440
1333333443333330
1334333333333430
1333333333333330
1222222222222220
1444554444444550
1333333334433330
1333433333333330
1333333333333330
1222222222222220
1554444444455440
1333333333333330
1343333344333330
1333333333333330
0000000000000000
`);
tile('kitchen_side', SPRUCE, `
4111111111111114
4111111111111114
4111111111111114
4255555655555524
4244444444544424
4233344333333324
4111111111111114
4256555555556524
4244444454444424
4233333333443324
4111111111111114
4255555565555524
4245444444444424
4233334433333324
5555565555556555
2222222222222222
`);
tile('kitchen_parts', SPRUCE + ' 7c3a22 c1613c ee936a 74191c 9c2a28 c43f38 f2e6dc b06d38 8a4f28', `
65555555568998
54444544447777
54454444441111
32222222221111
ccccccc.655556
bdbbbdb.544445
abbbbba.322223
ccccccc.333333
ddddddd.311113
ccccccc.311113
bbccbbb.311113
bbbbbbb.333333
bbbccbb
ddddddd
bbbbbbb
eeeeeeeeeeeeeeef
`);

// The stove is the bread oven as it was: brick walls, an open oven over a grate and an iron plate on top.
tile('stove_brick', '4a251c 6d3526 83442f 97543b aa6547', `
4433333044433330
3332222033322220
0000000000000000
3330443333304443
2220333222203332
0000000000000000
4443333044333330
3322222033322220
0000000000000000
3330444333304433
2220332222203332
0000000000000000
`);
const IRON = '17171a 28282c 37373c 45454b 585860 74747d';
tile('stove_iron', IRON, `
4555555555555554
2333333333333332
3333333333333333
3344333333333333
3333333333223333
3333333333333333
3333322333333333
3333333333344333
3333333333333333
3443333333333333
3333333332233333
3333333333333333
3322333333333333
3333333443333333
3333333333333333
2222222222222222
`);
tile('stove_plate', IRON, `
4555555555555554
5444444444444444
5400000000000043
5402222222222043
5402333333332043
5402322222232043
5402321111232043
5402321221232043
5402321221232043
5402321111232043
5402322222232043
5402333333332043
5402222222222043
5400000000000043
5444444444444443
4433333333333332
`);
// Above the grate with its coals, below the back of the oven.
tile('stove_coals', '121214 1d1b1d 2b2a2d 3c3a3e', `
0000000000
0120012100
1232123211
2321232123
0000000000
0000000000
0000000000
0111111110
1111111111
`);
tile('stove_coals_lit', '2a130c 7a2610 cf4f12 f2921c ffd95e 46200f', `
0120001200
1231012310
2343123432
3443234343
0000000000
0055555500
0551111550
5511221155
5112332115
`);
// Six rows of the outside, the rim, and six rows of the inside, which gets darker towards the floor.
tile('pot', '5e2a19 8a4226 ab5831 c66f3f dd8b55 f2ae76', `
444454444444
433333333332
333333433332
332333333232
322222222221
122221222211
555554555555
222222222222
212222221222
111112111111
111111111111
101111111011
000000000000
`);
tile('pot_floor', '5e2a19 8a4226 ab5831 c66f3f', `
1111111111
1222222221
1223322221
1222222221
1222222321
1222222221
1232222221
1222223321
1222222221
1111111111
`);
// What is in the pot, ten by ten, in the colours of the dish's own icon and with the same things floating in it.
tile('pot_borscht', '75142a 8c1a2c b02b3c c93b4c f3e3d6 d9b9ae 5f8a35', `
0111111110
1122222211
1232245221
1222454221
1262444521
1225442221
1222222321
1232622221
1122222261
0111111110
`);
tile('pot_tomato_soup', '8c1d10 c63a1c ea6a34 f9a877 d9a33c ffe69a 5f9a35', `
0111111110
1122222211
1223322461
1222332221
1245222221
1222226221
1622233221
1222223321
1122452211
0111111110
`);
tile('pot_bigos', '6a3f14 9a6222 c98d36 ecc878 7a2418 b8492f e5876a 5f8a35', `
0111111110
1123215211
1322164321
1251223211
1217322251
1322512321
1123216421
1262232211
1133172311
0111111110
`);
tile('pot_burbot_soup', 'c08a38 dba046 f0c676 f8ecd0 d96a1c cfa98a 5f8a35', `
0111111110
1122232211
1255322221
1235522421
1222622221
1422223221
1222255221
1262235522
1122422211
0111111110
`);
tile('pot_glacier_chowder', 'bccac4 dbe3da f6f7ee 7cc3dc a8e3ee c98f6c 4f8a86', `
0111111110
1122222211
1224322221
1255222621
1225522221
1222223421
1622243321
1222222221
1123225511
0111111110
`);
tile('pot_foragers_soup', 'a67f3a d2a955 ead08a f0dfc0 a3532c d27c40 8b6f9c 5f8a35', `
0111111110
1124512211
1244521331
1224213371
1721122121
1266122451
1166214521
1211722221
1133121171
0111111110
`);
tile('pot_burrower_broth', '5f3d17 754a1c 8f5d22 b27e35 7ba13a 3a3040 9c8ca0', `
0111111110
1122223211
1232222241
1223265221
1222655221
1422226221
1222322321
1232222221
1122422211
0111111110
`);
tile('pot_hot_cocoa', '3a1d10 54301a 6b3a20 935a34 fff4e4 e6cdb6', `
0111111110
1122233211
1234422221
1235532221
1222223321
1222234421
1332235521
1244322221
1155222211
0111111110
`);
tile('pot_dried_fruit_compote', '5a1420 74192a 8f2434 bc4a4e c98336 5f2f4a', `
0111111110
1122232211
1244222521
1244322551
1322222221
1222532221
1225522441
1232222431
1122322211
0111111110
`);
tile('pot_echo_blossom_tea', '0a4a52 0f626a 127a7e 35bcae d8fff0 e8b84a', `
0111111110
1122332211
1222223221
1234322221
1345432221
1234322431
1222224541
1232222431
1122332211
0111111110
`);
tile('pot_snatcher_juice', 'a82a1e c83a24 e0562f f0743a ffc07a', `
0111111110
1122332211
1233222221
1222223321
1224222231
1332222221
1222334221
1222222321
1123322211
0111111110
`);
tile('pot_sulfur_tea', '8a6a12 a98418 c9a11e f2d24e fff3a0', `
0111111110
1122333211
1223322221
1233222231
1222243321
1222433221
1322222221
1332223321
1122233211
0111111110
`);

const AROUND = ['north', 'south', 'west', 'east'];
const ALL = [...AROUND, 'up', 'down'];
const box = (from, to, faces, more = {}) => ({ from, to, ...more, faces: Object.fromEntries(Object.entries(faces).map(([side, [name, ...uv]]) => [side, { uv, texture: '#' + name }])) });
const same = (sides, face) => Object.fromEntries(sides.map((side) => [side, face]));
/** The textures that the boxes use, by their own names. */
const model = (elements, others = {}) => {
  const names = [...new Set(elements.flatMap((e) => Object.values(e.faces).map((face) => face.texture.slice(1))))];
  const textures = Object.fromEntries(names.map((name) => [name, others[name] ?? 'foodandfestivities:block/' + name]));
  return { textures: { ...textures, particle: '#' + names[0] }, elements };
};

const side = (...uv) => ['kitchen_side', ...uv];
const part = (...uv) => ['kitchen_parts', ...uv];
const inside = side(2, 7, 14, 13);
// The front is the south side.
export const table = model([
  box([0, 0, 0], [16, 2, 16], { ...same(AROUND, side(0, 14, 16, 16)), up: side(2, 3, 14, 14), down: side(0, 0, 16, 16) }),
  box([0, 2, 0], [16, 14, 2], { north: side(0, 2, 16, 14), south: inside, west: side(0, 2, 2, 14), east: side(0, 2, 2, 14) }),
  ...[[0, 'west', 'east'], [14, 'east', 'west']].map(([x, out, into]) => box([x, 2, 2], [x + 2, 14, 15], { [out]: side(1, 2, 16, 14), [into]: inside, south: side(0, 2, 2, 14) })),
  box([2, 8, 2], [14, 14, 14], { south: side(2, 0, 14, 3), down: inside }),
  box([3, 9, 14], [13, 13, 15], { ...same(['south', 'west', 'east'], part(0, 0, 10, 4)), up: part(0, 0, 10, 1), down: part(0, 3, 10, 4) }),
  box([6, 11, 15], [10, 12, 16], { ...same(['south', 'west', 'east', 'up'], part(10, 0, 14, 1)), down: part(10, 1, 14, 2) }),
  box([3, 2, 5], [10, 5, 13], { ...same(AROUND, part(0, 4, 7, 7)), up: part(0, 7, 7, 15) }),
  box([0, 14, 0], [16, 16, 16], { ...same(AROUND, part(0, 15, 16, 16)), up: ['kitchen_top', 0, 0, 16, 16], down: ['kitchen_top', 0, 0, 16, 16] }),
]);

const iron = (w, h, v = 2) => ['stove_iron', 0, v, w, v + h];
const brick = (...uv) => ['stove_brick', ...uv];
const slab = (y, up) => box([0, y, 0], [16, y + 2, 16], { ...same(AROUND, iron(16, 2, 0)), up, down: iron(16, 14) });
const body = [
  box([0, 2, 0], [16, 14, 2], { north: brick(0, 0, 16, 12), west: brick(0, 0, 2, 12), east: brick(14, 0, 16, 12) }),
  box([0, 2, 2], [3, 14, 16], { west: brick(2, 0, 16, 12), east: brick(0, 0, 14, 12), south: brick(0, 0, 3, 12) }),
  box([13, 2, 2], [16, 14, 16], { east: brick(0, 0, 14, 12), west: brick(2, 0, 16, 12), south: brick(13, 0, 16, 12) }),
  slab(0, iron(16, 14)),
  box([3, 2, 13], [13, 6, 14], { south: ['stove_coals', 0, 0, 10, 4] }),
  ...[4, 7.5, 11].map((x) => box([x, 2, 14], [x + 1, 6, 15], same(['south', 'west', 'east'], iron(1, 4)))),
  box([3, 6, 2], [13, 7, 16], { south: iron(10, 1, 0), up: iron(10, 14), down: iron(10, 14) }),
  box([3, 7, 2], [13, 12, 3], { south: ['stove_coals', 0, 4, 10, 9] }),
  box([3, 12, 2], [13, 14, 16], { south: iron(10, 2), down: iron(10, 14) }),
  box([3, 11, 14], [4, 12, 16], { south: brick(1, 0, 2, 1), east: brick(1, 0, 3, 1), down: brick(1, 0, 2, 2) }),
  box([12, 11, 14], [13, 12, 16], { south: brick(1, 0, 2, 1), west: brick(1, 0, 3, 1), down: brick(1, 0, 2, 2) }),
  slab(14, ['stove_plate', 0, 0, 16, 16]),
];
export const stove = (lit) => model(body, lit && { stove_coals: 'foodandfestivities:block/stove_coals_lit' });

const copper = (...uv) => ['pot', ...uv];
/** How many servings fit in the pot. */
export const room = 8;
/** What stays in the pot after cooking. The texture of its surface is `pot_` and the name. */
export const dishes = [
  'borscht', 'hot_cocoa', 'dried_fruit_compote', 'sulfur_tea', 'burbot_soup',
  'glacier_chowder', 'echo_blossom_tea', 'snatcher_juice', 'foragers_soup', 'burrower_broth',
  'tomato_soup', 'bigos',
];
/** Two servings raise the surface by a pixel, and a full pot ends a pixel below its rim. */
export const surface = (servings) => 1 + Math.ceil(servings / 2);
// The pot stands on its own floor, on the plate of the stove as well as on a table.
export const pot = (dish, servings) => model([
  ...[[2, 'west', 'east'], [13, 'east', 'west']].map(([x, out, into]) => box([x, 0, 3], [x + 1, 6, 13], { [out]: copper(1, 0, 11, 6), [into]: copper(1, 7, 11, 13), up: copper(1, 6, 2, 7), down: copper(1, 11, 2, 12) })),
  ...[[2, 'north', 'south'], [13, 'south', 'north']].map(([z, out, into]) =>
    box([2, 0, z], [14, 6, z + 1], { [out]: copper(0, 0, 12, 6), [into]: copper(0, 7, 12, 13), west: copper(0, 0, 1, 6), east: copper(11, 0, 12, 6), up: copper(0, 6, 12, 7), down: copper(0, 12, 12, 13) })),
  box([3, 0, 3], [13, 1, 13], same(['up', 'down'], ['pot_floor', 0, 0, 10, 10])),
  ...servings ? [box([3, 1, 3], [13, surface(servings), 13], { up: ['dish', 0, 0, 10, 10] })] : [],
  ...[0, 14].map((x) => box([x, 4, 6], [x + 2, 5, 10], { ...same(AROUND, iron(4, 1, 0)), up: iron(2, 4), down: iron(2, 4) })),
  box([10.5, 1, 7.5], [11.5, 12, 8.5], same(ALL, ['spoon', 2, 1, 3, 12]), { rotation: { origin: [11, 3, 8], axis: 'z', angle: -22.5 } }),
], { spoon: 'minecraft:block/spruce_planks', ...servings && { dish: 'foodandfestivities:block/pot_' + dish } });
