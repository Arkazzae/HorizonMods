// The things of the nest that are more than a flat picture: the mask as it is worn, the shield, and the skin that is cut
// from a wall. Every picture is drawn here; the boxes are measured in its pixels.
import { painter } from '../kit.mjs';
import { COMMON } from './palette.mjs';

const shades = (letters, ramp) => Object.fromEntries([...letters].map((letter, i) => [letter, COMMON[ramp].split(' ')[i]]));
const draw = painter({
  ...shades('012345', 'acid'),
  ...shades('abcdefg', 'bone'),
  ...shades('hijklmn', 'flesh'),
  ...shades('pqrstu', 'skin'),
  // The skin of a membrane from its thin places to its veins.
  A: 'd9b3bd4c',
  B: 'c08fa85e',
  C: '9a6f957a',
  D: 'a06a86b4',
  E: '7a4a72d2',
  F: 'f6e8d68c',
});
/** Puts several drawings on one sheet of 32 pixels. */
const sheet = (parts) => {
  const all = Array.from({ length: 32 }, () => Array(32).fill('.'));
  for (const [x, y, art] of parts) art.trim().split('\n').forEach((row, dy) => [...row].forEach((c, dx) => (all[y + dy][x + dx] = c)));
  return draw(all.map((row) => row.join('')).join('\n'));
};
/** A window of a sheet of 32 pixels. A model counts it as 16. */
const window = (x, y, w, h) => ({ uv: [x, y, x + w, y + h].map((v) => v / 2), texture: '#all' });
const flip = ({ uv: [a, b, c, d], ...rest }) => ({ uv: [c, b, a, d], ...rest });

/* ---------------------------------------------------------------- mask */

export const MASK = sheet([
  // The front, from outside.
  [0, 0, `
affeeeeeda
fbbbbbbbbd
fbfeeeedbc
ebedccdcbc
ebdccccbbc
ebh4cc4hbc
dbdcbbcbbc
dbcbbbbabb
dbbbbbbbbb
acccbbbbba`],
  // One cheek, from the front to the back.
  [10, 0, `
feedc
edccb
edcba
dccba
dcba.
dcb..
cba..
ba...`],
  // The brow, seen from above with the front at the top.
  [16, 0, `
fedccdef
edcbbcde
.dcaacd.
..cbbc..
...aa...`],
  [26, 0, `
4
3
b
c
c
d
d`],
  [0, 12, `
hh
hh`],
]);
const inner = window(0, 12, 1, 1);
const rim = { up: window(1, 0, 8, 1), down: window(1, 9, 8, 1), west: window(0, 1, 1, 8), east: window(9, 1, 1, 8) };
/** A feeler leans to its side from the brow. */
const feeler = (x, angle) =>
  [[12.8, 17.8, 2, 5], [17.8, 19.8, 0, 2]].map(([low, high, v, h]) => {
    const side = window(26, v, 1, h);
    return {
      from: [x, low, 2.4],
      to: [x + 1, high, 3.4],
      rotation: { origin: [x + 0.5, 13, 2.9], axis: 'z', angle },
      ...(v === 0 && { light_emission: 11 }),
      faces: { north: side, south: side, west: side, east: side, ...(v === 0 && { up: window(26, 0, 1, 1) }) },
    };
  });
export const MASK_BOXES = [
  { from: [3, 3, 2.4], to: [13, 13, 3.4], faces: { north: window(0, 0, 10, 10), south: inner, ...rim } },
  { from: [5, 5, 1.7], to: [11, 11, 2.4], faces: { north: window(2, 2, 6, 6), up: window(2, 2, 6, 1), down: window(2, 7, 6, 1), west: window(2, 2, 1, 6), east: window(7, 2, 1, 6) } },
  { from: [2.9, 4, 3.4], to: [3.5, 12, 8.4], faces: { west: window(10, 0, 5, 8), east: window(10, 0, 5, 8) } },
  { from: [12.5, 4, 3.4], to: [13.1, 12, 8.4], faces: { west: window(10, 0, 5, 8), east: flip(window(10, 0, 5, 8)) } },
  { from: [4, 12.5, 3.4], to: [12, 13.1, 8.4], faces: { up: window(16, 0, 8, 5), down: window(16, 0, 8, 5) } },
  ...feeler(4.5, 22.5),
  ...feeler(10.5, -22.5),
];

/* -------------------------------------------------------------- shield */

export const SHIELD = sheet([
  // The plate of a keeper with its rings, from outside.
  [0, 0, `
.ffeeeeeeeeed.
ffeeddddddddcb
feedddddddddcb
feeaaaaaaaadcb
eedafeeeedadcb
eedaeddddcadcb
eedaeffedcadcb
eedaeeddccadcb
eedae4dd4cadcb
edcadhcchcadcb
edcaddccbbaccb
edcadcbbabaccb
edcadccccbaccb
edcacbbbbbaccb
edcaaaaaaaaccb
ddccccccccccbb
cccccccccbbbba
.bbbbbbbbbbba.`],
  // Its inside: dry flesh with ribs.
  [14, 0, `
.aaaaaaaaaaaa.
abhhhhhhhhhhba
ahijjhiijjiiha
ahjkjhjkkjjiha
aabbbbbbbbbbaa
ahjkjhjkkjjiha
ahjjihjjjiiiha
ahijihijjihiha
aabbbbbbbbbbaa
ahjkjhjkkjjiha
ahjkjhjkkjjiha
ahijihjjjiiiha
aabbbbbbbbbbaa
ahjjihjjjiiiha
ahijihijjihiha
ahiihhiiihhhha
abhhhhhhhhhhba
.aaaaaaaaaaaa.`],
  // The claw of a burrower for a grip: its side, its end and its top.
  [0, 18, `
edcbaa
dcbahi
ccbajk
cbbajk
cbaahi
baaaaa`],
  [6, 18, `
dc
cb
cb
ba
ba
aa`],
  // A hook at the foot of the plate.
  [9, 18, `
c
d
f`],
]);
const COLS = 7;
const ROWS = 9;
/** The grip is a little below the middle. */
const LIFT = 1;
/** A plate of the shield. Its front shows the part of the picture that lies there. */
const slab = ([x, y, z], [a, b, c], back = false) => {
  const [u, v, w, h] = [x + COLS, ROWS - b, a - x, b - y];
  return {
    from: [x, y + LIFT, z],
    to: [a, b + LIFT, c],
    faces: {
      south: window(u, v, w, h),
      ...(back && { north: window(14 + COLS - a, v, w, h) }),
      up: window(u, v, w, 1),
      down: window(u, v + h - 1, w, 1),
      west: window(u, v, 1, h),
      east: window(u + w - 1, v, 1, h),
    },
  };
};
const hook = (x) => {
  const side = window(9, 18, 1, 3);
  return { from: [x, -12 + LIFT, 1], to: [x + 1, -9 + LIFT, 2], faces: { north: side, south: side, west: side, east: side, down: window(9, 20, 1, 1) } };
};
export const SHIELD_BOXES = [
  slab([-6, -9, 1], [6, 9, 2], true),
  slab([-7, -8, 1], [-6, 8, 2], true),
  slab([6, -8, 1], [7, 8, 2], true),
  slab([-4, -6, 2], [4, 6, 2.8]),
  slab([-2, -3, 2.8], [2, 3, 3.5]),
  hook(-5),
  hook(4),
  {
    from: [-1, -3, -5],
    to: [1, 3, 1],
    faces: { west: window(0, 18, 6, 6), east: flip(window(0, 18, 6, 6)), north: window(6, 18, 2, 6), up: window(6, 18, 2, 6), down: window(6, 18, 2, 6) },
  },
];

/* ------------------------------------------------------------ membrane */

export const MEMBRANE = draw(`
BBAABBBCCBECBAAB
BAAFABBBCCECBBBB
BAFFABBBBDEBBAAB
BBAABBBBDEDBAFAB
CBBBBBDDEDBBAABB
EDDBDDEEDBBBBBCD
CEEEEEDDBBBBBDEE
BCDDDEBBBAABDEDC
BBBBBDEBAFABDEBB
BAABBBEDAABBEDBB
BAFABBDEBBBDEBBA
BBAABBBEDBDEDBBB
BBBBBCBDEDEDBBBB
ABBBCCBBDEEBBAAB
BBAABCBBBDEDAFFA
BAABBBBBBCECBAAB`);
