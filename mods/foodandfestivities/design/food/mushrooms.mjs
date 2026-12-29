import {artPalette} from './vanilla-art.mjs';
import {pattern, serve} from './polar.mjs';
import {shapes} from './shapes.mjs';

// Dishes made from what Deepwild's Mushroom Halls give. They join the polar dishes.
const ink = {
  ...artPalette,
  K: '#14121d',
  C: '#29263c',
  D: '#4b4569',
  E: '#7e8fc4',
  F: '#c3cdea',
};
const arts = {
  foragers_soup: `
....I....I....
...I....I.....
....I....I....
..cccccccccc..
.cYyWwyEFFyzc.
cyzOwWWfEFEyac
cyaOOwwyyEyOzO
cYyyOyGLyyyOaY
cDyyyyyyLGyyDc
.bcdddeeddccb.
.bcdddddcccb..
..bcddccccbb..
...bbcccbbb...
.....bbbb.....
`,
  ink_pasta: `
.....KKKKK....
...KKCDDCCK...
..KCDKKEFFKK..
.KCKKCEFFEKDK.
KCDKCDKEEKCKCK
KDKKDKKCDKCDKK
nKCKKCDDKKCKDn
cnKKDKKKCDKKnc
bcnnKKDKKKnncb
.bcffnnnnffcb.
..bbcccccccb..
....bbbbbb....
`,
  chanterelle_scramble: `
.....YYYYY....
...YYzWzYLYY..
..YzOYYzYYzzY.
.YzOaOYyzOYYzY
.yYyOyYzOaOYYy
yYzYYLYYYOyzYy
nyYzOYYzLYYyyn
cnyOaOyYYYzynn
bcnyOyyyyyynnb
.bcffnnnnffcb.
..bbcccccccb..
....bbbbbb....
`,
};
pattern(
  'forager',
  '7a3f1c a85a24 cb7b2e e29a3f f0b858 f9d684 fff1c4 ffffff 4c7a2e 7da53f 7e8fc4 c3cdea ed7716 ffc33f',
  `
1122112221211112
1223312233322121
1222344333366321
2133566483677632
22347665339665a2
2345ddc43344abb2
22444dc5334abba2
2233cc33543aab32
2338944333543332
2255334466453942
2344956776449832
2234458665433331
1234533554dd4322
12133344435dc321
1222211222332121
1112211221111211`,
);
pattern(
  'noodles',
  '0e0c15 1a1726 29263c 433d5f 6a638b',
  `
0123322100123321
1233443212334432
0112233223443221
1001122334432210
2110012334321100
3322101223210012
4433211112100123
3344321001001234
2233443210112344
1122334322123433
0011233433233322
1100122344332211
2211011233443210
3322100122334321
4332110011223432
2321001200112332`,
);

/** The same boxes turned by a quarter of the plate, `q` times. */
const turned = (boxes, q) =>
  boxes.map((box) => {
    let [x, y, z, X, Y, Z, t] = box;
    for (let i = 0; i < q; i++) [x, z, X, Z] = [16 - Z, x, 16 - z, X];
    return [x, y, z, X, Y, Z, t];
  });
const chanterelle = (x, y, z) => [
  [x + 0.5, y, z + 0.5, x + 1.5, y + 1.2, z + 1.5, 'pixel_a'],
  [x, y + 1.2, z, x + 2, y + 2, z + 2, 'pixel_y'],
  [x + 0.5, y + 2, z + 0.5, x + 1.5, y + 2.1, z + 1.5, 'pixel_O'],
];
const oyster = (x, y, z) => [
  [x, y, z, x + 3, y + 0.8, z + 2, 'pixel_U'],
  [x + 0.5, y + 0.8, z + 0.25, x + 2.5, y + 1.2, z + 1.5, 'pixel_i'],
];
const parts = {
  foragers_soup: [
    shapes.bowl_soup,
    [
      [4, 5, 3, 12, 6, 13, 'forager'],
      [3, 5, 4, 4, 6, 12, 'forager'],
      [12, 5, 4, 13, 6, 12, 'forager'],
      ...chanterelle(5, 6, 4.5),
      ...chanterelle(9.5, 5.6, 9),
      ...oyster(4.5, 6, 9),
      // A piece of lion's mane with its beard over the broth.
      [8, 6, 4, 11, 7.6, 7, 'pixel_W'],
      [8.5, 7.6, 4.5, 10.5, 8.2, 6.5, 'pixel_w'],
      [8, 6, 7, 11, 6.5, 7.6, 'pixel_w'],
      [7, 6, 8, 8, 6.3, 9, 'leaf'],
      [11, 6, 7.8, 12, 6.3, 8.6, 'leaf'],
    ],
  ],
  ink_pasta: [
    shapes.plate,
    ...[0, 1, 2, 3].map((q) =>
      turned(
        [
          // A quarter of the nest, wound higher towards the middle.
          [3, 2, 4, 8, 4, 8, 'noodles'],
          [4, 2, 3, 8, 4, 4, 'noodles'],
          [4, 4, 4, 8, 5.5, 8, 'noodles'],
          [5, 5.5, 5, 8, 7, 8, 'noodles'],
          [2.4, 2, 5.5, 3, 3, 7, 'noodles'],
          ...(q % 2 ? [[4.4, 5.5, 6, 5, 6, 7.2, 'leaf']] : oyster(5, 7, 5.5)),
        ],
        q,
      ),
    ),
  ],
  chanterelle_scramble: [
    shapes.plate,
    ...[0, 1, 2, 3].map((q) =>
      turned(
        [
          [3, 2, 4, 8, 3.6, 8, 'pixel_Y'],
          [4, 2, 3, 8, 3.2, 4, 'pixel_y'],
          [4, 3.6, 4.6, 6.5, 4.8, 7, 'pixel_z'],
          [6, 3.6, 6, 8, 5.4, 8, 'pixel_Y'],
          [3.4, 3.6, 6.5, 4.6, 4.2, 8, 'pixel_y'],
          ...chanterelle(q % 2 ? 5.4 : 4.6, q % 2 ? 4.4 : 4.6, 4.8),
          [6.4, 3.6, 4.6, 7.4, 3.9, 5.2, 'leaf'],
          [7, 5.4, 6.6, 7.6, 5.7, 7.6, 'leaf'],
        ],
        q,
      ),
    ),
  ],
};
serve(ink, arts, parts);
