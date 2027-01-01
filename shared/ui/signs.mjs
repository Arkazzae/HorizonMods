// Small signs of the shared window: what an ingredient comes from, what a rod is good at, what is still locked.
import { encodePng } from '../../mods/furnitureanddecor/design/lib/png.mjs';
import { bytes, sheet } from './draw.mjs';
const { icons, icon } = sheet();

icon('cupboard', '2a1a0c 6b4a24 a07a45 d0ad70 f1d06a', `
0000000
0233320
0222220
0114110
0222220
0111110
0000000
`);
icon('star', '7a4a08 e0a21a ffe27a', `
...0
..020
0002000
0122210
.01210
.01010
.00.00
`);
icon('lock', '2b2b2b 6a6a6a a5a5a5 d8d8d8', `
..000
.03220
.0...0
0000000
0322210
0320210
0220110
0000000
`);
icon('flame_off', '8b8b8b', `
......0
..0...00...0
..00..0...00
...0.00...0
..00.0...00
..0..00..0
..00..0..00
...0.00...0
..00.0...00
..0..00..0
..00..0..00
...00.00..00
`);
icon('line', '3a2614 8c6b42 86a5ae e6f0ee', `
0000000
0111110
.03230
.032302
.03230.2
01111102
00000002
.......2
`);
icon('hook', '2b2b2b 7d7d7d d8d8d8', `
....000
....020
....020
000.020
020.020
0210120
.02220
..000
`);
icon('reel', '2b2b2b 8f8f8f d8d8d8 e0a21a', `
..0000
.022210
02133120
02133110
0213311033
.01111033
..0000
`);
icon('wear', '3a2614 8c6b42 c79c66 2b2b2b', `
.......00
......0210
.....0210
....3210
...0213
..0210
.0210
0210
.00
`);
icon('time', '2b2b2b f2f2f2 c9c9c9 b02b24', `
..0000
.011110
01110110
01110110
01110020
01111120
.022220
..0000
`);
icon('strike', '4a0f0a d83a2a ffd0b0', `
...00
..0120
..0110
..0110
..0110
...00
..0120
...00
`);
icon('water', '1f3f7a 3f76e4 a9c8ff', `
...0
...0
..010
.01210
.01110
0121110
0111110
.01110
..000
`);
icon('lava', '7a1f08 e8641a ffd45a', `
...0
...0
..010
.01210
.01110
0121110
0111110
.01110
..000
`);
icon('void', '241531 7a4a9c dcaaf2', `
...0
...0
..010
.01210
.01110
0121110
0111110
.01110
..000
`);
icon('acid', '35461c 8fb52c e9f79a', `
...0
...0
..010
.01210
.01110
0121110
0111110
.01110
..000
`);
/** The pictures of some signs, cut to their size, for `textures/gui/sprites/sign/`. */
export const signs = (...names) => names.map((name) => {
  const pixels = icons[name];
  const drawn = pixels.flatMap((c, i) => (c ? [i] : []));
  const [width, height] = [(i) => i % 16, (i) => i >> 4].map((of) => Math.max(...drawn.map(of)) + 1);
  const rows = Array.from({ length: height }, (_, y) => pixels.slice(y * 16, y * 16 + width));
  return [name, encodePng(width, height, new Uint8Array(bytes(rows.flat())))];
});
