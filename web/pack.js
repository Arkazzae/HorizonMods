// Local, preview-only resource packs. The caller supplies a File from the user.
// No images or byte buffers are exposed to the project exporter.
(() => {
  'use strict';
  const gui = 'gui/sprites/';
  const files = {
    heading: 'gui/title/minecraft',
    subtitle: 'gui/title/edition',
    button: gui + 'widget/button',
    active: gui + 'widget/button_highlighted',
    friends: gui + 'friends/friends',
    friendsAlt: gui + 'icon/friends',
    language: gui + 'icon/language',
    accessibility: gui + 'icon/accessibility',
    font: 'font/ascii',
    overlay: 'gui/title/background/panorama_overlay',
  };
  const faces = Array.from({ length: 6 }, (_, i) => 'panorama_' + i);
  for (const face of faces) files[face] = 'gui/title/background/' + face;
  const allowed = new Map(
    Object.entries(files).map(([id, path]) => ['assets/minecraft/textures/' + path + '.png', id]),
  );
  const MiB = 1024 * 1024;
  const ascii = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
  const crcTable = Uint32Array.from({ length: 256 }, (_, value) => {
    for (let bit = 0; bit < 8; bit++) value = (value >>> 1) ^ (value & 1 ? 0xedb88320 : 0);
    return value;
  });

  function check(condition) {
    if (!condition) throw new Error('Unsupported or invalid resource pack');
  }
  async function view(file, start, size) {
    check(start >= 0 && start + size <= file.size);
    return new DataView(await file.slice(start, start + size).arrayBuffer());
  }

  // Read only the ZIP index and selected PNGs. Ignore unrelated entries,
  // including names in legacy encodings, without opening their data.
  async function index(file) {
    check(file instanceof File && file.size >= 22 && file.size <= 512 * MiB);
    const length = Math.min(file.size, 65535 + 22);
    const tail = await view(file, file.size - length, length);
    let end = length - 22;
    while (
      end >= 0 &&
      (tail.getUint32(end, true) !== 0x06054b50 || end + 22 + tail.getUint16(end + 20, true) !== length)
    )
      end--;
    check(end >= 0 && tail.getUint32(end + 4, true) === 0);
    const count = tail.getUint16(end + 10, true);
    const bytes = tail.getUint32(end + 12, true);
    const start = tail.getUint32(end + 16, true);
    check(count < 65535 && tail.getUint16(end + 8, true) === count);
    check(bytes <= 16 * MiB && start + bytes === file.size - length + end);
    const dir = await view(file, start, bytes);
    const entries = new Map();
    let pos = 0,
      total = 0;
    for (let i = 0; i < count; i++) {
      const p = pos;
      check(p + 46 <= bytes && dir.getUint32(p, true) === 0x02014b50);
      const n = dir.getUint16(p + 28, true);
      pos += 46 + n + dir.getUint16(p + 30, true) + dir.getUint16(p + 32, true);
      check(pos <= bytes);
      if (n > 128) continue;
      const nameBytes = new Uint8Array(dir.buffer, p + 46, n);
      if (nameBytes.some((b) => b >= 128)) continue;
      const name = ascii.decode(nameBytes);
      const key = allowed.get(name);
      if (!key) continue;
      const flags = dir.getUint16(p + 8, true);
      const method = dir.getUint16(p + 10, true);
      const crc = dir.getUint32(p + 16, true);
      const packed = dir.getUint32(p + 20, true);
      const size = dir.getUint32(p + 24, true);
      const offset = dir.getUint32(p + 42, true);
      check(!entries.has(key) && dir.getUint16(p + 34, true) === 0);
      check(!(flags & ~0x080e) && (method === 8 || (method === 0 && packed === size)));
      total += size;
      check(size >= 33 && size <= 16 * MiB && packed <= 16 * MiB && total <= 96 * MiB);
      check(offset + 30 + n + packed <= start);
      entries.set(key, { name, flags, method, crc, packed, size, offset, limit: start });
    }
    check(pos === bytes && entries.size);
    return entries;
  }

  async function readPng(file, { name, flags, method, crc, packed, size, offset, limit }) {
    const header = await view(file, offset, 30 + name.length);
    check(header.getUint32(0, true) === 0x04034b50);
    check(header.getUint16(6, true) === flags && header.getUint16(8, true) === method);
    check(header.getUint16(26, true) === name.length);
    check(ascii.decode(new Uint8Array(header.buffer, 30)) === name);
    if (!(flags & 8)) {
      check(header.getUint32(14, true) === crc);
      check(header.getUint32(18, true) === packed && header.getUint32(22, true) === size);
    }
    const start = offset + header.byteLength + header.getUint16(28, true);
    check(start + packed <= limit);
    let stream = file.slice(start, start + packed).stream();
    if (method === 8) stream = stream.pipeThrough(new DecompressionStream('deflate-raw'));
    const reader = stream.getReader();
    const data = new Uint8Array(size);
    let pos = 0,
      sum = 0xffffffff;
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      if (pos + value.length > size) {
        await reader.cancel();
        throw new Error('PNG exceeds declared size');
      }
      data.set(value, pos);
      pos += value.length;
      for (let i = 0; i < value.length; i++) sum = crcTable[(sum ^ value[i]) & 255] ^ (sum >>> 8);
    }
    check(pos === size && ~sum >>> 0 === crc);
    const png = new DataView(data.buffer);
    check(png.getUint32(0) === 0x89504e47 && png.getUint32(4) === 0x0d0a1a0a);
    check(png.getUint32(8) === 13 && png.getUint32(12) === 0x49484452);
    return { data, width: png.getUint32(16), height: png.getUint32(20) };
  }

  function surface(width, height) {
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext('2d');
    context.imageSmoothingEnabled = false;
    return context;
  }

  // Nine-slice at GUI scale 3. Preserve the border on short and wide buttons.
  function button(ctx, sprite, width, height) {
    const b = Math.min(9, width / 2, height / 2);
    const s = Math.min((sprite.height * 3) / 20, sprite.width / 3);
    const sx = [0, s, sprite.width - s, sprite.width];
    const sy = [0, s, sprite.height - s, sprite.height];
    const dx = [0, b, width - b, width];
    const dy = [0, b, height - b, height];
    for (let i = 0; i < 3; i++)
      for (let j = 0; j < 3; j++)
        ctx.drawImage(
          sprite,
          sx[i],
          sy[j],
          sx[i + 1] - sx[i],
          sy[j + 1] - sy[j],
          dx[i],
          dy[j],
          dx[i + 1] - dx[i],
          dy[j + 1] - dy[j],
        );
  }

  // Determine glyph advances from the uploaded 16x16 ASCII sheet itself.
  function bitmapFont(sheet) {
    if (!sheet || sheet.width !== sheet.height || sheet.width % 16) return;
    const cell = sheet.width / 16;
    const ctx = surface(sheet.width, sheet.height);
    ctx.drawImage(sheet, 0, 0);
    const pixels = ctx.getImageData(0, 0, sheet.width, sheet.height).data;
    const glyphs = new Map();
    for (let i = 33; i <= 126; i++) {
      const x = (i % 16) * cell;
      const y = (i >> 4) * cell;
      let right = 0;
      for (let row = y; row < y + cell; row++) {
        for (let col = cell - 1; col >= right; col--)
          if (pixels[(row * sheet.width + x + col) * 4 + 3]) {
            right = col + 1;
            break;
          }
      }
      if (right) glyphs.set(String.fromCharCode(i), { x, y, advance: Math.round((right * 8) / cell) + 1 });
    }
    return { glyphs, sheet, cell };
  }

  function caption(ctx, font, w, label) {
    if (!label) return;
    const { width, height } = ctx.canvas;
    const ink = surface(width, height);
    // Missing glyphs (including translated labels) use the local browser font.
    ink.font = '24px monospace';
    ink.textBaseline = 'top';
    let length = 0;
    const chars = Array.from(label, (char) => {
      const glyph = font?.glyphs.get(char);
      const x = length;
      length += glyph ? glyph.advance * 3 : char === ' ' ? 12 : Math.ceil(ink.measureText(char).width);
      return { x, char, glyph };
    });
    const scale = Math.min(w.size || 1, (width - 3) / Math.max(1, length), height / 27);
    if (scale <= 0) return;
    const left =
      w.id === 'version' ? 0 : w.id === 'copyright' ? width - length * scale : (width - length * scale) / 2;
    ink.save();
    ink.translate(Math.round(left), Math.round((height - 24 * scale) / 2));
    ink.scale(scale, scale);
    for (const { x, char, glyph } of chars) {
      if (glyph) ink.drawImage(font.sheet, glyph.x, glyph.y, font.cell, font.cell, x, 0, 24, 24);
      else if (char !== ' ') ink.fillText(char, x, 0);
    }
    ink.restore();
    ink.globalCompositeOperation = 'source-in';
    ink.fillStyle = '#000000';
    ink.fillRect(0, 0, width, height);
    const shadow = Math.round(3 * scale);
    if (w.id === 'heading' || w.id === 'subtitle') {
      const edge = Math.max(2, Math.round(scale * 1.25));
      for (const x of [-edge, 0, edge]) for (const y of [-edge, 0, edge]) ctx.drawImage(ink.canvas, x, y);
    }
    ctx.globalAlpha = 0.75;
    ctx.drawImage(ink.canvas, shadow, shadow);
    ctx.globalAlpha = 1;
    ink.fillStyle = w.text || '#ffffff';
    ink.fillRect(0, 0, width, height);
    ctx.drawImage(ink.canvas, 0, 0);
  }

  function panorama(images) {
    const side = images.panorama_0?.width;
    if (!side || !faces.every((name) => images[name]?.width === side && images[name].height === side))
      return () => false;
    const size = Math.min(1024, side);
    const scratch = surface(size, size);
    scratch.imageSmoothingEnabled = true;
    const pixels = faces.map((name) => {
      scratch.clearRect(0, 0, size, size);
      scratch.drawImage(images[name], 0, 0, size, size);
      const rgba = scratch.getImageData(0, 0, size, size);
      return new Uint32Array(rgba.data.buffer);
    });
    // Use two samples per GUI axis for detailed cubemaps.
    // Rays face +Z initially, with 85° vertical FOV, pitch 10° and 2°/second yaw.
    const width = size >= 512 ? 960 : 480,
      height = (width * 9) / 16;
    const frame = surface(width, height);
    const rgba = frame.createImageData(width, height);
    const output = new Uint32Array(rgba.data.buffer);
    const step = (Math.tan((42.5 * Math.PI) / 180) * 2) / height;
    const c = Math.cos(Math.PI / 18),
      s = Math.sin(Math.PI / 18);
    const coord = (value) => Math.min(size - 1, (((value + 1) * size) / 2) | 0);
    return (canvas, time = 0) => {
      const yaw = (time * Math.PI) / 90000;
      const cos = Math.cos(yaw),
        sin = Math.sin(yaw);
      let index = 0;
      for (let row = 0; row < height; row++) {
        const d = (row + 0.5 - height / 2) * step;
        const y = d * c + s;
        const z0 = c - d * s;
        for (let col = 0; col < width; col++) {
          const x0 = (col + 0.5 - width / 2) * step;
          const x = x0 * cos + z0 * sin;
          const z = z0 * cos - x0 * sin;
          const ax = Math.abs(x),
            ay = Math.abs(y),
            az = Math.abs(z);
          let face, u, v;
          if (az >= ax && az >= ay) {
            face = z >= 0 ? 0 : 2;
            u = x / z;
            v = y / az;
          } else if (ax >= ay) {
            face = x >= 0 ? 1 : 3;
            u = -z / x;
            v = y / ax;
          } else {
            face = y >= 0 ? 5 : 4;
            u = x / ay;
            v = -z / y;
          }
          output[index++] = pixels[face][coord(v) * size + coord(u)];
        }
      }
      frame.putImageData(rgba, 0, 0);
      const ctx = canvas.getContext('2d');
      ctx.save();
      ctx.imageSmoothingEnabled = true;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.drawImage(frame.canvas, 0, 0, canvas.width, canvas.height);
      if (images.overlay) ctx.drawImage(images.overlay, 0, 0, canvas.width, canvas.height);
      ctx.restore();
      return true;
    };
  }

  async function open(file) {
    const images = Object.create(null);
    const entries = await index(file);
    let remaining = 32 * MiB;
    try {
      for (const [key, entry] of entries) {
        const { data, width, height } = await readPng(file, entry);
        remaining -= width * height;
        check(width && height && width <= 4096 && height <= 4096 && remaining >= 0);
        const bitmap = await createImageBitmap(new Blob([data], { type: 'image/png' }));
        images[key] = bitmap;
        check(bitmap.width === width && bitmap.height === height);
      }
      return renderer(images);
    } catch (error) {
      for (const image of Object.values(images)) image.close();
      throw error;
    }
  }

  async function alpine() {
    if (!globalThis.frostAlpine) throw Error('Run node mods/frostui/design/theme.mjs --web and reload.');
    const images = Object.create(null);
    await Promise.all(
      Object.entries(globalThis.frostAlpine).map(async ([name, base64]) => {
        const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
        images[name] = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
      }),
    );
    return renderer(images, true);
  }

  function renderer(images, original = false) {
    const font = bitmapFont(images.font);
    const background = panorama(images);
    for (const key of faces) images[key]?.close();
    function paint(canvas, w, label, hover, themed = false) {
      const { id } = w;
      const title = id === 'heading' || id === 'subtitle';
      const logo =
        title && (!original || (themed && label === (id === 'heading' ? 'FROST UI' : 'ALPINE EDITION')));
      const icon = !label && ['friends', 'language', 'accessibility'].includes(id);
      const text =
        title || id === 'version' || id === 'copyright' || id.startsWith('splash-') || id.startsWith('text-');
      const sprite = hover && images.active ? images.active : images.button;
      const bitmap = id === 'friends' ? images.friends || images.friendsAlt : images[id];
      if (logo) {
        const expected = original
          ? id === 'heading'
            ? 'FROST UI'
            : 'ALPINE EDITION'
          : id === 'heading'
            ? 'Minecraft'
            : 'JAVA EDITION';
        if (!bitmap || w.en !== expected || label !== expected) return false;
      } else if (icon) {
        if (!bitmap) return false;
      } else if (text) {
        if (!font || !Array.from(label).some((char) => font.glyphs.has(char))) return false;
      } else if (
        !sprite ||
        id.startsWith('image') ||
        (w.color && w.color !== '#808080' && w.color !== '#ff808080')
      )
        return false;

      const { width, height } = canvas;
      const ctx = canvas.getContext('2d');
      ctx.save();
      ctx.clearRect(0, 0, width, height);
      ctx.imageSmoothingEnabled = false;
      if (logo) {
        const ratio = id === 'heading' ? 44 / 64 : 14 / 16;
        const padded = bitmap.width === bitmap.height * (id === 'heading' ? 4 : 8);
        ctx.drawImage(bitmap, 0, 0, bitmap.width, bitmap.height * (padded ? ratio : 1), 0, 0, width, height);
      } else {
        if (text && w.color) {
          ctx.fillStyle = w.color.length === 9 ? '#' + w.color.slice(3) + w.color.slice(1, 3) : w.color;
          ctx.fillRect(0, 0, width, height);
        }
        if (!text && sprite) button(ctx, sprite, width, height);
        if (icon) {
          const size = Math.min(45, width, height);
          const center = (dim) => 3 * (Math.floor(dim / 6) - Math.floor(size / 6));
          ctx.drawImage(bitmap, center(width), center(height), size, size);
        } else caption(ctx, font, w, label);
      }
      ctx.restore();
      return true;
    }
    return { paint, background };
  }

  globalThis.frostPack = { open, alpine, paths: files };
})();
