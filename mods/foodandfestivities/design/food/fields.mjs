// What the fields and the lemon tree give, and the dishes made of it, as models for the Handcrafted pack.
import {tiles} from '../fields.mjs';
import {surface, room, tiles as pots} from '../stations.mjs';
import {sculpt} from './everyday.mjs';
import {pattern, polarItems, polarTiles} from './polar.mjs';
import {shapes} from './shapes.mjs';

const serve = (id, ...parts) => (polarItems[id] = {id, parts});
/** How far a point is from the middle, for shapes between a circle and a square. */
const round = (a, b) => Math.max(Math.abs(a), Math.abs(b)) + 0.45 * Math.min(Math.abs(a), Math.abs(b));
const from = (v) => v - 7.5;

/* ------------------------------------------------------ straight from the field */

pattern('tomato_skin', 'a51816 c4221d dd3526 ee5a3c', `1122112211121221
1221111221122111
2211122111221122
1122211221112211`);
pattern('tomato_low', '7c1414 931817 ab1c1a', `1121012110121101
0112110121101211`);
pattern('tomato_shine', 'e8402c f98a62 ffb592', `1121112111211121
1211121112111211`);
pattern('calyx', '2f5a1f 43782a 6fae40', `1211021121102112
0112112011211201`);
serve('tomato', [], [
  ...sculpt((x, y, z) => {
    const d = round(from(x), from(z));
    if (y > 7 || d > [3.2, 4.6, 5.4, 5.6, 5.6, 5.2, 4.4, 3][y]) return;
    if (y === 7 && d < 1.2) return;
    if (y < 2) return 'tomato_low';
    return y > 3 && y < 6 && x < 6 && x > 2 && z > 9 ? 'tomato_shine' : 'tomato_skin';
  }),
  [7, 7, 7, 9, 9, 9, 'calyx'], [5, 7.9, 7.5, 7, 8.3, 8.5, 'calyx'], [9, 7.9, 7.5, 11, 8.3, 8.5, 'calyx'],
  [7.5, 7.9, 5, 8.5, 8.3, 7, 'calyx'], [7.5, 7.9, 9, 8.5, 8.3, 11, 'calyx'], [4, 7, 7.5, 5, 8, 8.5, 'calyx'], [11, 7, 7.5, 12, 8, 8.5, 'calyx'],
]);

pattern('kernels', 'c48a18 dba01c f2bb33 ffdf5a', `2320232023202320
3231323132313231
2320232023202320
1210121012101210
3231323132313231`);
pattern('kernels_low', 'a8740f c48a18 dba01c', `1210121012101210
0100010001000100`);
pattern('husk', '2f6b22 437c28 5f9a35 8cc24e', `2212232122122321
1211221112112211
2322232223222322
1121112111211121`);
const cob = (body, low) => sculpt((x, y, z) => {
  const d = round(y - 2.5, from(z));
  if (x < 2 || x > 14 || d > (x > 13 ? 1.2 : x > 11 ? 2.2 : 3)) return;
  return y < 1 ? low : body(x, y, z);
});
serve('corn', [], [
  ...cob(() => 'kernels', 'kernels_low'),
  // The leaves of the cob are pulled back.
  [2, 0, 3.8, 7, 4, 5, 'husk'], [2, 0, 10.8, 8, 4.2, 12, 'husk'], [1, 0, 5, 2.2, 5, 11, 'husk'], [7, 0, 3.5, 9, 2, 4.5, 'husk'], [8, 0, 11.6, 10, 2, 12.6, 'husk'],
  [1.8, 5, 4.8, 5, 6.3, 11.2, 'husk'], [5, 5.6, 6, 7, 6.6, 9, 'husk'], [0, 1, 7, 1, 4, 9, 'leaf'],
]);

pattern('cabbage_skin', '4a8a52 6fab62 84bd6c 9ccc7a c9e6a0', `2123212421232124
1232123212321232
2321432123214321
3212321232123212`);
pattern('cabbage_rim', '2f6a45 4a8a52 6fab62', `1121021121121021
0112112011021121`);
pattern('cabbage_heart', '9ccc7a b6d98c c9e6a0 eaf6cf', `2123212321232123
1231223112312231`);
serve('cabbage', [], [
  ...sculpt((x, y, z) => {
    const d = round(from(x), from(z));
    if (y > 9 || d > [3.4, 5.4, 6.6, 6.6, 6.4, 6.2, 5.8, 5, 4, 2.6][y]) return;
    // The outer leaves stand off a little and end at different heights.
    if (d > 5.8 && y > 2 && (x + z) % 5 === 0) return;
    if (y < 2) return 'cabbage_rim';
    return y > 7 || y > 5 && d < 5 ? 'cabbage_heart' : y === 5 && d > 5.4 ? 'cabbage_rim' : 'cabbage_skin';
  }),
  [5, 10, 7, 9, 10.4, 8, 'cabbage_rim'], [8, 10, 8, 9, 10.4, 11, 'cabbage_rim'], [6, 0, 6, 10, 0.6, 10, 'cabbage_heart'],
]);

pattern('berry', 'a51626 c81d2a d4252e ef4444', `1221122112211221
2112211221122112
1221321112213211`);
pattern('berry_low', '8c0f1c a51626 c81d2a', `1101110111011101
0111011101110111`);
const seed = (boxes) => boxes.map(([x, y, z]) => [x, y, z, x + 0.5, y + 0.6, z + 0.2, 'kernels']);
const strawberry = (x0, y0, z0) => [
  ...sculpt((x, y, z) => {
    const d = round(from(x), from(z));
    if (y > 6 || d > [1, 2, 2.9, 3.4, 3.6, 3.4, 2.4][y]) return;
    return y < 2 ? 'berry_low' : 'berry';
  }),
  ...seed([[6, 3, 11], [8.5, 4.4, 11], [9.5, 2.4, 10], [6.4, 5, 11], [7.6, 2, 10]]),
  [6, 7, 7.5, 10, 7.5, 8.5, 'calyx'], [7.5, 7, 6, 8.5, 7.5, 10, 'calyx'], [7.5, 7.5, 7.5, 8.5, 9, 8.5, 'calyx'], [5, 6.4, 6, 6, 7.2, 7, 'calyx'], [10, 6.4, 9, 11, 7.2, 10, 'calyx'],
].map(([x, y, z, X, Y, Z, m]) => [x + x0, y + y0, z + z0, X + x0, Y + y0, Z + z0, m]);
serve('strawberry', [], strawberry(0, 0, 0));

pattern('lemon_skin', 'dba81c e6b41e f9d636 fff08a', `2122212221222122
1222122212221222
2221222322212223`);
pattern('lemon_low', 'b98312 cf9a18 e6b41e', `1121112111211121
1211121112111211`);
serve('lemon', [], [
  ...sculpt((x, y, z) => {
    const d = round(y - 3.5, from(z));
    const reach = [0.8, 2.4, 3.4, 4, 4.3, 4.3, 4.3, 4.3, 4, 3.4, 2.4, 0.9][x - 2];
    if (!reach || d > reach) return;
    return y < 2 ? 'lemon_low' : 'lemon_skin';
  }),
  [14, 3.4, 7.4, 15, 4.4, 8.4, 'calyx'], [13, 5, 7, 15, 5.5, 9, 'leaf'], [11.5, 5.5, 8, 14, 6, 10, 'leaf'],
]);

/* -------------------------------------------------------------------- dishes */

const px = (c) => 'pixel_' + c;
/** The same surface as in the pot. Its edge fills the rest of the tile. */
function broth(dish) {
  const tile = pots['pot_' + dish];
  polarTiles['soup_' + dish] = tile.map((pixel) => pixel ?? tile[17]);
  return shapes.bowl_soup_top.map(([x, , z, X, , Z]) => [x, 4.8, z, X, 5.8, Z, 'soup_' + dish]);
}
if (surface(room) > 5) throw Error('the soup runs over');
serve('tomato_soup', shapes.bowl_soup, [
  ...broth('tomato_soup'),
  [6, 5.8, 6, 9, 6, 7, px('W')], [8, 5.8, 7, 9, 6, 9, px('W')], [5, 5.8, 9, 7, 6.1, 10, px('W')],
  [9, 5.8, 9, 11, 6.2, 11, 'leaf'], [10, 5.8, 8, 11, 6.15, 9, 'calyx'], [4, 5.8, 5, 5, 6.1, 7, px('a')], [11, 5.8, 5, 12, 6.1, 6, px('a')],
]);
serve('bigos', shapes.bowl_soup, [
  ...broth('bigos'),
  // Meat, cabbage and mushrooms stand out of it.
  [4, 5.8, 5, 7, 6.8, 7, px('r')], [9, 5.8, 9, 12, 6.9, 11, px('r')], [9, 6.9, 9.4, 11, 7.2, 10.6, px('p')], [4.4, 6.8, 5.4, 6, 7.1, 6.6, px('p')],
  [8, 5.8, 4, 11, 6.4, 6, px('f')], [10, 6.4, 4, 11, 6.9, 5, px('h')], [5, 5.8, 9, 8, 6.3, 10, px('f')], [6, 5.8, 11, 9, 6.5, 12, px('h')],
  [7, 5.8, 7, 9, 7, 8, px('n')], [7.4, 7, 6.6, 8.6, 7.5, 8.4, px('c')],
]);

pattern('grains', 'd0c29c e4dabc f4eedc ffffff', `3232132323213232
2321323132323132
3213232323132323
1323213232321323`);
serve('strawberry_rice', shapes.bowl_soup, [
  ...sculpt((x, y, z) => {
    const d = round(from(x), from(z));
    return y > 4 && y < 9 && d < [5, 4.8, 4, 2.6][y - 5] ? 'grains' : undefined;
  }),
  // Halves with the cut side up, and a leaf of mint.
  ...[[4.7, 6.9, 9.3], [9.2, 6.9, 8.7], [7.2, 8.6, 5.4]].flatMap(([x, y, z]) => [[x, y, z, x + 3, y + 1, z + 2, 'berry'], [x + 0.5, y + 1, z + 0.4, x + 2.5, y + 1.2, z + 1.6, px('p')]]),
  [6.4, 9, 7.6, 8.4, 9.4, 8.6, 'leaf'], [8.4, 9, 7.2, 9.6, 9.5, 8.2, 'calyx'],
]);

pattern('puff', 'e0b95c f0cf6c fff0bc ffffff', `3323233213323321
2332133232331332
3233332132333213
1332323313323233`);
const kernel = ([x, y, z, big = 2]) => [
  [x, y, z, x + big, y + big * 0.8, z + big, 'puff'],
  [x + big * 0.3, y + big * 0.8, z + big * 0.3, x + big * 0.9, y + big * 1.1, z + big * 0.9, 'grains'],
  [x + big * 0.1, y - 0.3, z + big * 0.6, x + big * 0.6, y + 0.4, z + big * 1.1, 'kernels'],
];
serve('popcorn', shapes.bowl_soup, [
  [4, 4.8, 3, 12, 6, 13, 'puff'], [3, 4.8, 4, 4, 6, 12, 'puff'], [12, 4.8, 4, 13, 6, 12, 'puff'],
  ...[[3.5, 6, 5], [5, 6, 9.6], [7.6, 6, 11], [10.4, 6, 9], [10.8, 6, 5.4], [8, 6, 3.2], [5, 6, 3.4], [3.4, 6, 7.6], [6, 7.2, 7], [8.4, 7.4, 8.4], [8.2, 7.2, 5.2], [6, 7.4, 4.8], [7.2, 8.6, 6.4, 2.2], [12, 6.9, 7.4, 1.6], [6.6, 7, 10, 1.8]].flatMap(kernel),
]);

pattern('wrap', '2f5f2c 437c3a 558a3c 86b455 bcdc86', `2321232123212321
3232423232324232
2123212321232123
2321232423212324`);
pattern('sauce', 'a51d16 c63a1c d9482a ea6a34 f58a5c', `1232123412321234
2321232123212321
1213121312131213`);
const roll = ([x, y, z]) => [
  [x + 1, y, z, x + 4, y + 1, z + 6, 'wrap'], [x, y + 1, z + 0.5, x + 5, y + 3, z + 5.5, 'wrap'], [x + 1, y + 3, z + 0.5, x + 4, y + 3.6, z + 5.5, 'wrap'],
  // The filling shows at the end, and the sauce runs over the top.
  [x + 1, y + 1, z + 5.5, x + 4, y + 2.8, z + 6, 'grains'], [x + 1.6, y + 1.4, z + 6, x + 2.6, y + 2.2, z + 6.2, px('c')],
  [x + 0.8, y + 3.6, z + 1, x + 4.2, y + 4, z + 4, 'sauce'], [x + 5, y + 1.6, z + 1.6, x + 5.3, y + 3.4, z + 2.8, 'sauce'], [x + 1.4, y + 2.8, z + 5.5, x + 2.4, y + 3.9, z + 5.9, 'sauce'],
];
serve('cabbage_rolls', shapes.plate, ...[[2.2, 2, 6.6], [8.6, 2, 6.8], [5.4, 2, 1.8]].map(roll));

pattern('roasted', '5a3208 8f5a10 c98c1e efb936 ffe07a', `3432343034323432
4243214342432143
3432303234323430
2321234323212343`);
serve('roasted_corn', [], [
  ...cob((x, y, z) => (y > 2 || z > 9) && (x * 3 + z) % 7 < 2 ? px('b') : 'roasted', px('c')),
  [0, 2, 7, 2, 4, 9, px('c')], [0, 2.2, 7.2, 0.4, 3.8, 8.8, px('f')],
]);

/** A bottle: its frame, the drink, the cork, the thin glass. */
const bottle = (id, drink, more) => serve(
  id,
  shapes.syrup_glass,
  [[5, 1, 5, 11, 7, 11, drink], ...more],
  shapes.syrup_cork,
  shapes.syrup_panes.map((box) => [...box.slice(0, 6), 'pane']),
);
pattern('shake', 'd0647c e07a90 f093a4 f8a9b6 ffdfe2', `3332333133323331
2333243323332433
3132333331323333
3333133233331332
4344434443444344
4434443444344434`);
bottle('strawberry_shake', 'shake', [[5, 7, 5, 11, 7.6, 11, px('W')], [6, 7.6, 6, 9, 8, 9, px('P')]]);
pattern('lemonade', 'ecc63a f4d552 fbe372 fff8c4', `2222122222212222
2122222312222223
2222212222222122`);
bottle('lemonade', 'lemonade', [[6, 3, 11, 10, 6.6, 11.04, 'lemon_skin'], [7, 4, 11.04, 9, 5.6, 11.05, px('W')], [5.6, 7, 6, 8, 7.4, 8, px('I')]]);

// The same pizza as on the table, with a round rim.
polarTiles.pizza_top = tiles.pizza_top.map((pixel) => pixel ?? '#c98636');
const pizza = [[4, 1, 8, 14], [1, 4, 3, 8], [12, 4, 3, 8]];
serve('pizza', [], pizza.flatMap(([x, z, w, d]) => [
  [x, 0, z, x + w, 1.9, z + d, 'bun'], [x, 1.9, z, x + w, 2, z + d, 'pizza_top'],
]));
