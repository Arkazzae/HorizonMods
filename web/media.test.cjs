// Run with Playwright and Node. All media originate in the test page.
const { chromium } = require('playwright');
const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
let browser, page;
before(async () => {
  browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  page = await browser.newPage({ offline: true });
  if (process.env.FROST_EDITOR) await page.goto(pathToFileURL(process.env.FROST_EDITOR).href);
  else for (const file of ['api.js', 'media.js']) await page.addScriptTag({ path: path.join(__dirname, file) });
});
after(async () => browser?.close());

test('portrait image becomes one centred 16:9 RGBA frame', async () => {
  const result = await page.evaluate(async () => {
    const canvas = document.createElement('canvas');
    canvas.width = 320;
    canvas.height = 360;
    const c = canvas.getContext('2d');
    c.fillStyle = '#50c7de';
    c.fillRect(0, 90, 320, 180);
    c.clearRect(150, 170, 20, 20);
    const png = await new Promise((resolve) => canvas.toBlob(resolve));
    const progress = [];
    const bytes = await FrostUI.media.convert(png, 'video', (n) => progress.push(n));
    return [
      bytes.length,
      ...bytes.slice(0, 4),
      ...bytes.slice(-4),
      bytes[(320 * 90 + 160) * 4 + 3],
      progress,
    ];
  });
  assert.deepEqual(result, [320 * 180 * 4, 80, 199, 222, 255, 80, 199, 222, 255, 0, [0, 1]]);
});

test('transparent layers preserve the whole image and sparse image-slot assignments', async () => {
  const result = await page.evaluate(async () => {
    const canvas = document.createElement('canvas');
    canvas.width = 512;
    canvas.height = 128;
    const ctx = canvas.getContext('2d');
    ctx.fillStyle = '#13aaba';
    ctx.fillRect(0, 0, 32, 128);
    ctx.fillStyle = '#b133a5';
    ctx.fillRect(480, 0, 32, 128);
    const source = await new Promise((resolve) => canvas.toBlob(resolve));
    const assets = {};
    for (let i = 0; i < 4; i++) {
      const key = 'image' + i;
      assets[key] = await FrostUI.media.convert(source, key);
      assets[key][4] = i;
    }
    const layout = { version: 1, video: 0, volume: 0, hover: false, click: false, images: 10 };
    const read = await FrostUI.media.unpack(FrostUI.media.pack(layout, assets));
    const b = read.assets.image3;
    return [
      Object.keys(read.assets),
      read.assets.image1[4],
      b[4],
      b.length,
      ...b.slice(0, 4),
      b[515],
      ...b.slice(-4),
    ];
  });
  assert.deepEqual(result, [
    ['image1', 'image3'],
    1,
    3,
    256 * 256 * 4,
    19,
    170,
    186,
    255,
    0,
    177,
    51,
    165,
    255,
  ]);
});

test('WebM conversion samples moving pictures and releases object URLs', async () => {
  const result = await page.evaluate(async () => {
    const canvas = document.createElement('canvas');
    canvas.width = 64;
    canvas.height = 36;
    const ctx = canvas.getContext('2d');
    // Chromium can capture the first frame as soon as the track is created.
    ctx.fillStyle = '#ee1122';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    const stream = canvas.captureStream(24);
    const recorder = new MediaRecorder(stream, { mimeType: 'video/webm;codecs=vp8' });
    const chunks = [];
    recorder.ondataavailable = (event) => chunks.push(event.data);
    const stopped = new Promise((resolve) => {
      recorder.onstop = resolve;
    });
    recorder.start();
    for (let i = 0; i < 12; i++) {
      ctx.fillStyle = i < 6 ? '#ee1122' : '#2266fe';
      ctx.fillRect(0, 0, 64, 36);
      await new Promise((resolve) => setTimeout(resolve, 55));
    }
    recorder.stop();
    await stopped;
    stream.getTracks().forEach((t) => t.stop());
    const clip = new File(chunks, 'moving.webm', { type: 'video/webm' });
    const progress = [];
    const original = URL.revokeObjectURL;
    const revoked = [];
    URL.revokeObjectURL = (url) => {
      revoked.push(url);
      original.call(URL, url);
    };
    try {
      const bytes = await FrostUI.media.convert(clip, 'video', (n) => progress.push(n));
      const frames = bytes.length / (320 * 180 * 4);
      const red = bytes[0] > 170 && bytes[2] < 100;
      const blue = bytes.at(-4) < 100 && bytes.at(-2) > 170;
      const consistent = progress.every((v, i) => v === i / frames) && progress.at(-1) === 1;
      return { frames, red, blue, consistent, revoked: revoked.length };
    } finally {
      URL.revokeObjectURL = original;
    }
  });
  assert.ok(result.frames >= 5 && result.frames <= 72, JSON.stringify(result));
  assert.ok(result.red && result.blue && result.consistent, JSON.stringify(result));
  assert.equal(result.revoked, 1);
});

test('local WAV downmix, resampling, five-second trim and signed preview gain', async () => {
  const result = await page.evaluate(async () => {
    const rate = 48000;
    const frames = rate * 6;
    const buffer = new ArrayBuffer(44 + frames * 4);
    const wav = new DataView(buffer);
    const tag = (at, id) => new Uint8Array(buffer, at, 4).set(new TextEncoder().encode(id));
    tag(0, 'RIFF');
    tag(8, 'WAVE');
    tag(12, 'fmt ');
    tag(36, 'data');
    for (const [at, n] of [
      [4, buffer.byteLength - 8],
      [16, 16],
      [24, rate],
      [28, 4 * rate],
      [40, 4 * frames],
    ])
      wav.setUint32(at, n, true);
    for (const [at, n] of [
      [20, 1],
      [22, 2],
      [32, 4],
      [34, 16],
    ])
      wav.setUint16(at, n, true);
    for (let i = 0; i < frames; i++) {
      wav.setInt16(44 + 4 * i, i < rate ? 8192 : -8192, true);
      wav.setInt16(46 + 4 * i, i < rate ? 16384 : -16384, true);
    }
    const progress = [];
    const clip = new File([buffer], 'signal.wav', { type: 'audio/wav' });
    const bytes = await FrostUI.media.convert(clip, 'hover', (n) => progress.push(n));
    const pcm = new DataView(bytes.buffer);
    // Inspect the preview without playing a signal on the developer's device.
    const start = AudioBufferSourceNode.prototype.start;
    const preview = [];
    AudioBufferSourceNode.prototype.start = function () {
      preview.push(this.buffer.sampleRate, this.buffer.getChannelData(0)[60000]);
    };
    try {
      FrostUI.media.play(bytes, 0);
      FrostUI.media.play(bytes, 50);
    } finally {
      AudioBufferSourceNode.prototype.start = start;
    }
    return [bytes.length, pcm.getInt16(2000, true), pcm.getInt16(120000, true), progress, preview];
  });
  assert.equal(result[0], 240000);
  assert.ok(Math.abs(result[1] - 12288) <= 2 && Math.abs(result[2] + 12288) <= 2);
  assert.ok(result[3][0] === 0 && result[3].at(-1) === 1);
  assert.ok(result[4].length === 2 && result[4][0] === 24000 && Math.abs(result[4][1] + 0.1875) < 0.001);
});

test('stored archives round trip UTF-8 layouts, partial parts and maximum sizes', async () => {
  const summary = await page.evaluate(async () => {
    const out = [];
    for (const video of [0, 1, 18, 19, 72]) {
      const layout = { version: 1, label: 'Śnieg', video, volume: 35, click: video > 0, hover: true };
      const assets = { hover: new Uint8Array([5, 6]), click: new Uint8Array(240000) };
      if (video) {
        assets.video = new Uint8Array(320 * 180 * 4 * video);
        for (let i = 0; i < video; i++) assets.video.fill(i + 1, i * 230400, (i + 1) * 230400);
      }
      const zip = FrostUI.media.pack(layout, assets);
      const read = await FrostUI.media.unpack(zip);
      const equal =
        JSON.stringify(read.layout) === JSON.stringify(layout) &&
        read.assets.hover[1] === 6 &&
        (video
          ? read.assets.click.length === 240000 &&
            read.assets.video.every((v, i) => v === 1 + Math.floor(i / 230400))
          : !('video' in read.assets) && !('click' in read.assets));
      out.push([equal, zip.type]);
    }
    return out;
  });
  for (const row of summary) assert.deepEqual(row, [true, 'application/zip']);
});

test('reject invalid resources, corrupt ZIP records, extra files and path changes', async () => {
  const failed = await page.evaluate(async () => {
    const layout = { version: 1, video: 0, click: true, hover: false, volume: 100 };
    const assets = { click: new Uint8Array([15, 16, 17, 18]) };
    const valid = FrostUI.media.pack(layout, assets);
    const invalid = [];
    async function rejects(name, fn) {
      try {
        await fn();
        invalid.push(name);
      } catch {}
    }
    for (const patch of [
      { video: 73 },
      { video: 1 },
      { video: -1 },
      { volume: 101 },
      { click: 1 },
      { hover: true },
      { images: 1 },
      { images: -1 },
      { images: 16 },
      { images: 1.5 },
      { label: 'ó'.repeat(33000) },
    ])
      await rejects('layout ' + Object.keys(patch)[0], () =>
        FrostUI.media.pack({ ...layout, ...patch }, assets),
      );
    await rejects('wrong layer size', () =>
      FrostUI.media.pack({ ...layout, images: 8 }, { ...assets, image3: new Uint8Array(100) }),
    );
    for (const n of [0, 1, 240002])
      await rejects('PCM size ' + n, () => FrostUI.media.pack(layout, { click: new Uint8Array(n) }));
    const bytes = new Uint8Array(await valid.arrayBuffer());
    const first = 41 + new DataView(bytes.buffer).getUint32(18, true);
    for (const [name, position] of [
      ['local signature', 2],
      ['compression', 8],
      ['CRC', 14],
      ['name length', 26],
      ['entry size', 21],
      ['media bytes', first + 39],
      ['central flags', first + 43 + 8],
      ['footer', bytes.length - 1],
    ]) {
      const edited = bytes.slice();
      edited[position] ^= 1;
      await rejects(name, () => FrostUI.media.unpack(new Blob([edited])));
    }
    bytes.set(new TextEncoder().encode('../xx.pcm'), first + 30);
    await rejects('path', () => FrostUI.media.unpack(new Blob([bytes])));
    await rejects('extra data', () => FrostUI.media.unpack(new Blob([valid, valid])));
    await rejects('truncated', () => FrostUI.media.unpack(valid.slice(0, first)));
    await rejects('bad video', () => FrostUI.media.convert(new Blob(['bad file']), 'video'));
    await rejects('empty audio', () => FrostUI.media.convert(new Blob(), 'click'));
    return invalid;
  });
  assert.deepEqual(failed, []);
});
