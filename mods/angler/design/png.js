// A small uncompressed PNG writer shared by the browser and the offline packer.
function encodeTiles(tiles) {
  return encodePng(tiles.flat(), 16, 16 * tiles.length);
}
function encodePng(colors, width, height) {
  if (colors.length !== width * height) throw Error('PNG dimensions do not match');
  const raw = new Uint8Array((4 * width + 1) * height);
  for (const [i, c] of colors.entries())
    if (c)
      raw.set(
        [parseInt(c.slice(1, 3), 16), parseInt(c.slice(3, 5), 16), parseInt(c.slice(5, 7), 16), 255],
        4 * i + Math.floor(i / width) + 1,
      );
  const word = (n) => [n >>> 24, (n >>> 16) & 255, (n >>> 8) & 255, n & 255];
  function chunk(type, bytes) {
    const payload = [...new TextEncoder().encode(type), ...bytes];
    let crc = -1;
    for (const byte of payload) {
      crc ^= byte;
      for (let i = 0; i < 8; i++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
    return [...word(bytes.length), ...payload, ...word(~crc)];
  }
  const n = raw.length;

  let a = 1,
    b = 0;
  for (const x of raw) {
    a = (a + x) % 65521;
    b = (b + a) % 65521;
  }
  const stream = [120, 1];
  for (let offset = 0; offset < n; offset += 65535) {
    const len = Math.min(n - offset, 65535);
    stream.push(Number(offset + len === n), len & 255, len >> 8, ~len & 255, (~len >> 8) & 255);
    for (const x of raw.subarray(offset, offset + len)) stream.push(x);
  }
  stream.push(...word(b * 65536 + a));
  return new Uint8Array([
    137,
    80,
    78,
    71,
    13,
    10,
    26,
    10,
    ...chunk('IHDR', [...word(width), ...word(height), 8, 6, 0, 0, 0]),
    ...chunk('IDAT', stream),
    ...chunk('IEND', []),
  ]);
}
