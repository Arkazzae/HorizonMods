// The smallest PNG encoder that does the job: 8-bit RGBA, no filters. Node already has zlib.
import { crc32, deflateSync, inflateSync } from 'node:zlib';

function chunk(type, data) {
  const out = Buffer.alloc(data.length + 12);
  out.writeUInt32BE(data.length, 0);
  out.write(type, 4, 'latin1');
  data.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
  return out;
}

export function encodePng(width, height, rgba) {
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) Buffer.from(rgba.buffer, rgba.byteOffset + y * width * 4, width * 4).copy(raw, y * (width * 4 + 1) + 1);
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

export const rgb = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));

/** Frames of 256 colours ('#rrggbb' or null) stacked from top to bottom, the way animated textures are stored. */
export function texturePng(frames) {
  const px = new Uint8Array(16 * 16 * 4 * frames.length);
  frames.forEach((colours, f) => colours.forEach((c, i) => { if (c) px.set([...rgb(c), 255], (f * 256 + i) * 4); }));
  return encodePng(16, 16 * frames.length, px);
}

/** Reads an 8-bit RGBA picture: { width, height, at(x, y) }, where `at` gives '#rrggbb' or null. Art has no half transparent pixels. */
export function decodePng(file, name = 'picture') {
  if (file.toString('latin1', 1, 4) !== 'PNG') throw new Error(`${name} is not a PNG`);
  const width = file.readUInt32BE(16), height = file.readUInt32BE(20), data = [];
  if (file[24] !== 8 || file[25] !== 6 || file[28]) throw new Error(`${name}: save it as 8-bit RGBA without interlacing`);
  for (let at = 8; at < file.length;) {
    const length = file.readUInt32BE(at);
    if (file.toString('latin1', at + 4, at + 8) === 'IDAT') data.push(file.subarray(at + 8, at + 8 + length));
    at += length + 12;
  }
  const raw = inflateSync(Buffer.concat(data)), row = width * 4, px = new Uint8Array(row * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (row + 1)];
    for (let i = 0; i < row; i++) {
      const left = i < 4 ? 0 : px[y * row + i - 4], up = y ? px[(y - 1) * row + i] : 0, corner = y && i >= 4 ? px[(y - 1) * row + i - 4] : 0, p = left + up - corner;
      const [a, b, c] = [left, up, corner].map(v => Math.abs(p - v)), paeth = a <= b && a <= c ? left : b <= c ? up : corner;
      px[y * row + i] = raw[y * (row + 1) + 1 + i] + [0, left, up, (left + up) >> 1, paeth][filter];
    }
  }
  const at = (x, y) => {
    const i = (y * width + x) * 4;
    if (px[i + 3] !== 0 && px[i + 3] !== 255) throw new Error(`${name}: pixel ${x},${y} is half transparent`);
    return px[i + 3] ? `#${[px[i], px[i + 1], px[i + 2]].map(v => v.toString(16).padStart(2, '0')).join('')}` : null;
  };
  return { width, height, at };
}
