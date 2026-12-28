const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { deflateRawSync } = require('node:zlib');
const { chromium } = require('playwright');

let browser, page;
const prefix = 'assets/minecraft/textures/';
const button = 'gui/sprites/widget/button';
const panorama = (i) => 'gui/title/background/panorama_' + i;

function crc32(data) {
  let sum = 0xffffffff;
  for (const byte of data) {
    sum ^= byte;
    for (let bit = 0; bit < 8; bit++) sum = (sum >>> 1) ^ (sum & 1 ? 0xedb88320 : 0);
  }
  return ~sum >>> 0;
}

// Create synthetic ZIPs with a mix of stored, deflated and streamed entries.
function zip(entries) {
  const local = [],
    central = [];
  let offset = 0;
  entries.forEach(([key, data, overrides = {}], i) => {
    const name = Buffer.from(overrides.name ?? prefix + key + '.png');
    const method = overrides.method ?? (i % 2 ? 8 : 0);
    const deflated = method ? deflateRawSync(data) : data;
    const flags = overrides.flags ?? (i % 3 === 2 ? 8 : 0);
    const sizes = Buffer.alloc(12);
    sizes.writeUInt32LE(overrides.crc ?? crc32(data), 0);
    sizes.writeUInt32LE(deflated.length, 4);
    sizes.writeUInt32LE(overrides.size ?? data.length, 8);
    const header = Buffer.alloc(30);
    header.writeUInt32LE(0x04034b50);
    header.writeUInt16LE(20, 4);
    header.writeUInt16LE(flags, 6);
    header.writeUInt16LE(method, 8);
    if (!(flags & 8)) sizes.copy(header, 14);
    header.writeUInt16LE(name.length, 26);
    const entry = Buffer.alloc(46);
    entry.writeUInt32LE(0x02014b50);
    entry.writeUInt16LE(20, 4);
    header.copy(entry, 6, 4, 30);
    sizes.copy(entry, 16);
    entry.writeUInt32LE(offset, 42);
    central.push(entry, name);
    local.push(header, overrides.localName || name, deflated);
    if (flags & 8) local.push(sizes);
    offset += 30 + name.length + deflated.length + (flags & 8 ? 12 : 0);
  });
  const dir = Buffer.concat(central);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(dir.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...local, dir, end]);
}

async function png(color, width = 16, height = width, patches = []) {
  const base64 = await page.evaluate(
    ({ color, width, height, patches }) => {
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      const ctx = canvas.getContext('2d');
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, width, height);
      for (const [fill, ...box] of patches) {
        ctx.fillStyle = fill;
        ctx.fillRect(...box);
      }
      return canvas.toDataURL('image/png').split(',')[1];
    },
    { color, width, height, patches },
  );
  return Buffer.from(base64, 'base64');
}

async function open(bytes) {
  return page.evaluate(async (data) => {
    const file = new File([Uint8Array.from(atob(data), (c) => c.charCodeAt(0))], 'custom.zip');
    window.pack = await frostPack.open(file);
    return Object.keys(window.pack).sort();
  }, bytes.toString('base64'));
}

before(async () => {
  browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  page = await browser.newPage({ offline: true });
  if (process.env.FROST_EDITOR) await page.goto(pathToFileURL(process.env.FROST_EDITOR).href);
  else await page.addScriptTag({ path: path.join(__dirname, 'pack.js') });
  await page.evaluate(() => {
    window.canvas = document.createElement('canvas');
    window.pixel = (x, y) => Array.from(canvas.getContext('2d').getImageData(x, y, 1, 1).data);
    window.paint = (id, label = '', hover = false, w = 20, h = 20, en = label) => {
      canvas.width = w * 3;
      canvas.height = h * 3;
      return pack.paint(canvas, { id, w, h, en, size: 1, text: '#ffff00' }, label, hover);
    };
  });
});
after(async () => browser?.close());

const red = [255, 0, 0, 255],
  blue = [0, 0, 255, 255],
  lime = [0, 255, 0, 255];

test('Draw uploaded button borders, highlights, logos and icons only where applicable', async () => {
  const icon = await png('lime');
  assert.deepEqual(
    await open(
      zip([
        [button, await png('red', 20, 20, [['blue', 3, 3, 14, 14]])],
        [button + '_highlighted', icon],
        ['gui/sprites/friends/friends', icon],
        ['gui/sprites/icon/language', icon],
        ['gui/sprites/icon/accessibility', icon],
        ['gui/title/minecraft', await png('blue', 256, 64, [['red', 0, 44, 256, 20]])],
        ['gui/title/edition', await png('lime', 128, 16, [['red', 0, 14, 128, 2]])],
        ['elsewhere', Buffer.from('not an image')],
      ]),
    ),
    ['background', 'paint'],
  );
  const result = await page.evaluate(() => {
    const buttons = [];
    for (const id of ['worlds', 'realms', 'options']) {
      buttons.push(paint(id, '', false, 98), pixel(8, 25), pixel(9, 25), pixel(285, 25));
      buttons.push(paint(id, '', true), pixel(30, 30));
    }
    const icons = ['friends', 'language', 'accessibility'].map((id) => [
      paint(id),
      pixel(8, 30),
      pixel(9, 30),
      pixel(53, 30),
      pixel(54, 30),
    ]);
    return {
      buttons,
      icons,
      logos: [
        paint('heading', 'Minecraft', false, 256, 38),
        pixel(100, 113),
        paint('subtitle', 'JAVA EDITION', false, 128, 13),
        pixel(50, 38),
        paint('heading', 'Custom'),
        paint('subtitle', 'Other'),
        paint('heading', 'Custom', false, 256, 38, 'Minecraft'),
        paint('version', 'A'),
        pack.background(canvas, 0),
      ],
    };
  });
  assert.deepEqual(result.buttons, Array(3).fill([true, red, blue, red, true, lime]).flat());
  assert.deepEqual(result.icons, Array(3).fill([true, red, lime, lime, red]));
  assert.deepEqual(result.logos, [true, blue, true, lime, false, false, false, false, false]);
});

test('Uploaded ASCII sheet controls glyph sampling, tint and text-only rendering', async () => {
  const font = await png('transparent', 128, 128, [['white', 8, 32, 2, 4]]);
  await open(zip([['font/ascii', font, { method: 8, flags: 8 }]]));
  const result = await page.evaluate(() => [
    paint('version', 'A'),
    pixel(0, 18),
    pixel(6, 18),
    paint('copyright', 'A'),
    pixel(51, 18),
    paint('splash-main', 'A'),
    pixel(27, 18),
    paint('version', 'Z'),
    paint('worlds', 'A'),
    paint('language'),
  ]);
  const yellow = [255, 255, 0, 255];
  assert.deepEqual(result, [
    true,
    yellow,
    [0, 0, 0, 0],
    true,
    yellow,
    true,
    yellow,
    false,
    false,
    false,
  ]);
});

test('Panorama projects a complete set of cube faces, rotating by time in milliseconds', async () => {
  const colors = ['red', 'lime', 'blue', 'yellow', 'cyan', 'magenta'];
  const faces = await Promise.all(colors.map(async (color, i) => [panorama(i), await png(color)]));
  await open(zip(faces.slice(0, 5)));
  assert.equal(await page.evaluate(() => pack.background(canvas, 0)), false);
  await open(zip(faces));
  const samples = await page.evaluate(() => {
    canvas.width = 1440;
    canvas.height = 810;
    const result = [];
    for (let t = 0; t <= 180000; t += 45000) {
      result.push(pack.background(canvas, t), pixel(720, 405));
      if (!t) result.push(pixel(0, 405), pixel(1439, 405), pixel(720, 809));
    }
    return result;
  });
  const yellow = [255, 255, 0, 255];
  assert.deepEqual(samples, [
    true,
    red,
    yellow,
    lime,
    [255, 0, 255, 255],
    true,
    lime,
    true,
    blue,
    true,
    yellow,
    true,
    red,
  ]);
});

test('Reject unsafe or inconsistent data, oversized entries and non-File input', async () => {
  const data = await png('red');
  const giant = Buffer.from(data);
  giant.writeUInt32BE(100000, 16);
  const entry = [button, data];
  const bad = [
    zip([['../' + button, data]]),
    zip([[button, data, { name: '../' + prefix + button + '.png' }]]),
    zip([[button, data, { localName: Buffer.alloc((prefix + button + '.png').length) }]]),
    zip([entry, entry]),
    zip([[button, Buffer.alloc(100)]]),
    zip([[button, giant]]),
    zip([[button, data, { flags: 1 }]]),
    zip([[button, data, { method: 12 }]]),
    zip([[button, data, { crc: 1 }]]),
    zip([[button, data, { method: 8, size: 33 }]]),
    zip([[button, data, { method: 8, size: 17 * 1024 * 1024 }]]),
    zip([entry]).subarray(0, -2),
  ];
  for (const bytes of bad) await assert.rejects(open(bytes), /resource pack|declared size/);
  await assert.rejects(
    page.evaluate(() => frostPack.open('https://invalid.invalid/')),
    /resource pack/,
  );
});
