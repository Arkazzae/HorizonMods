// The same hand-authored pixel landscape is used in the title and the editor.
import { encodePng } from '../../furnitureanddecor/design/lib/png.mjs';
import { writeFileSync } from 'node:fs';
const W = 480,
  H = 270,
  image = new Uint8ClampedArray(W * H * 4);
let seed = 90210;
function rnd() {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return seed / 4294967296;
}
const rgb = (c) => [c >> 16, (c >> 8) & 255, c & 255];
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * Math.max(0, Math.min(1, t)));
function dot(x, y, c, a = 1) {
  x = Math.floor(x);
  y = Math.floor(y);
  if (x < 0 || y < 0 || x >= W || y >= H) return;
  const i = 4 * (y * W + x);
  if (typeof c === 'number') c = rgb(c);
  for (let j = 0; j < 3; j++) image[i + j] += (c[j] - image[i + j]) * a;
  image[i + 3] = 255;
}
function rect(x, y, w, h, c, a) {
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) dot(x + i, y + j, c, a);
}
const stops = [0x0b1638, 0x243766, 0x596598, 0xc38ea2, 0xfbc198, 0xffca94].map(rgb);
for (let x = 0; x < W; x++)
  for (let y = 0; y < 180; y++) {
    const t = (y + rnd() * 2) / 36,
      i = Math.min(4, Math.floor(t));
    let c = mix(stops[i], stops[i + 1], t - i);
    const a = 65 + Math.cos(x / 44) * 16 + Math.sin(x / 22) * 8 - x * 0.06;
    const glow = Math.exp(-Math.abs(y - a) / 14) * (0.65 + 0.25 * Math.sin(x / 53) + rnd() * 0.1);
    c = mix(c, [71, 227, 202], glow * (y > a ? 0.18 : 0.47));
    c = mix(c, [255, 211, 149], Math.exp(-Math.hypot(x - 371, (y - 98) * 1.5) / 39) * 0.59);
    dot(x, y, c);
  }
for (let n = 0; n < 265; n++) {
  const x = rnd() * W,
    y = rnd() * 104;
  dot(x, y, 0xd4edff, rnd() * 0.8);
  if (n % 31 === 0) {
    rect(x - 1, y, 3, 1, 0xffffff, 0.48);
    rect(x, y - 2, 1, 5, 0xffffff, 0.35);
  }
}
for (let x = -15; x <= 15; x++)
  for (let y = -15; y <= 15; y++) {
    if (Math.hypot(x, y) < 14.6) dot(381 + x, 78 + y, 0xffe6bc);
  }
for (let n = 0; n < 90; n++) {
  const x = rnd() * W,
    y = 84 + rnd() * 45;
  rect(x, y, rnd() * 46, 1 + rnd() * 2, 0xffd0b1, 0.16);
}
function range(points, base, shade, snow, light) {
  let k = 1,
    texture = 0;
  for (let x = 0; x < W; x++) {
    if (x > points[k][0]) k++;
    const [xa, ya] = points[k - 1],
      [xb, yb] = points[k];
    texture = texture * 0.76 + (rnd() - 0.5) * 3;
    const top = Math.round(ya + ((yb - ya) * (x - xa)) / (xb - xa) + texture);
    for (let y = top; y < 181; y++) {
      const depth = y - top;
      const ridge =
        Math.sin((x + y * 0.6) / 7) +
        Math.sin((x - y * 0.9) / 3) * 0.65 +
        Math.sin(x * 0.31) * 0.22 +
        rnd() * 0.35;
      const bright = yb > ya ? ridge > -0.7 : ridge > 1.3;
      const cap = depth < (bright ? 11 : 4) + ridge * 7 + rnd() * 2 && y < 145;
      dot(x, y, cap ? (bright ? light : snow) : bright ? shade : base);
    }
  }
}
range(
  [
    [0, 109],
    [19, 128],
    [76, 89],
    [110, 114],
    [139, 99],
    [183, 128],
    [228, 110],
    [272, 125],
    [311, 97],
    [346, 117],
    [362, 110],
    [405, 129],
    [440, 96],
    [480, 119],
  ],
  0x625e88,
  0x9181a1,
  0xbbafc8,
  0xffdbbc,
);
range(
  [
    [0, 98],
    [25, 116],
    [69, 69],
    [124, 127],
    [148, 112],
    [205, 161],
    [271, 137],
    [290, 142],
    [327, 112],
    [349, 139],
    [394, 116],
    [426, 132],
    [480, 82],
  ],
  0x303f68,
  0x56628d,
  0x8597bd,
  0xead0cd,
);
function tree(x, b, h, c, snow) {
  rect(x - 1, b - h, 2, h, c);
  for (let t = 2; t < h * 0.96; t++) {
    const half = Math.floor(0.195 * t * (0.5 + (0.5 * (t % (h * 0.19))) / (h * 0.19)) + rnd() * 1.5);
    rect(x - half, b - h + t, half * 2 + 1, 1, c);
    if (snow && t % (h * 0.19) > h * 0.15) rect(x + half * 0.3, b - h + t, half * 0.7, 1, snow, 0.52);
  }
}
for (let layer = 0; layer < 3; layer++) {
  for (let x = 0; x < W; x++) {
    const y = 147 + layer * 11 + Math.sin(x / 31 + layer) * 7 - Math.abs(230 - x) * 0.094;
    const c = [0x414f78, 0x303f67, 0x202e52][layer];
    if (rnd() < 0.42) tree(x, y + 3, 4 + rnd() * 11, c);
    rect(x, y, 1, 181 - y, c);
  }
}
for (let y = 175; y < H; y++)
  for (let x = 0; x < W; x++) {
    const src = 4 * ((349 - y) * W + Math.min(W - 1, Math.max(0, x + Math.floor(rnd() * 5 - 2))));
    dot(x, y, mix([...image.slice(src, src + 3)], [66, 108, 151], 0.42));
    if (Math.abs(x - 381) < rnd() * (y - 139) * 0.32) dot(x, y, 0xffbd99, rnd() * 0.5);
  }
for (let i = 0; i < 530; i++) rect(rnd() * W, 176 + rnd() * 88, rnd() * 18, 1, 0xc5deed, rnd() * 0.22);
for (let x = 0; x < W; x++) {
  const y = 230 + Math.sin(x / 42) * 8 - Math.max(0, Math.abs(228 - x) - 90) * 0.26;
  for (let j = y; j < H; j++) dot(x, j, j - y < 3 ? 0xcbd6ed : j - y < 10 ? 0x9caed4 : 0x677eac);
}
for (let i = 0; i < 52; i++) {
  const x = rnd() > 0.5 ? rnd() * 108 : W - rnd() * 76;
  tree(x, 216 + rnd() * 28, 30 + rnd() * 58, 0x182849, 0x7291ba);
}
function lodge(x, y) {
  rect(x, y, 43, 23, 0x422f42);
  rect(x + 32, y - 17, 5, 16, 0x2d2338);
  for (let row = 0; row < 20; row++) {
    const w = 2 + row * 1.35;
    rect(x + 19 - w, y - 17 + row, w * 2, 2, 0x182337);
    rect(x + 19 - w, y - 18 + row, w * 0.7 + 3, 3, 0x9aaacf);
    rect(x + 19 + w - 3, y - 17 + row, 5, 3, 0xf2dad9);
  }
  for (const off of [4, 27]) {
    rect(x + off, y + 6, 10, 9, 0x8c4d39);
    for (const dx of [1, 5]) for (const dy of [1, 5]) rect(x + off + dx, y + 6 + dy, 3, 3, 0xffcc79);
    for (let i = -16; i < 16; i++)
      for (let j = -16; j < 16; j++)
        dot(x + off + 4 + i, y + 11 + j, 0xff9d47, Math.max(0, 0.35 - Math.hypot(i, j) * 0.022));
  }
  rect(x + 16, y + 8, 7, 15, 0x181b34);
  rect(x - 4, y + 21, 51, 3, 0xdfd7ea);
  for (let i = 0; i < 24; i++)
    rect(x + 32 + Math.sin(i * 0.32) * 3 + i * 0.3, y - 19 - i, 4 + i * 0.3, 1, 0xffd8be, 0.23 - i * 0.008);
}
lodge(83, 190);
for (let x = 0; x < W; x++) {
  const y = 254 + Math.sin(x / 31) * 9 - Math.max(0, Math.abs(228 - x) - 130) * 0.35;
  rect(x, y, 1, H - y, y < 259 ? 0x2c406a : 0x526999);
}
for (const [x, b, h] of [
  [-2, 265, 154],
  [37, 269, 111],
  [64, 251, 71],
  [421, 254, 64],
  [446, 265, 118],
  [479, 271, 173],
])
  tree(x, b, h, 0x0f1b34, 0x435c87);
writeFileSync(new URL('../../../web/range.png', import.meta.url), encodePng(W, H, image));
