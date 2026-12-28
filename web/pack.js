// Resource packs, for the preview only. A pack is read in the browser and is
// never part of a project or its export.
//
//   const pack = await FrostUI.packs.open(file);
//   stage.use(pack);
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});
  const MiB = 1024 * 1024;
  const gui = 'gui/sprites/';
  const faces = Array.from({ length: 6 }, (_, i) => 'panorama_' + i);

  // Everything the preview can take from the game or a pack.
  const paths = {
    heading: 'gui/title/minecraft',
    subtitle: 'gui/title/edition',
    button: gui + 'widget/button',
    active: gui + 'widget/button_highlighted',
    friends: gui + 'friends/friends',
    language: gui + 'icon/language',
    accessibility: gui + 'icon/accessibility',
    font: 'font/ascii',
    friendsAlt: gui + 'icon/friends',
    overlay: 'gui/title/background/panorama_overlay',
    accented: 'font/accented',
    european: 'font/nonlatin_european',
    inventory: 'gui/container/inventory',
    hotbar: gui + 'hud/hotbar',
    selection: gui + 'hud/hotbar_selection',
    crosshair: gui + 'hud/crosshair',
    heartBox: gui + 'hud/heart/container',
    heart: gui + 'hud/heart/full',
    foodBox: gui + 'hud/food_empty',
    food: gui + 'hud/food_full',
    xpBox: gui + 'hud/experience_bar_background',
    xp: gui + 'hud/experience_bar_progress',
    bossBox: gui + 'boss_bar/pink_background',
    boss: gui + 'boss_bar/pink_progress',
  };
  for (const face of faces) paths[face] = 'gui/title/background/' + face;
  const wanted = new Map(
    Object.entries(paths).map(([id, path]) => [`assets/minecraft/textures/${path}.png`, id]),
  );
  wanted.set('assets/minecraft/font/include/default.json', 'letters');

  const ascii = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
  const crcTable = Uint32Array.from({ length: 256 }, (_, value) => {
    for (let bit = 0; bit < 8; bit++) value = (value >>> 1) ^ (value & 1 ? 0xedb88320 : 0);
    return value;
  });

  function check(condition) {
    if (!condition) throw new FrostUI.FrostError('bad-pack');
  }

  // ---- Reading a ZIP ------------------------------------------------------------

  // A source is { size, read(start, end) }, so a pack can also be read in parts
  // from a server that supports ranges.
  const local = (file) => ({ size: file.size, read: (start, end) => file.slice(start, end).arrayBuffer() });

  async function view(source, start, end) {
    check(start >= 0 && start <= end && end <= source.size);
    const bytes = await source.read(start, end);
    check(bytes.byteLength === end - start);
    return new DataView(bytes);
  }

  // Read only the index and the files above. Unrelated entries, including names
  // in legacy encodings, are never opened.
  async function index(source) {
    check(source.size >= 22 && source.size <= 512 * MiB);
    const length = Math.min(source.size, 65535 + 22);
    const tail = await view(source, source.size - length, source.size);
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
    check(bytes <= 16 * MiB && start + bytes === source.size - length + end);
    const dir = await view(source, start, start + bytes);
    const entries = new Map();
    const offsets = [start];
    let pos = 0,
      total = 0;
    for (let i = 0; i < count; i++) {
      const p = pos;
      check(p + 46 <= bytes && dir.getUint32(p, true) === 0x02014b50);
      const n = dir.getUint16(p + 28, true);
      pos += 46 + n + dir.getUint16(p + 30, true) + dir.getUint16(p + 32, true);
      check(pos <= bytes);
      const offset = dir.getUint32(p + 42, true);
      offsets.push(offset);
      if (n > 128) continue;
      const nameBytes = new Uint8Array(dir.buffer, p + 46, n);
      if (nameBytes.some((b) => b >= 128)) continue;
      const name = ascii.decode(nameBytes);
      const id = wanted.get(name);
      if (!id) continue;
      const flags = dir.getUint16(p + 8, true);
      const method = dir.getUint16(p + 10, true);
      const crc = dir.getUint32(p + 16, true);
      const packed = dir.getUint32(p + 20, true);
      const size = dir.getUint32(p + 24, true);
      check(!entries.has(id) && dir.getUint16(p + 34, true) === 0);
      check(!(flags & ~0x080e) && (method === 8 || (method === 0 && packed === size)));
      total += size;
      check(size && size <= 16 * MiB && packed <= 16 * MiB && total <= 96 * MiB);
      entries.set(id, { name, flags, method, crc, packed, size, offset });
    }
    check(pos === bytes && entries.size);
    // Anything between an entry and the next one is its own header or padding.
    offsets.sort((a, b) => a - b);
    for (const entry of entries.values()) {
      const next = offsets.find((offset) => offset > entry.offset);
      check(next);
      entry.end = Math.min(next, entry.offset + 30 + entry.name.length + 65535 + entry.packed);
    }
    return entries;
  }

  // `data` holds the entry from its local header to the start of the next one.
  async function unzip(data, { name, flags, method, crc, packed, size }) {
    check(data.length >= 30 + name.length + packed);
    const header = new DataView(data.buffer, data.byteOffset, data.length);
    check(header.getUint32(0, true) === 0x04034b50);
    check(header.getUint16(6, true) === flags && header.getUint16(8, true) === method);
    check(header.getUint16(26, true) === name.length);
    check(ascii.decode(data.subarray(30, 30 + name.length)) === name);
    if (!(flags & 8)) {
      check(header.getUint32(14, true) === crc);
      check(header.getUint32(18, true) === packed && header.getUint32(22, true) === size);
    }
    const start = 30 + name.length + header.getUint16(28, true);
    check(start + packed <= data.length);
    let stream = new Blob([data.subarray(start, start + packed)]).stream();
    if (method === 8) stream = stream.pipeThrough(new DecompressionStream('deflate-raw'));
    const reader = stream.getReader();
    const output = new Uint8Array(size);
    let pos = 0,
      sum = 0xffffffff;
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      if (pos + value.length > size) {
        await reader.cancel();
        check(false);
      }
      output.set(value, pos);
      pos += value.length;
      for (let i = 0; i < value.length; i++) sum = crcTable[(sum ^ value[i]) & 255] ^ (sum >>> 8);
    }
    check(pos === size && ~sum >>> 0 === crc);
    return output;
  }

  /** The wanted files of an archive as { id: bytes }. */
  async function extract(source) {
    const entries = [...(await index(source))].sort(([, a], [, b]) => a.offset - b.offset);
    // Neighbours share a read, which matters when each one is a request.
    const spans = [];
    for (const [id, entry] of entries) {
      const last = spans.at(-1);
      if (last && entry.offset - last.end < MiB) last.end = entry.end;
      else spans.push({ start: entry.offset, end: entry.end, entries: [] });
      spans.at(-1).entries.push([id, entry]);
    }
    const files = {};
    for (const span of spans) {
      const { buffer } = await view(source, span.start, span.end);
      for (const [id, entry] of span.entries)
        files[id] = await unzip(new Uint8Array(buffer, entry.offset - span.start, entry.end - entry.offset), entry);
    }
    return files;
  }

  // ---- Decoding -----------------------------------------------------------------

  function pngSize(data) {
    check(data.length >= 33);
    const png = new DataView(data.buffer, data.byteOffset, data.byteLength);
    check(png.getUint32(0) === 0x89504e47 && png.getUint32(4) === 0x0d0a1a0a);
    check(png.getUint32(8) === 13 && png.getUint32(12) === 0x49484452);
    return [png.getUint32(16), png.getUint32(20)];
  }

  async function decode({ letters, ...files }) {
    const images = {};
    let remaining = 32 * MiB;
    try {
      if (letters) images.letters = lettersOf(letters);
      for (const [id, data] of Object.entries(files)) {
        const [width, height] = pngSize(data);
        remaining -= width * height;
        check(width && height && width <= 4096 && height <= 4096 && remaining >= 0);
        const bitmap = await createImageBitmap(new Blob([data], { type: 'image/png' }));
        images[id] = bitmap;
        check(bitmap.width === width && bitmap.height === height);
      }
      return images;
    } catch (error) {
      for (const image of Object.values(images)) image.close?.();
      throw error;
    }
  }

  // Which letters the sheets hold, from the game's own font description.
  function lettersOf(data) {
    try {
      return JSON.parse(new TextDecoder().decode(data)).providers.filter(
        ({ type, file, chars, ascent }) =>
          type === 'bitmap' && typeof file === 'string' && Number.isFinite(ascent) && Array.isArray(chars),
      );
    } catch {
      throw new FrostUI.FrostError('bad-pack');
    }
  }

  function surface(width, height) {
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext('2d', { willReadFrequently: true });
    context.imageSmoothingEnabled = false;
    return context;
  }

  // Letters are 8 units tall unless the description says otherwise. Their widths
  // come from the pixels, as in the game.
  function bitmapFont(images) {
    const glyphs = new Map();
    const plain = Array.from({ length: 16 }, (_, row) =>
      String.fromCharCode(...Array.from({ length: 16 }, (_, col) => (row > 1 && row < 8 ? row * 16 + col : 0))),
    );
    const providers = images.letters ?? [{ file: 'font/ascii.png', ascent: 7, chars: plain }];
    for (const { file, ascent, height = 8, chars } of providers) {
      const id = wanted.get('assets/minecraft/textures/' + file.replace(/^minecraft:/, ''));
      const sheet = ['font', 'accented', 'european'].includes(id) && images[id];
      if (!sheet) continue;
      const rows = chars.map((row) => Array.from(String(row)));
      const cell = [sheet.width / rows[0]?.length, sheet.height / rows.length];
      if (!cell.every((side) => Number.isInteger(side) && side > 0)) continue;
      const [w, h] = cell;
      const unit = height / h;
      const ctx = surface(sheet.width, sheet.height);
      ctx.drawImage(sheet, 0, 0);
      const { data } = ctx.getImageData(0, 0, sheet.width, sheet.height);
      rows.forEach((row, j) =>
        row.forEach((char, i) => {
          if (char <= ' ' || glyphs.has(char)) return;
          let right = 0;
          for (let y = j * h; y < (j + 1) * h; y++)
            for (let x = w - 1; x >= right; x--)
              if (data[(y * sheet.width + i * w + x) * 4 + 3]) right = x + 1;
          if (!right) return;
          glyphs.set(char, {
            source: [sheet, i * w, j * h, w, h],
            top: 7 - ascent,
            width: w * unit,
            height,
            advance: Math.floor(0.5 + right * unit) + 1,
          });
        }),
      );
    }
    return glyphs;
  }

  // ---- Drawing ------------------------------------------------------------------

  const css = (hex) => (hex.length === 9 ? '#' + hex.slice(3) + hex.slice(1, 3) : hex);
  const grey = (fill) => fill === '#808080' || fill === '#ff808080';

  // Three pixels at each edge stay as they are and the middle repeats.
  function button(ctx, sprite, w, h) {
    const unit = sprite.height / 20;
    const edge = Math.min(3, w / 2, h / 2);
    const cut = (length, native) => {
      const parts = [[0, 0, edge]];
      const inner = native - 6;
      for (let at = edge; at < length - edge; at += inner) parts.push([3, at, Math.min(inner, length - edge - at)]);
      return [...parts, [native - edge, length - edge, edge]];
    };
    for (const [sx, x, dw] of cut(w, sprite.width / unit))
      for (const [sy, y, dh] of cut(h, 20))
        ctx.drawImage(sprite, sx * unit, sy * unit, dw * unit, dh * unit, x, y, dw, dh);
  }

  // The same shapes as paint() in screen.rs, for a button with its own colour.
  function plainButton(ctx, w, h, hover, classic) {
    const depth = Math.min(2, h);
    const fill = (color, ...box) => {
      ctx.fillStyle = color;
      ctx.fillRect(...box);
    };
    fill('#0000004d', 0, h - depth, w, depth);
    if (classic) {
      fill('#ffffff64', 0, 0, w, 1);
      fill('#ffffff48', 0, 0, 1, h - depth);
      fill('#00000064', w - 1, 0, 1, h);
    }
    if (!hover) return;
    fill('#ffffff28', 0, 0, w, h);
    ctx.strokeStyle = '#ffffff99';
    ctx.lineWidth = 1;
    ctx.strokeRect(-0.5, -0.5, w + 1, h + 1);
  }

  let ink;

  // Draw text at a place in GUI units. Letters missing from the sheets come from
  // the browser.
  function write(ctx, glyphs, text, { align = 0.5, x, y, size = 1, fit = Infinity, color, shadow, outline }) {
    const spare = '8px "Frost Pixel", monospace';
    ink ??= surface(1, 1);
    ink.font = spare;
    let length = 0;
    const letters = Array.from(text, (char) => {
      const glyph = glyphs.get(char);
      const at = length;
      length += glyph?.advance ?? (char === ' ' ? 4 : ink.measureText(char).width);
      return [char, glyph, at];
    });
    const scale = Math.min(size, fit / Math.max(1, length));
    if (scale <= 0 || !length) return;
    const density = ctx.getTransform().a;
    const pixels = scale * density;
    // Accents reach above the line and tails below it.
    const above = 4,
      below = 4;
    ink.canvas.width = Math.ceil((length + 1) * pixels);
    ink.canvas.height = Math.ceil((8 + above + below) * pixels);
    ink.scale(pixels, pixels);
    ink.imageSmoothingEnabled = false;
    ink.font = spare;
    for (const [char, glyph, at] of letters) {
      if (glyph) ink.drawImage(...glyph.source, at, above + glyph.top, glyph.width, glyph.height);
      else ink.fillText(char, at, above + 7);
    }
    ink.setTransform(1, 0, 0, 1, 0, 0);
    ink.globalCompositeOperation = 'source-in';
    const left = Math.round((x - length * scale * align) * density) / density;
    const top = Math.round((y - above * scale) * density) / density;
    const stamp = (style, dx = 0, dy = 0) => {
      ink.fillStyle = style;
      ink.fillRect(0, 0, ink.canvas.width, ink.canvas.height);
      ctx.drawImage(ink.canvas, left + dx, top + dy, ink.canvas.width / density, ink.canvas.height / density);
    };
    const rgb = '#' + color.slice(-6);
    ctx.save();
    if (color.length === 9) ctx.globalAlpha *= parseInt(color.slice(1, 3), 16) / 255;
    if (outline) {
      const edge = 0.35 * scale;
      for (const [dx, dy] of [[-edge, 0], [edge, 0], [0, -edge], [0, edge], [0, 2 * edge]]) stamp('#000', dx, dy);
    }
    // The game shades text with a quarter of its colour, one pixel down.
    if (shadow) stamp(`rgb(${[1, 3, 5].map((i) => parseInt(rgb.slice(i, i + 2), 16) >> 2)})`, scale, scale);
    stamp(rgb);
    ctx.restore();
  }

  class Pack {
    #images;
    #glyphs;

    constructor(images) {
      this.#images = images;
      this.#glyphs = bitmapFont(images);
    }

    /** This pack on top of another, as the game stacks them. */
    over(base) {
      return new Pack({ ...base.#images, ...this.#images });
    }

    /** Six square pictures and an optional overlay, or null. */
    get panorama() {
      const images = faces.map((face) => this.#images[face]);
      const side = images[0]?.naturalWidth ?? images[0]?.width;
      const whole = images.every((image) => {
        const width = image?.naturalWidth ?? image?.width;
        return width === side && (image?.naturalHeight ?? image?.height) === side;
      });
      // The game's own archive has 1 × 1 placeholders.
      return side >= 16 && whole ? { faces: images, side, overlay: this.#images.overlay } : null;
    }

    /**
     * Draw a widget. Room around it in the canvas is left for accents and
     * outlines. Returns false when the pack has nothing for this widget.
     */
    paint(canvas, widget, label, { hover = false, style = 'classic', stock = false } = {}) {
      const { id, type, w, h, scale, ink: color, fill } = widget;
      const images = this.#images;
      const classic = style !== 'flat';
      const lettered = Array.from(label).some((char) => this.#glyphs.has(char));
      const logo =
        classic && label === { heading: 'Minecraft', subtitle: 'JAVA EDITION' }[id] && images[id];
      const sprite =
        type === 'button' && classic && grey(fill) && ((hover && images.active) || images.button);
      const icon =
        type === 'button' && !label && (id === 'friends' ? images.friends || images.friendsAlt : images[id]);
      const symbol = ['friends', 'language', 'accessibility'].includes(id) && icon;
      if (!logo && !symbol && !(type === 'button' ? sprite : lettered)) {
        if (type !== 'button' || !lettered || grey(fill)) return false;
      }

      const ctx = canvas.getContext('2d');
      const density = 3;
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.setTransform(density, 0, 0, density, (canvas.width - w * density) / 2, (canvas.height - h * density) / 2);
      ctx.imageSmoothingEnabled = false;
      if (logo) {
        // The picture fills only the top of a texture with power-of-two sides.
        const heading = id === 'heading';
        const padded = logo.width === logo.height * (heading ? 4 : 8);
        const used = padded ? (heading ? 44 / 64 : 14 / 16) : 1;
        ctx.imageSmoothingEnabled = logo.width > w * density;
        ctx.drawImage(logo, 0, 0, logo.width, logo.height * used, 0, 0, w, h);
        return true;
      }
      if (type === 'gauge') {
        if (id === 'chat') this.#chat(ctx, w, h, label.split('\n'));
        else this.#boss(ctx, w, label);
        return true;
      }
      if (sprite) button(ctx, sprite, w, h);
      else {
        ctx.fillStyle = css(fill);
        ctx.fillRect(0, 0, w, h);
        if (type === 'button') plainButton(ctx, w, h, hover, classic);
      }
      if (symbol) {
        // The title menu of Java Edition keeps whole pixels. The mod does not.
        const java = style === 'java';
        const side = java ? Math.min(15, w, h) : Math.min(w, h) * 0.75;
        const place = (length) => (java ? Math.floor(length / 2) - Math.floor(side / 2) : (length - side) / 2);
        ctx.drawImage(symbol, place(w), place(h), side, side);
      } else if (label) {
        const align = id === 'version' ? 0 : id === 'copyright' ? 1 : 0.5;
        let length = 0;
        for (const char of label) length += this.#glyphs.get(char)?.advance ?? 6;
        // The game sizes its own splash by length.
        const size = stock && type === 'splash' ? 180 / (length + 32) : Math.min(scale, h / 9);
        const fit = Math.max(0, w - (type === 'button' ? 6 : 0));
        write(ctx, this.#glyphs, label, {
          align,
          x: w * align,
          y: (h - 8 * Math.min(size, fit / length)) / 2,
          size,
          fit,
          color,
          shadow: classic,
          outline: classic && !stock && (id === 'heading' || id === 'subtitle'),
        });
      }
      return true;
    }

    #chat(ctx, w, h, lines) {
      lines.forEach((line, i) => {
        const y = h - (lines.length - i) * 9;
        ctx.fillStyle = '#00000080';
        ctx.fillRect(0, y, w, 9);
        write(ctx, this.#glyphs, line, { align: 0, x: 4, y: y + 1, fit: w - 8, color: '#ffffff', shadow: true });
      });
    }

    #boss(ctx, w, name) {
      const { bossBox, boss } = this.#images;
      write(ctx, this.#glyphs, name, { x: w / 2, y: 1, color: '#ffffff', shadow: true });
      if (bossBox) ctx.drawImage(bossBox, 0, 10, w, 5);
      if (boss) ctx.drawImage(boss, 0, 0, boss.width * 0.7, boss.height, 0, 10, w * 0.7, 5);
    }

    /** What the game keeps in place on the HUD, on a 480 × 270 canvas. */
    hud(ctx) {
      const { hotbar, selection, crosshair, heartBox, heart, foodBox, food, xpBox, xp } = this.#images;
      if (!hotbar) return false;
      const draw = (image, x, y, w, h) => image && ctx.drawImage(image, x, y, w, h);
      draw(hotbar, 149, 248, 182, 22);
      draw(selection, 148, 247, 24, 23);
      for (let i = 0; i < 10; i++) {
        for (const image of [heartBox, heart]) draw(image, 149 + i * 8, 231, 9, 9);
        for (const image of [foodBox, food]) draw(image, 322 - i * 8, 231, 9, 9);
      }
      draw(xpBox, 149, 241, 182, 5);
      if (xp) ctx.drawImage(xp, 0, 0, (xp.width * 2) / 3, xp.height, 149, 241, 121, 5);
      draw(crosshair, 232, 127, 15, 15);
      return true;
    }

    /** The inventory window, on a 480 × 270 canvas. */
    inventory(ctx) {
      const { inventory } = this.#images;
      if (!inventory) return false;
      const unit = inventory.width / 256;
      ctx.drawImage(inventory, 0, 0, 176 * unit, 166 * unit, 152, 52, 176, 166);
      return true;
    }
  }

  /** Open a resource pack ZIP, or the game's own JAR, chosen by the user. */
  async function open(file) {
    check(file instanceof File);
    return new Pack(await decode(await extract(local(file))));
  }

  FrostUI.packs = { open, extract, decode, Pack, faces, wanted: [...wanted.values()] };
})();
