// Build "Frost Pixel", a TrueType version of alphabet.mjs with the
// accented letters of the editor's languages. One pixel is 1/8 em, so sizes
// that are multiples of 8 px stay sharp. Run with Node 24+. No dependencies.
import { writeFileSync } from 'node:fs';
import { glyph } from './alphabet.mjs';

const PIXEL = 128,
  EM = 8 * PIXEL,
  BASELINE = 7;

// A shape is a list of rows. `top` is the row of the first one, counted from
// the cap height. Accents on capitals rise above it to row -3.
const shape = (rows, top = 0) => ({ rows: rows.split(' '), top });
const accents = {
  acute: '.# #.',
  grave: '#. .#',
  circumflex: '.#. #.#',
  tilde: '.#.# #.#.',
  diaeresis: '#.#',
  dot: '#',
};
const composed = {
  acute: 'ÁAáaĆCćcÉEéeÍIíiŃNńnÓOóoŚSśsÚUúuŹZźz',
  grave: 'ÀAàaÈEèeÙUùu',
  circumflex: 'ÂAâaÊEêeÎIîiÔOôoÛUûu',
  tilde: 'ÑNñn',
  diaeresis: 'ÄAäaËEëeÏIïiÖOöoÜUüuŸYÿy',
  dot: 'ŻZżz',
};
const shapes = {
  Ł: shape('.#.... .#.... .#.#.. .##... ##.... .#.... .#####'),
  ł: shape('##.. .#.. .##. ##.. .#.. .#.. .##.'),
  ß: shape('.##.. #..#. #..#. #.##. #...# #...# #.##.'),
  Œ: shape('.####### #..#.... #..#.... #..####. #..#.... #..#.... .#######'),
  œ: shape('.##.##. #..#..# #..#### #..#... .##.###', 2),
  '¡': shape('# . # # # # #'),
  '¿': shape('..#.. ..... ..#.. .#... #.... #...# .###.'),
  '«': shape('..#..# .#..#. #..#.. .#..#. ..#..#', 1),
  '»': shape('#..#.. .#..#. ..#..# .#..#. #..#..', 1),
  '’': shape('.# .# #.'),
  '‘': shape('.# #. #.'),
  '”': shape('.#.# .#.# #.#.'),
  '“': shape('.#.# #.#. #.#.'),
  '„': shape('.#.# .#.# #.#.', 6),
  '–': shape('#####', 3),
  '—': shape('#######', 3),
  '−': shape('#####', 3),
  '…': shape('#.#.#', 6),
  '·': shape('#', 3),
  '•': shape('## ##', 3),
  '×': shape('#...# .#.#. ..#.. .#.#. #...#', 1),
  '°': shape('.#. #.# .#.'),
};
const letter = (char) => ({
  rows: glyph(char).map((row) => row.replaceAll('0', '.').replaceAll('1', '#')),
  top: 0,
});

// Draw shapes on top of each other at a column and row offset.
function overlay(...layers) {
  const top = Math.min(...layers.map(([part]) => part.top));
  const bottom = Math.max(...layers.map(([part]) => part.top + part.rows.length));
  const width = Math.max(...layers.map(([part, x]) => x + part.rows[0].length));
  const cells = Array.from({ length: bottom - top }, () => Array(width).fill('.'));
  for (const [part, left] of layers)
    part.rows.forEach((row, y) =>
      [...row].forEach((cell, x) => {
        if (cell === '#') cells[part.top - top + y][left + x] = '#';
      }),
    );
  return { rows: cells.map((row) => row.join('')), top };
}

for (let code = 33; code <= 126; code++) shapes[String.fromCharCode(code)] = letter(String.fromCharCode(code));
for (const [name, pairs] of Object.entries(composed))
  for (let i = 0; i < pairs.length; i += 2) {
    const [char, base] = pairs.slice(i, i + 2);
    const body = letter(base);
    if (base === 'i') body.rows = body.rows.map((row, y) => (y < 2 ? '...' : row));
    const mark = shape(accents[name]);
    // Leave one empty row between the mark and the letter.
    mark.top = (base < 'a' ? -1 : 1) - mark.rows.length;
    shapes[char] = overlay([body, 0], [mark, Math.ceil((body.rows[0].length - mark.rows[0].length) / 2)]);
  }
for (const [char, base] of ['Ąą', 'Ęę'].flatMap((pair) => [...pair].map((c) => [c, c.normalize('NFD')[0]])))
  shapes[char] = overlay([letter(base), 0], [shape('#. .#', 7), 3]);
for (const [char, base] of ['ÇC', 'çc']) shapes[char] = overlay([letter(base), 0], [shape('.# ##', 7), 1]);

// Trace the outline of all filled pixels, clockwise around ink.
function outline({ rows, top }) {
  const filled = (x, y) => rows[y]?.[x] === '#';
  const next = new Map();
  const edge = (ax, ay, bx, by) => {
    const key = ax + ',' + ay;
    next.set(key, [...(next.get(key) ?? []), [bx, by]]);
  };
  rows.forEach((row, y) =>
    [...row].forEach((_, x) => {
      if (!filled(x, y)) return;
      if (!filled(x, y - 1)) edge(x, y, x + 1, y);
      if (!filled(x + 1, y)) edge(x + 1, y, x + 1, y + 1);
      if (!filled(x, y + 1)) edge(x + 1, y + 1, x, y + 1);
      if (!filled(x - 1, y)) edge(x, y + 1, x, y);
    }),
  );
  const contours = [];
  while (next.size) {
    const [start] = next.keys();
    const points = [];
    let at = start.split(',').map(Number),
      heading = [0, 0];
    do {
      const key = at.join(',');
      const exits = next.get(key);
      // Where two pixels touch by a corner, turn right to keep them apart.
      const right = [-heading[1], heading[0]];
      let index = exits.findIndex(([x, y]) => x - at[0] === right[0] && y - at[1] === right[1]);
      if (index < 0) index = 0;
      const [to] = exits.splice(index, 1);
      if (!exits.length) next.delete(key);
      const step = [to[0] - at[0], to[1] - at[1]];
      if (step[0] !== heading[0] || step[1] !== heading[1]) points.push(at);
      heading = step;
      at = to;
    } while (at.join(',') !== start);
    contours.push(points.map(([x, y]) => [x * PIXEL, (BASELINE - top - y) * PIXEL]));
  }
  return contours;
}

const bytes = (...fields) => {
  const parts = fields.map(([size, value]) => {
    const part = Buffer.alloc(size);
    part.writeIntBE(value >= 2 ** (size * 8 - 1) ? value - 2 ** (size * 8) : value, 0, size);
    return part;
  });
  return Buffer.concat(parts);
};
const u16 = (value) => [2, value];
const u32 = (value) => [4, value];
const long = u32(0);

const glyphs = [
  { code: 0, advance: 6, contours: outline(shape('##### #...# #...# #...# #...# #...# #####')) },
  { code: 32, advance: 4, contours: [] },
  { code: 160, advance: 4, contours: [] },
  ...Object.entries(shapes).map(([char, part]) => ({
    code: char.codePointAt(0),
    advance: part.rows[0].length + 1,
    contours: outline(part),
  })),
].sort((a, b) => a.code - b.code);

for (const item of glyphs) {
  const points = item.contours.flat();
  const xs = points.map(([x]) => x),
    ys = points.map(([, y]) => y);
  item.box = points.length ? [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)] : [0, 0, 0, 0];
  let end = -1,
    previous = [0, 0];
  const deltas = points.map((point) => {
    const delta = [point[0] - previous[0], point[1] - previous[1]];
    previous = point;
    return delta;
  });
  const data = points.length
    ? Buffer.concat([
        bytes(...[item.contours.length, ...item.box].map(u16)),
        bytes(...item.contours.map((contour) => u16((end += contour.length))), u16(0)),
        Buffer.alloc(points.length, 1),
        bytes(...deltas.map(([x]) => u16(x))),
        bytes(...deltas.map(([, y]) => u16(y))),
      ])
    : Buffer.alloc(0);
  item.data = Buffer.concat([data, Buffer.alloc(-data.length & 3)]);
}

const box = [0, 1, 2, 3].map((i) => Math[i < 2 ? 'min' : 'max'](...glyphs.map((item) => item.box[i])));
const widest = Math.max(...glyphs.map((item) => item.advance)) * PIXEL;
const ascent = BASELINE * PIXEL,
  descent = PIXEL;

// One segment per run of consecutive codes. Glyph order follows the codes.
const runs = [];
glyphs.forEach(({ code }, index) => {
  if (!index) return;
  const last = runs.at(-1);
  if (last?.end === code - 1) last.end = code;
  else runs.push({ start: code, end: code, delta: index - code });
});
runs.push({ start: 0xffff, end: 0xffff, delta: 1 });
const power = 2 ** Math.floor(Math.log2(runs.length));
const mapping = bytes(
  ...[4, 16 + runs.length * 8, 0, runs.length * 2, power * 2, Math.log2(power)].map(u16),
  u16(runs.length * 2 - power * 2),
  ...runs.map((run) => u16(run.end)),
  u16(0),
  ...runs.map((run) => u16(run.start)),
  ...runs.map((run) => u16(run.delta & 0xffff)),
  ...runs.map(() => u16(0)),
);

const strings = [
  [1, 'Frost Pixel'],
  [2, 'Regular'],
  [4, 'Frost Pixel Regular'],
  [6, 'FrostPixel-Regular'],
].map(([id, text]) => [id, Buffer.from(text, 'utf16le').swap16()]);
let offset = 0;
const names = Buffer.concat([
  bytes(...[0, strings.length, 6 + strings.length * 12].map(u16)),
  ...strings.map(([id, text]) => {
    offset += text.length;
    return bytes(...[3, 1, 0x409, id, text.length, offset - text.length].map(u16));
  }),
  ...strings.map(([, text]) => text),
]);

let position = 0;
const locations = bytes(...glyphs.map(({ data }) => u32((position += data.length) - data.length)), u32(position));
const tables = {
  'OS/2': Buffer.concat([
    bytes(...[4, (widest / 2) | 0, 400, 5, 0, 512, 512, 0, 64, 512, 512, 0, 256, 64, 256, 0].map(u16)),
    Buffer.alloc(10),
    bytes(long, long, long, long),
    Buffer.from('NONE'),
    // Regular weight, and use the typographic line metrics below.
    bytes(...[0xc0, 32, 0x2212, ascent, -descent, 0, BASELINE * PIXEL + 3 * PIXEL, 2 * PIXEL].map(u16)),
    bytes(long, long),
    bytes(...[5 * PIXEL, 7 * PIXEL, 0, 32, 1].map(u16)),
  ]),
  cmap: Buffer.concat([bytes(u16(0), u16(1), u16(3), u16(1), u32(12)), mapping]),
  glyf: Buffer.concat(glyphs.map(({ data }) => data)),
  head: bytes(
    u32(0x00010000),
    u32(0x00010000),
    long,
    u32(0x5f0f3cf5),
    ...[3, EM].map(u16),
    long,
    long,
    long,
    long,
    ...[...box, 0, 8, 2, 1, 0].map(u16),
  ),
  hhea: bytes(
    u32(0x00010000),
    ...[ascent, -descent, 0, widest, box[0], 0, box[2], 1, 0, 0, 0, 0, 0, 0, 0, glyphs.length].map(u16),
  ),
  hmtx: bytes(...glyphs.flatMap((item) => [u16(item.advance * PIXEL), u16(item.box[0])])),
  loca: locations,
  maxp: bytes(
    u32(0x00010000),
    u16(glyphs.length),
    u16(Math.max(...glyphs.map((item) => item.contours.flat().length))),
    u16(Math.max(...glyphs.map((item) => item.contours.length))),
    ...[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0].map(u16),
  ),
  name: names,
  post: bytes(u32(0x00030000), long, u16(-PIXEL), u16(PIXEL), long, long, long, long, long),
};

const checksum = (data) => {
  let sum = 0;
  for (let i = 0; i < data.length; i += 4) sum = (sum + data.readUInt32BE(i)) >>> 0;
  return sum;
};
const count = Object.keys(tables).length;
const directory = [bytes(u32(0x00010000), ...[count, 128, 3, count * 16 - 128].map(u16))];
let start = 12 + count * 16;
const body = [];
let head;
for (const [tag, data] of Object.entries(tables)) {
  const padded = Buffer.concat([data, Buffer.alloc(-data.length & 3)]);
  directory.push(Buffer.from(tag), bytes(u32(checksum(padded)), u32(start), u32(data.length)));
  if (tag === 'head') head = start;
  body.push(padded);
  start += padded.length;
}
const font = Buffer.concat([...directory, ...body]);
font.writeUInt32BE((0xb1b0afba - checksum(font)) >>> 0, head + 8);

const url = 'data:font/ttf;base64,' + font.toString('base64');
writeFileSync(
  new URL('../../../web/font.css', import.meta.url),
  '/* Generated by mods/frostui/design/font.mjs */\n' +
    `@font-face {\n  font-family: 'Frost Pixel';\n  src: url('${url}') format('truetype');\n}\n`,
);
