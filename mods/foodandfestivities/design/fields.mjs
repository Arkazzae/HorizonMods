// Tomato, corn, cabbage, strawberry, rice and the lemon tree: how they grow, what they look like in the bag and the
// dishes made of them. Every picture is drawn by hand. Plants stand on the lowest row of their tile.
import { sheet } from '../../../shared/ui/draw.mjs';

const plants = sheet(), food = sheet();
export const tiles = plants.icons, icons = food.icons;
const icon = food.icon;
function plant(id, colours, art) {
  const rows = art.replace(/^\n|\n\s*$/g, '').split('\n');
  plants.icon(id, colours, '\n' + [...Array(16 - rows.length).fill(''), ...rows].join('\n'));
}
/** Puts small drawings on a tile. A dot leaves the tile as it is. */
function stamp(id, base, colours, drawing, spots) {
  const ramp = colours.split(' '), pixels = [...tiles[base]], rows = drawing.trim().split('\n');
  for (const [left, top] of spots) rows.forEach((row, y) => [...row.trim()].forEach((c, x) => {
    if (c !== '.') pixels[(top + y) * 16 + left + x] = '#' + ramp[parseInt(c, 16)];
  }));
  tiles[id] = pixels;
}

/* ------------------------------------------------------------- tomato */

// 0-4 leaves, 5-8 ripe, 9-b green, c d flower
const TOMATO = '1f3d17 2f5a1f 43782a 5f9a35 86bd48 7c1414 b51d1a dd3526 f98a62 5b7a1e 8fae34 bdd25c e0a818 ffe25a';
plant('tomato_0', TOMATO, `
......44..4
.....433.43
......3233
....44.21.44
.....33213
`);
plant('tomato_1', TOMATO, `
.......44
......4334..4
...44..32.433
..4334.21332
...323321
.44..2213.44
4334.1322433
.32332123321
...22.21.2
......11
`);
plant('tomato_2_bottom', TOMATO, `
..44...32..44
.4334.321.4334
..323321.332.3
....22132321
.44..213.2.44
4334.221..4334
.3233213ba3232
...22.21aa92
.44.ba213.9.44
4334aa9221.4334
.323.9.2132323
...2ba.221.22
.43.aa9213.34
..33.9.21.33
...2...21.2
.......11
`);
plant('tomato_2_top', TOMATO, `
.......4
......434
...44..32.44
..4334.21c334
...323d21d32
....2.cd1.2
..44..213..44
.4334.221.4334
..323ba132323
....2aa92.2d
..44..9213dcd
.4334.221..d34
..32332.32332
.....2.21.2
`);
plant('tomato_3_bottom', TOMATO, `
..44...32..44
.4334.321.4334
..323321.332.3
.877.2132321
.776.213.2.877
.665.221..3776
.32332132..665
...22.21877.2
.44...21776.44
4334877.6654334
.323776.132323
...2665221.22
.43...2213.34
..33...21.33
...2...21.2
.......11
`);
plant('tomato_3_top', TOMATO, `
.......4
......434
...44..32.44
..4334.21.334
...323321332
.877..211.2
.776..213.877
.6654.2214776
..323.213.665
....2.212.2
..44877213.44
.4334776221334
..32.665.2332
.....2.21.2
`);

/* --------------------------------------------------------------- corn */

// 0-4 leaves, 5-8 the cob, 9 a b the tassel
const CORN = '1f4a1c 2f6b22 48892b 6aa838 97c950 a8740f dba01c f7cc3a ffe98a 8a6a2c b8934a dcbd74';
plant('corn_0', CORN, `
.......4
....4..34..4
....34.23.43
.....3.23.3
......3232
.......21
`);
plant('corn_1', CORN, `
........4
.......43...44
..44...32..43.4
.4.34..32.43
....34.2143
.....3232
......3221...44
.44...221...43.4
4..34.221.43
....3.2123
.....3211
.......21
`);
plant('corn_2_bottom', CORN, `
.......32
.44....32
4.34...32...44
...34..32..43.4
....34.32.43
.....3232.3
......322
.......32
.......32...44
..44...32..43.4
.4.34..32.43
....34.3243
.....3.323
......322
.......21
.......21
`);
plant('corn_2_top', CORN, `
.......4b
....4..3..b
.....4.3.b
......33b
.......3
..44...32
.4.34..32..44
....34.32.43.4
.....3.3243
......3323
.......32
.44....32...44
4.34...32..43.4
...34..32.43
....33232.3
......322
`);
plant('corn_3_bottom', CORN, `
.......32
.44....32
4.34...32.8.44
...34..3287643
....34.3277634
.....323277633
......32276523
.......3227623
..87...3242621
.8763..32.421
.7763..32..1
.77632.32...44
.276323.2..43.4
..26213233.3
...2113223
.......21
`);
plant('corn_3_top', CORN, `
.......bb
...b...ab..b
....b..a..b
..b..a.a.a..b
...ba.aaa.ab
.....9.9.9
.......32
.44....32..44
4.34...32.43.4
...34..3287
....34.32763
.....3232763
..44...327623
.4.34..322623
....33.32.21
......322.1
`);

/* ------------------------------------------------------------ cabbage */

const CABBAGE = '1e4a34 2f6a45 4a8a52 6fab62 9ccc7a c9e6a0 eaf6cf';
plant('cabbage_0', CABBAGE, `
....43....34
...4332..2334
....32211223
......2112
`);
plant('cabbage_1', CABBAGE, `
...44......44
..4333.44.3334
.43323433432334
.332.3323323.33
..2213222231222
...1121221211
.....110011
`);
plant('cabbage_2', CABBAGE, `
.44..........44
4334........4334
43234......43234
332334....433233
.32233....33223
.2212334433212
..112223322211
....11122111
`);
// The head of the ripe plant: its top in the left half, one side in the right half.
plants.icon('cabbage_head', CABBAGE, `
2344543234554543
3455454335465433
4566555424564532
4565465534565432
5564565423455322
4556655422344321
3455544312233211
2345433201122110
2344543234554543
3455454335465433
4566555424564532
4565465534565432
5564565423455322
4556655422344321
3455544312233211
2345433201122110
`);

/* --------------------------------------------------------- strawberry */

// 0-4 leaves, 5-7 flower, 8-b berry
const STRAWBERRY = '1a401f 265c28 367a30 4f9a3a 78bb4c ffffff dfe5cf f2c230 8c0f1c c81d2a ef4444 ffa08c';
plant('strawberry_0', STRAWBERRY, `
...4......4
..432.44.432.4
...21.321.1.32
....1..1....1
`);
plant('strawberry_1', STRAWBERRY, `
...4......44
..434.44.4334.4.
.43234334.32.434
4322.3223.23.322
.2.21.21.21.2.21
.21.1.2..1..1.2.
..1...1..1...1..
`);
plant('strawberry_2', STRAWBERRY, `
...4..5...44..5.
..4345754334.575
.43234534.32.453
4322.3223.23.322
.2.21.21.21.2.21
.21.1.2..1..1.2.
..1...1..1...1..
`);
plant('strawberry_3', STRAWBERRY, `
...4......44
..434.44.4334.4.
.43234334.32.434
4322.3223.23.322
.2ba1.2ba21.2ba1
.2a99.1a991.1a99
..98..1.98.1..98
..1.ba1..1ba.1..
....98....98....
`);

/* --------------------------------------------------------------- rice */

// Each plant is a tuft of its own, so that the water shows between them. 0-3 blades, 4-7 ripe ears, 8 green ears
const RICE = '2a5420 41762b 64a03a 97c552 94691d c4922c e6c256 faeaa4 d0e695';
plant('rice_0', RICE, `
.......3
....3..2..3
....2..2..2
.....2.2.21
.....21212
......211
......111
......010
`);
plant('rice_1', RICE, `
.......3
...3...2...3
...2...2..32..3
3..23..2..2..32
.3..2.22.22..2
.23.2.21.2..22
..2.2.21.2.12
..22.121.2112
...2.121121.2
...12.12121.1
....1.12.12.1
....11.2.1.1
.....1.21.11
.....1.11.1
......1111
......0110
`);
plant('rice_bottom', RICE, `
.....12112
.....21.21
....1.21.12
.....12.12
.....1121
.....112.1
......1121
.....1.11
......1121
......1.11
......1121
......1111
......1.11
......1111
......0110
......0.10
`);
plant('rice_2_top', RICE, `
.......3
.....8.2..3
.....832.38
..3..82.2.83
..82.2.2.2.38
.38.2.2.22..83
.8..2.22.2.3.8
..3.2.2.12.28
...2.22.1.2.38
...2.21.12.2.3
....2.21122.3
....2.2112.2
.....12112
.....21121
.....12112
`);
plant('rice_3_top', RICE, `
......66
.....6752.66
..66.752.6576
.6752.2.25.765
.765..2.22..576
676.2.22.2.6.75
65.32.2.12.765
.5.2.22.1.2.576
...2.21.12.2.5
....2.21122.3
....2.2112.2
.....12112
.....21121
.....12112
`);

/* -------------------------------------------------------------- lemon */

plants.icon('lemon_leaves', '1d4220 2b5a26 3d7630 5a963a 80b54a', `
33.2210.3432..21
4432.1.34432.321
3321.0.22321.2.1
.21.2331.210.132
1.0.34432.1.3433
.233.23321..2332
34432.121.23.221
23321.0.1344310.
.221.33.23332.12
0.1.34421.221.33
23..23321.1..344
343210.12.233.22
23321.23.23443.1
.221.3443.2332.2
1.0.12332.1221.3
32.1.1221.0.1.34
`);
stamp('lemon_leaves_blossom', 'lemon_leaves', 'ffffff e9dbe4 f3c64a c9b6c4', `
.0.
020
131
`, [[2, 2], [10, 5], [4, 9], [12, 12]]);
stamp('lemon_leaves_fruit', 'lemon_leaves', '1d4220 a87a10 dba81c f9d636 fff3a0', `
.00.
.43.
4332
3332
.21.
`, [[2, 2], [10, 6], [4, 10]]);
plant('lemon_sapling', '1d4220 2b5a26 3d7630 5a963a 80b54a 4f3a1c 7a5c30 f9d636 dba81c', `
......343
....3432343
...343213432
..34321.2343
..2321342.321
...213432212
..3422.21343
..232176.321
...21.561187
......56..8
......56
......55
`);

/* ------------------------------------------------- what is harvested */

icon('tomato', '5a0f0f 8f1616 c4221d e8402c ff9a70 1f4a1a 3c7a2a 6fae40', `

.......55
...55..67..55
...5665675665
....567667765
...0055677500
..033336553320
.03443335333210
.03443333332210
.03433333332210
.02333333322110
.02233332222110
..012222222110
...0111221110
.....000000
`);
icon('corn', '8a5a0c c48a18 efb92c ffdf5a fff3a6 28501a 437c28 6ca63c a3cf60', `

...........000
..........03410
.........0343210
........03423210
.....8.03432310
....87.02323210
....87603432107
...87760232107
...876602321076
..8776503210766
..8766550007665
.87665.5576655
.7655...66655
77......555
5
`);
icon('cabbage', '1b4229 2f6a3e 4f9150 7fb866 b2da86 e0f3b8', `

......0000
....00344300
...0345443420
..034553454321
.00345345543210
034034345434310
0344023454321430
0233402343212430
.023440232124420
.02234402134321
..0223340343210
...01222334210
....001122100
......0000
`);
icon('strawberry', '5e0a16 9c1424 d4252e f4544a ffb09a 1d4a1e 3a8030 74b848 ffe08a', `

.........55
.....55.576
....577566.55
.....567766765
...00566677765
..0233365566500
.02342332635320
.02332283322210
.02282333228210
..0233322832110
..012283222110
...0122322810
....01222110
.....01110
......000
`);
icon('rice', '7d6a47 a8946a d0c29c ece4ca ffffff b07a24 dba83a', `



.......00
......0430
.....034420
....04423430
...0342344230
...0453442340
..034423423440
..042344235630
.03442342344230
.02356423423420
..002332233200
....00000000
`);
icon('lemon', '7a5208 b98312 e6b41e fbdc3c fff49a fffdd8 1f4a1e 3f7f2c 76b244', `

...........66
..........6886
.......000.676
.....0033300.6
....034433320
...03455333320
..034553333210
..034533333210
.0333333332210
.0333333332110
.023333322210
.02222222110
03221111100
.0100000
..0
`);

/* ------------------------------------------------------------- dishes */

// 0-3 the wooden bowl, then the food
icon('tomato_soup', '24170a 46300f 654819 86622a 8c1d10 c63a1c ea6a34 f9a877 d9a33c ffe69a 5f9a35', `




.....333333
...3356665533
..3566998665a3
..356986899653
..32a66998a623
..132556655231
..012322223210
...0123333210
....01222110
.....000000
`);
icon('bigos', '24170a 46300f 654819 86622a 6a3f14 9a6222 c98d36 ecc878 7a2418 b8492f e5876a 5f8a35', `




.....333333
...3379a86733
..367988667653
..35667769a763
..327b66798823
..132567766231
..012322223210
...0123333210
....01222110
.....000000
`);
icon('strawberry_rice', '24170a 46300f 654819 86622a cfc9b4 ebe6d4 ffffff 9c1424 d4252e f8776a 5f9a35', `



.......aa
......9a98
....669888766
...66568876656
..366566776563
..356656566653
..325565565523
..132455455231
..012322223210
...0123333210
....01222110
.....000000
`);
icon('popcorn', '24170a 46300f 654819 86622a c9962e f0cf6c fff0bc ffffff', `


......776
....67766776
...7765776576
..67577657667
..775667765776
..356765677653
..324567665423
..132445544231
..012322223210
...0123333210
....01222110
.....000000
`);
icon('cabbage_rolls', '3a2611 6b4a22 99703a c39a5c 2f5f2c 558a3c 86b455 bcdc86 8c1d10 d2452a f58a5c 5f9a35', `




...4444.4444
..46775467754
.4677654677654
.46799a99a7654
.4699a9999a954
4569998b99999544
459899559995b954
3458855548855543
.22344443444332
..112222222211
....00000000
`);
icon('roasted_corn', '5a3208 8f5a10 c98c1e efb936 ffe07a 3f2408 6b4a22 a87c42', `

...........000
..........03410
.........0342110
........03413210
.......03432310
......02113210
.....03432110
....02323210
....0211210
...0323210
...021110
..67000
.67
65
5
`);
icon('strawberry_shake', '6b3a1a a5673a d09a62 7fa3b8 b8d3de eef7fa b34a62 e07a90 f8a9b6 ffdfe2', `

.....0000
.....0120
.....3553
......3.3
.....33.33
....35....3
...35999983
...38999883
...38878773
...38887763
...37877663
....333333
`);
icon('lemonade', '6b3a1a a5673a d09a62 7fa3b8 b8d3de eef7fa c99a1c ecc63a fbe372 fff8c4', `

.....0000
.....0120
.....3553
......3.3
.....33.33
....35....3
...35899983
...38977983
...38797873
...38977963
...37888763
....333333
`);
icon('pizza', '5a2f0c 94581c c98636 edb766 8c1d10 cf3f26 f2c554 ffe694 fff6cc 3f7f2c', `


.....111111
...1133333311
..137762677731
.13754726547731
.13755427557971
1377777277777731
1322222222222231
1377547277977731
.13755427547731
.03777727557630
..033776267330
..0022333332200
....00222200
......0000
`);

/* ------------------------------------------------------------- blocks */

// Pizza from above. Its four slices are cut along the middle.
plants.icon('pizza_top', '94581c c98636 edb766 8c1d10 cf3f26 e9683f f2c554 ffe694 fff6cc 3f7f2c d9a23c', `

.....111111
...1122222211
..12677a776621
..26775a477762
.127754a3476721
.127678a4377891
.126787a677a771
.12aaaaaaaaaa21
.127767a9687771
.126975a7768541
.127544a7754421
..26744a779462
..12677a767621
...1122222211
.....111111
`);
plants.icon('pizza_side', '94581c c98636 edb766 cf3f26 f2c554', `
1221122112211221
0110011001100110
`);

/* ------------------------------------------------------------- models */

const whole = [0, 0, 16, 16];
/** A sheet seen from both sides. Farmland is a pixel lower than a block, so crops stand a pixel lower too. */
const sheetAt = (texture, axis, at, y, turn) => {
  const flat = axis === 'x';
  const face = { texture: '#' + texture, uv: whole };
  return { from: flat ? [at, y, 0] : [0, y, at], to: flat ? [at, y + 16, 16] : [16, y + 16, at], shade: false,
    ...turn ? { rotation: { axis: 'y', angle: turn, origin: [8, 8, 8] } } : {}, faces: flat ? { east: face, west: face } : { south: face, north: face } };
};
/** Two crossed sheets, for plants that stand alone. */
const cross = (texture, y = -1) => [-45, 45].map((turn) => sheetAt(texture, 'z', 8, y, turn));
/** Four sheets like those of wheat, for plants that fill the field. */
const rows = (texture, y = -1) => [4, 12].flatMap((at) => [sheetAt(texture, 'x', at, y), sheetAt(texture, 'z', at, y)]);
function box([x, y, z], [w, h, d], texture, uvs) {
  const faces = {};
  for (const [side, width, height] of [['up', w, d], ['down', w, d], ['north', w, h], ['south', w, h], ['east', d, h], ['west', d, h]]) {
    const [u, v, name = texture] = uvs[side] ?? uvs.side;
    faces[side] = { texture: '#' + name, uv: [u, v, u + width, v + height] };
  }
  return { from: [x, y, z], to: [x + w, y + h, z + d], faces };
}
const head = (size, high) => box([8 - size / 2, -1, 8 - size / 2], [size, high, size], 'cabbage_head', { up: [4 - size / 2, 4 - size / 2], down: [0, 8], side: [12 - size / 2, 0] });
/** A quarter of the pizza with a stepped corner. */
function slice(left, near) {
  const x = left ? 1 : 8, z = near ? 1 : 8;
  const part = (from, size) => box(from, size, 'pizza_side', { up: [from[0], from[2], 'pizza_top'], down: [from[0], from[2], 'pizza_top'], side: [0, 0] });
  return [part([x, 0, near ? 4 : 8], [7, 2, 4]), part([left ? 4 : 8, 0, near ? 1 : 12], [4, 2, 3])];
}
const quarters = [[false, false], [true, false], [true, true], [false, true]].map(([left, near]) => slice(left, near));
export const models = {
  tomato_0: cross('tomato_0'), tomato_1: cross('tomato_1'),
  corn_0: cross('corn_0'), corn_1: cross('corn_1'),
  ...Object.fromEntries(['tomato', 'corn'].flatMap((id) => [2, 3].flatMap((age) => ['bottom', 'top'].map((half) => [`${id}_${age}_${half}`, cross(`${id}_${age}_${half}`)])))),
  cabbage_0: cross('cabbage_0'), cabbage_1: cross('cabbage_1'),
  cabbage_2: [...cross('cabbage_1'), head(4, 5)], cabbage_3: [...cross('cabbage_2'), head(8, 7)],
  strawberry_0: rows('strawberry_0'),
  // Crossed sheets fill the middle of the bush.
  ...Object.fromEntries([1, 2, 3].map((age) => ['strawberry_' + age, [...rows('strawberry_' + age), ...cross('strawberry_' + age)]])),
  rice_0: cross('rice_0', 0), rice_1: cross('rice_1', 0), rice_bottom: cross('rice_bottom', 0), rice_2_top: cross('rice_2_top', 0), rice_3_top: cross('rice_3_top', 0),
  lemon_sapling: cross('lemon_sapling', 0),
  ...Object.fromEntries(['lemon_leaves', 'lemon_leaves_blossom', 'lemon_leaves_fruit'].map((id) => [id, [box([0, 0, 0], [16, 16, 16], id, { side: [0, 0] })]])),
  ...Object.fromEntries([1, 2, 3, 4].map((left) => ['pizza_' + left, quarters.slice(4 - left).flat()])),
};
/** The models of each crop by age, the lower block first. */
export const stages = {
  ...Object.fromEntries(['tomato', 'corn'].map((id) => [id, [[id + '_0'], [id + '_1'], ...[2, 3].map((age) => ['bottom', 'top'].map((half) => `${id}_${age}_${half}`))]])),
  ...Object.fromEntries(['cabbage', 'strawberry'].map((id) => [id, [0, 1, 2, 3].map((age) => [id + '_' + age])])),
  rice: [['rice_0'], ['rice_1'], ['rice_bottom', 'rice_2_top'], ['rice_bottom', 'rice_3_top']],
};
/** The lemon tree: a short oak trunk and a small round crown of whole blocks, low enough to pick from the ground. */
export const lemonTree = [0, 1, 2, 3].map((y) => ['trunk', 0, y, 0]);
for (const [y, reach, wide] of [[2, 2, 1], [3, 3, 2], [4, 2, 1]]) for (let x = -wide; x <= wide; x++) for (let z = -wide; z <= wide; z++) {
  if (Math.abs(x) + Math.abs(z) <= reach && (x || z || y > 3)) lemonTree.push(['leaves', x, y, z]);
}
/** The same tree for the game. Leaves know how far the trunk is, and those that the sun reaches can blossom. */
export const grownTree = lemonTree.map(([part, x, y, z]) => {
  if (part === 'trunk') return ['minecraft:oak_log[axis=y]', x, y, z];
  const filled = (a, b, c) => lemonTree.some(([, i, j, k]) => i === x + a && j === y + b && k === z + c);
  const open = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].some((way) => !filled(...way));
  // The top of the trunk is at 3, and the crown has no gaps.
  const distance = Math.abs(x) + Math.abs(z) + Math.max(0, y - 3);
  return [`foodandfestivities:lemon_leaves[distance=${distance},fruit=${open ? 'blossom' : 'none'}]`, x, y, z];
});
