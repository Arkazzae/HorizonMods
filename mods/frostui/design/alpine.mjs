// Frost UI's Alpine wordmark, chiselled slate controls and three enamel pins.
import { encodePng } from '../../furnitureanddecor/design/lib/png.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';
import { glyph } from './alphabet.mjs';
const folder = new URL('../../../web/alpine/', import.meta.url);
mkdirSync(folder, { recursive: true });
const ink = 0x102037;
function art(name, w, h, draw) {
  const pixels = new Uint8ClampedArray(w * h * 4);
  function put(x, y, c, shade = 0) {
    if (x < 0 || y < 0 || x >= w || y >= h) return;
    const k = 4 * (x + y * w);
    pixels[k] = (c >> 16) + shade;
    pixels[k + 1] = ((c >> 8) & 255) + shade;
    pixels[k + 2] = (c & 255) + shade;
    pixels[k + 3] = 255;
  }
  function rect(x, y, width, height, c) {
    for (let i = 0; i < width; i++) for (let j = 0; j < height; j++) put(x + i, y + j, c);
  }
  draw(put, rect);
  writeFileSync(new URL(name + '.png', folder), encodePng(w, h, pixels));
}
for (const on of [false, true])
  art(on ? 'active' : 'button', 200, 20, (put, rect) => {
    let state = 1761;
    const rand = () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) / 4294967296;
    rect(0, 0, 200, 20, on ? 0xc1fffd : 0x101827);
    rect(1, 1, 198, 18, on ? 0x133758 : 0x354352);
    rect(1, 1, 197, 17, on ? 0x89ebe8 : 0xbac7cc);
    rect(2, 2, 196, 16, on ? 0x337593 : 0x566577);
    for (let y = 2; y < 17; y++)
      for (let x = 2; x < 198; x++) {
        const grain = rand() * 11 - 5 + (Math.sin(x * 0.29) + Math.cos(y * 1.6 + x * 0.09)) * 2;
        put(x, y, on ? 0x35788e : 0x697887, grain + 9 - y + (y < 9 ? 4 : 0));
      }
    for (const x of [1, 197]) {
      rect(x, 1, 2, 2, on ? 0xe0fffc : 0xe7eeed);
      rect(x, 16, 2, 2, on ? 0x69d8e6 : 0x9facba);
    }
    for (const x of [0, 199]) for (const y of [0, 19]) put(x, y, ink);
  });
const outlines = {
  F: ['1111111', '1111111', '1100000', '1111110', '1111110', '1100000', '1100000', '1100000'],
  R: ['1111110', '1111111', '1100011', '1100011', '1111110', '1111100', '1101110', '1100111'],
  O: ['0111110', '1111111', '1100011', '1100011', '1100011', '1100011', '1111111', '0111110'],
  S: ['0111111', '1111111', '1100000', '1111110', '0111111', '0000011', '1111111', '1111110'],
  T: ['11111111', '11111111', '00011000', '00011000', '00011000', '00011000', '00011000', '00011000'],
  U: ['1100011', '1100011', '1100011', '1100011', '1100011', '1100011', '1111111', '0111110'],
  I: ['111111', '111111', '001100', '001100', '001100', '001100', '111111', '111111'],
};
function word(s, lookup, scale, spacing, gap) {
  const mask = [];
  let cursor = 0;
  for (const ch of s) {
    if (ch === ' ') {
      cursor += gap;
      continue;
    }
    const rows = lookup(ch);
    for (const [j, row] of rows.entries())
      for (let i = 0; i < row.length; i++)
        if (row[i] === '1') {
          for (let u = 0; u < scale; u++)
            for (let v = 0; v < scale; v++) mask.push([cursor + i * scale + u, j * scale + v]);
        }
    cursor += rows[0].length * scale + spacing;
  }
  return { mask, width: cursor - spacing };
}
art('heading', 256, 44, (put, rect) => {
  const { mask, width } = word('FROST UI', (ch) => outlines[ch], 4, 4, 22);
  const x0 = Math.floor((256 - width) / 2),
    y0 = 3;
  const inside = new Set(mask.map(([x, y]) => x + y * 256));
  for (let depth = 6; depth >= 0; depth--) {
    const dx = Math.floor(depth / 2);
    for (const [x, y] of mask) rect(x + x0 + dx - 2, y + y0 + depth - 2, 5, 5, ink);
  }
  for (let depth = 6; depth > 0; depth--) {
    const dx = Math.floor(depth / 2);
    for (const [x, y] of mask) put(x + x0 + dx, y + y0 + depth, depth === 6 ? 0x25445d : 0x366280);
  }
  for (const [x, y] of mask) {
    const idx = x + y * 256;
    const edge = !inside.has(idx - 256) || !inside.has(idx - 1);
    const shade = !inside.has(idx + 256) || !inside.has(idx + 1);
    const tone = y < 6 ? 0xf9ffff : y < 14 ? 0xdaeff5 : y < 24 ? 0xb3d6e5 : 0x94bdd7;
    const speckle = (x * 41 + y * 133 + x * y * 179) % 83;
    put(
      x + x0,
      y + y0,
      edge ? 0xffffff : shade ? 0x6d9fc6 : tone,
      edge || shade ? 0 : speckle < 3 ? 10 : speckle > 78 ? -9 : 0,
    );
  }
  // An amber four-point guide star between the two words.
  for (const [r, color] of [
    [11, ink],
    [9, 0xc7722e],
    [7, 0xffcb53],
    [4, 0xfffcdc],
  ]) {
    for (let j = -r; j <= r; j++)
      for (let i = -r; i <= r; i++) {
        if (Math.abs(i) * 1.23 + Math.abs(j) + Math.abs(i * j) * 0.22 <= r)
          put(x0 + 172 + i, y0 + 16 + j, color);
      }
  }
});
art('subtitle', 128, 14, (put, rect) => {
  const { mask, width } = word('ALPINE EDITION', glyph, 1, 2, 4);
  const left = Math.round((128 - width) / 2);
  for (const [x, y] of mask) rect(x + left - 1, y + 2, 3, 5, ink);
  for (const [x, y] of mask) put(x + left, y + 3, y < 5 ? 0xfff8d4 : 0xffcb69);
  for (let i = 0; i < 2; i++) {
    const x = i ? 128 - left + 3 : 2;
    rect(x, 5, left - 5, 4, ink);
    rect(x + 1, 6, left - 7, 1, 0xffcf6d);
  }
});
function pin(name, lines, colors) {
  if (lines.length !== 15 || lines.some((r) => r.length !== 15)) throw Error(name);
  art(name, 15, 15, (put) => {
    for (const [y, row] of lines.entries())
      for (const [x, c] of [...row].entries()) {
        if (c !== '.') put(x, y, c === '#' ? ink : colors[c]);
      }
  });
}
pin(
  'friends',
  [
    '...............',
    '...####...###..',
    '..#yyyy#.#aaa#.',
    '..#yYyy#.#aAa#.',
    '..#yyyo#.#aat#.',
    '..#yoo#...#tt#.',
    '...###...####..',
    '..#####.#aaaa#.',
    '.#yYyyy#aaaatt#',
    '#yyYyyyy#atttt#',
    '#yyyyyoo#######',
    '#yyooooo#......',
    '.#######.......',
    '...............',
    '...............',
  ],
  { y: 0xffbe5b, Y: 0xfff2ae, o: 0xd77932, a: 0x83eeee, A: 0xebfffd, t: 0x3797ae },
);
pin(
  'language',
  [
    '.....#####.....',
    '...##wwaww##...',
    '..#wwawaawww#..',
    '.#wwaaawwabba#.',
    '.#aaaaawwaabb#.',
    '#wawwwwwaaabbb#',
    '#wwawwwwabbbbb#',
    '#wwwwwwwaabbbb#',
    '#bwwwwwwaaaabb#',
    '#baawwwwaaaabb#',
    '.#bawwbaaaabb#.',
    '.#bawwbbaabbb#.',
    '..#bbbbbabbw#..',
    '...##bbbbb##...',
    '.....#####.....',
  ],
  { w: 0xe7fffd, a: 0x5ed8af, b: 0x3076af },
);
pin(
  'accessibility',
  [
    '......###......',
    '.....#www#.....',
    '.....#wwb#.....',
    '.##...###...##.',
    '#ww###www###ww#',
    '#bwwwwwwwwwwwb#',
    '.###bbwwwbb###.',
    '....##www##....',
    '.....#wwb#.....',
    '....#wwwbw#....',
    '....#ww#wb#....',
    '...#ww#.#wb#...',
    '...#wb#.#wb#...',
    '..#wb#...#wb#..',
    '...##.....##...',
  ],
  { w: 0xf9fcff, b: 0x9fcee0 },
);
