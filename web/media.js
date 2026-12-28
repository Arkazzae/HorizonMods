// Frost UI media stay on this device. The native reader expects consecutive
// RGBA pixels and signed little-endian PCM without container headers.
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});
  const width = 320,
    height = 180,
    fps = 12,
    framesPerPart = 18;
  const frameSize = width * height * 4,
    maxFrames = 6 * fps;
  const sampleRate = 24000,
    soundLimit = sampleRate * 5 * 2;
  const imageSide = 256,
    imageSize = imageSide * imageSide * 4;
  const layoutLimit = 65536,
    archiveLimit = layoutLimit + maxFrames * frameSize + 2 * soundLimit + 4 * imageSize + 2048;
  const sounds = ['click', 'hover'];
  const images = ['image0', 'image1', 'image2', 'image3'];

  function check(condition, code = 'bad-archive') {
    if (!condition) throw new FrostUI.FrostError(code);
  }

  function waitFor(video, event, start) {
    return new Promise((resolve, reject) => {
      function finish(error) {
        clearTimeout(timer);
        video.removeEventListener(event, complete);
        video.removeEventListener('error', failed);
        if (error) reject(error);
        else resolve();
      }
      const complete = () => finish();
      const failed = () => finish(new FrostUI.FrostError('undecodable'));
      const timer = setTimeout(failed, 15000);
      video.addEventListener(event, complete);
      video.addEventListener('error', failed);
      try {
        start();
      } catch (error) {
        finish(error);
      }
    });
  }

  // Crop equally on both sides so a portrait or panoramic source fills the
  // same 16:9 rectangle in the editor and in the native menu.
  // An image layer uses every source pixel. Its widget controls the aspect ratio.
  function capture(source, w, h, count, progress, layer = false) {
    check(w > 0 && h > 0, 'undecodable');
    const canvas = document.createElement('canvas');
    const outW = (canvas.width = layer ? imageSide : width);
    const outH = (canvas.height = layer ? imageSide : height);
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    ctx.imageSmoothingQuality = 'high';
    const scale = Math.min(w / width, h / height);
    const sw = layer ? w : width * scale,
      sh = layer ? h : height * scale;
    const stride = outW * outH * 4;
    const bytes = new Uint8Array(count * stride);
    return (index) => {
      ctx.clearRect(0, 0, outW, outH);
      ctx.drawImage(source, (w - sw) / 2, (h - sh) / 2, sw, sh, 0, 0, outW, outH);
      bytes.set(ctx.getImageData(0, 0, outW, outH).data, index * stride);
      progress((index + 1) / count);
      return bytes;
    };
  }

  async function visual(file, progress, layer) {
    if (layer || file.type.startsWith('image/') || /\.(png|jpe?g|webp|gif|bmp|avif)$/i.test(file.name)) {
      const bitmap = await createImageBitmap(file);
      try {
        return capture(bitmap, bitmap.width, bitmap.height, 1, progress, layer)(0);
      } finally {
        bitmap.close();
      }
    }
    const video = document.createElement('video');
    const url = URL.createObjectURL(file);
    try {
      video.muted = true;
      video.playsInline = true;
      video.preload = 'auto';
      await waitFor(video, 'loadeddata', () => {
        video.src = url;
      });
      const seek = (time) =>
        waitFor(video, 'seeked', () => {
          video.currentTime = time;
        });
      // Browser-recorded WebM may hide its duration until the first seek past EOF.
      if (video.duration === Infinity) {
        await seek(1e9);
        await seek(0);
      }
      check(Number.isFinite(video.duration) && video.duration > 0, 'undecodable');
      const count = Math.min(maxFrames, Math.ceil(video.duration * fps));
      const read = capture(video, video.videoWidth, video.videoHeight, count, progress);
      const bytes = read(0);
      for (let i = 1; i < count; i++) {
        await seek(i / fps);
        read(i);
      }
      return bytes;
    } finally {
      video.removeAttribute('src');
      video.load();
      URL.revokeObjectURL(url);
    }
  }

  async function sound(file, progress) {
    // decodeAudioData resamples to the offline context's rate without
    // opening an output device. Average the channels before quantisation.
    const context = new OfflineAudioContext(1, 1, sampleRate);
    const input = await file.arrayBuffer();
    progress(0.2);
    const decoded = await context.decodeAudioData(input);
    const length = Math.min(soundLimit / 2, decoded.length);
    check(length && decoded.numberOfChannels, 'undecodable');
    progress(0.8);
    const channels = Array.from({ length: decoded.numberOfChannels }, (_, i) => decoded.getChannelData(i));
    const pcm = new DataView(new ArrayBuffer(length * 2));
    for (let i = 0; i < length; i++) {
      let sum = 0;
      for (const channel of channels) sum += channel[i];
      const value = Math.round((32768 * sum) / channels.length);
      pcm.setInt16(2 * i, Math.min(32767, Math.max(-32768, value)), true);
    }
    progress(1);
    return new Uint8Array(pcm.buffer);
  }

  async function convert(file, kind, progress = () => {}) {
    check(kind === 'video' || sounds.includes(kind) || images.includes(kind), 'undecodable');
    const limit = (sounds.includes(kind) ? 16 : 256) * 1024 * 1024;
    check(file instanceof Blob && file.size > 0 && file.size <= limit, 'too-large');
    progress(0);
    try {
      return await (sounds.includes(kind)
        ? sound(file, progress)
        : visual(file, progress, images.includes(kind)));
    } catch (error) {
      // Decoders throw a different DOMException for every broken format.
      throw error instanceof FrostUI.FrostError ? error : new FrostUI.FrostError('undecodable');
    }
  }

  function validSound(bytes) {
    return (
      bytes instanceof Uint8Array && bytes.length > 0 && bytes.length <= soundLimit && bytes.length % 2 === 0
    );
  }

  let speaker;
  function play(bytes, volume) {
    if (!validSound(bytes) || !Number.isFinite(volume) || volume <= 0) return;
    if (!speaker || speaker.state === 'closed') speaker = new AudioContext();
    if (speaker.state === 'suspended') speaker.resume().catch(() => {});
    const source = speaker.createBufferSource();
    source.buffer = speaker.createBuffer(1, bytes.length / 2, sampleRate);
    const samples = source.buffer.getChannelData(0);
    const pcm = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
    const gain = Math.min(volume, 100) / (100 * 32768);
    for (let i = 0; i < samples.length; i++) samples[i] = pcm.getInt16(i * 2, true) * gain;
    source.connect(speaker.destination);
    source.start();
  }

  const encoder = new TextEncoder();
  const decoder = new TextDecoder('utf-8', { fatal: true });
  const crcTable = Uint32Array.from({ length: 256 }, (_, n) => {
    for (let i = 0; i < 8; i++) n = (n >>> 1) ^ (n & 1 ? 0xedb88320 : 0);
    return n;
  });
  function checksum(bytes) {
    let crc = 0xffffffff;
    for (let i = 0; i < bytes.length; i++) crc = (crc >>> 8) ^ crcTable[(crc ^ bytes[i]) & 255];
    return (crc ^ 0xffffffff) >>> 0;
  }

  // Only ZIP method 0 (store). Dates, flags and offsets are deterministic.
  // Local and central headers share all fields from the extraction version
  // through the name length. The only paths come from the manifest below.
  function archive(entries) {
    let offset = 0,
      size = 0;
    const body = [],
      directory = [];
    for (const [name, bytes] of entries) {
      const path = encoder.encode(name);
      const local = new DataView(new ArrayBuffer(30 + path.length));
      local.setUint32(0, 0x04034b50, true);
      local.setUint16(4, 10, true);
      local.setUint16(12, 33, true); // 1980-01-01
      local.setUint32(14, checksum(bytes), true);
      local.setUint32(18, bytes.length, true);
      local.setUint32(22, bytes.length, true);
      local.setUint16(26, path.length, true);
      new Uint8Array(local.buffer, 30).set(path);
      const central = new DataView(new ArrayBuffer(46 + path.length));
      central.setUint32(0, 0x02014b50, true);
      central.setUint16(4, 20, true);
      new Uint8Array(central.buffer, 6).set(new Uint8Array(local.buffer, 4, 26));
      central.setUint32(42, offset, true);
      new Uint8Array(central.buffer, 46).set(path);
      body.push(new Uint8Array(local.buffer), bytes);
      directory.push(new Uint8Array(central.buffer));
      offset += local.byteLength + bytes.length;
      size += central.byteLength;
    }
    const end = new DataView(new ArrayBuffer(22));
    end.setUint32(0, 0x06054b50, true);
    end.setUint16(8, entries.length, true);
    end.setUint16(10, entries.length, true);
    end.setUint32(12, size, true);
    end.setUint32(16, offset, true);
    return [...body, ...directory, new Uint8Array(end.buffer)];
  }

  // The editor separately validates the widget schema on every import.
  function validate(layout) {
    check(layout && Number.isInteger(layout.video) && layout.video >= 0 && layout.video <= maxFrames);
    check(sounds.every((kind) => typeof layout[kind] === 'boolean'));
    check(Number.isInteger(layout.volume) && layout.volume >= 0 && layout.volume <= 100);
    check(
      layout.images === undefined ||
        (Number.isInteger(layout.images) && layout.images >= 0 && layout.images <= 15),
    );
  }

  function parts(count, visit) {
    for (let i = 0; i < count; i += framesPerPart) {
      const frames = Math.min(count - i, framesPerPart);
      visit('frame' + i / framesPerPart + '.bin', i * frameSize, frames * frameSize);
    }
  }

  function pack(layout, assets = {}) {
    validate(layout);
    const json = encoder.encode(JSON.stringify(layout) + '\n');
    check(json.length <= layoutLimit, 'too-large');
    const entries = [['layout.json', json]];
    if (layout.video) {
      check(assets.video instanceof Uint8Array && assets.video.length === layout.video * frameSize);
      parts(layout.video, (name, start, length) =>
        entries.push([name, assets.video.subarray(start, start + length)]),
      );
    }
    for (const kind of sounds) {
      if (!layout[kind]) continue;
      check(validSound(assets[kind]));
      entries.push([kind + '.pcm', assets[kind]]);
    }
    images.forEach((kind, i) => {
      if (!(layout.images & (1 << i))) return;
      check(assets[kind] instanceof Uint8Array && assets[kind].length === imageSize);
      entries.push([kind + '.bin', assets[kind]]);
    });
    return new Blob(archive(entries), { type: 'application/zip' });
  }

  async function unpack(file) {
    check(file instanceof Blob && file.size >= 22 && file.size <= archiveLimit);
    const input = new Uint8Array(await file.arrayBuffer());
    const view = new DataView(input.buffer);
    const entries = [];
    let offset = 0;
    function read(name, limit) {
      const start = offset + 30 + name.length;
      check(start <= input.length && view.getUint32(offset, true) === 0x04034b50);
      const length = view.getUint32(offset + 18, true);
      check(length > 0 && length <= limit && start + length <= input.length);
      check(encoder.encode(name).every((byte, i) => input[offset + 30 + i] === byte));
      offset = start + length;
      const bytes = input.subarray(start, offset);
      entries.push([name, bytes]);
      return bytes;
    }
    let layout;
    try {
      layout = JSON.parse(decoder.decode(read('layout.json', layoutLimit)));
    } catch {
      check(false);
    }
    validate(layout);
    const assets = {};
    if (layout.video) {
      assets.video = new Uint8Array(layout.video * frameSize);
      parts(layout.video, (name, start, length) => {
        const bytes = read(name, length);
        check(bytes.length === length);
        assets.video.set(bytes, start);
      });
    }
    for (const kind of sounds) {
      if (!layout[kind]) continue;
      const bytes = read(kind + '.pcm', soundLimit);
      check(validSound(bytes));
      assets[kind] = bytes.slice();
    }
    images.forEach((kind, i) => {
      if (!(layout.images & (1 << i))) return;
      const bytes = read(kind + '.bin', imageSize);
      check(bytes.length === imageSize);
      assets[kind] = bytes.slice();
    });
    // Require our exact header and directory format, including both names,
    // offsets, sizes, flags and CRCs. The payload views already alias input.
    offset = 0;
    for (const block of archive(entries)) {
      if (block.buffer !== input.buffer) check(block.every((v, i) => input[offset + i] === v));
      offset += block.length;
    }
    check(offset === input.length);
    return { layout, assets };
  }

  FrostUI.media = { convert, pack, unpack, play, archive, frameSize, imageSide, fps, width, height };
})();
