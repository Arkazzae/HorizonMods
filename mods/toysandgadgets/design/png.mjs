import { deflateSync, crc32 } from 'node:zlib';

const num = (n) => {
  const out = Buffer.alloc(4);
  out.writeUInt32BE(n);
  return out;
};
function chunk(id, body) {
  const data = Buffer.concat([Buffer.from(id), body]);
  return Buffer.concat([num(body.length), data, num(crc32(data))]);
}
/** A 16x16 PNG. `at(x, y)` gives a colour as rrggbb, or null where it is clear. */
export function png(at) {
  const colours = [...Array(256).keys()].map((i) => at(i % 16, i >> 4));
  const clear = colours.includes(null);
  const scan = [];
  colours.forEach((c, i) => {
    if (i % 16 === 0) scan.push(Buffer.of(0));
    scan.push(Buffer.from(c ? c + (clear ? 'ff' : '') : '00000000', 'hex'));
  });
  return Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'),
    chunk('IHDR', Buffer.concat([num(16), num(16), Buffer.of(8, clear ? 6 : 2, 0, 0, 0)])),
    chunk('IDAT', deflateSync(Buffer.concat(scan))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}
