import { parts } from './assets.mjs';

// Upper shell, lower shell, stem and band. Rods use the same order as the album.
const colors = [
  '83ae47 fff1bc fff890 537736',
  'd47448 ebe2c4 ffce8e 984638',
  'e75334 ffebbb ffad49 813628',
  'ffbf2c 425395 fff1a6 ffe16b',
  '33caaa 246084 bffff4 194866',
  '70c9fa eafcff e8ffff 418ac0',
  'f23f32 fff8eb ff5140 b73029',
  '624052 322536 5ff9dc ff6719',
  '35404b 23273b 8affef ffba37',
  '413846 1d192b 42e5d7 ff4e13',
  '36d6be 166065 e499ff ae55ce',
  '63e0cd 1b887d 8efff1 fff2cc',
  'b8d62c 6b4f78 eaf77e e0d0a9',
];

export function bobber(index) {
  const palette = colors[index].split(' ').concat('555966', '292432');
  // Same six MCC cuboids in the hand, in flight and on the water.
  const boxes = parts.bobber.map(([from, to], i) => [
    from.map((v, j) => v - [8, 4, 8][j]),
    to.map((v, j) => v - [8, 4, 8][j]),
    [2, 0, 1, 4, 4, 4][i],
  ]);
  if (index >= 7 && index !== 10) {
    boxes.push([[-1.9, -0.35, -1.9], [1.9, 0.35, 1.9], 3]);
  } else if (index === 10) {
    for (const x of [-2.4, 2.4]) {
      boxes.push(
        [[x - 0.5, -1.15, -0.5], [x + 0.5, 1.2, 0.5], 3],
        [[x - 0.35, 1.2, -0.35], [x + 0.35, 1.8, 0.35], 2],
      );
    }
  } else {
    boxes.push([[-1.53, -0.2, -1.53], [1.53, 0.1, 1.53], 3]);
  }
  if (index !== 10) {
    const [a, b] = boxes.at(-1);
    boxes[1][0][1] = b[1];
    boxes[2][1][1] = a[1];
  }
  return { palette, boxes };
}
