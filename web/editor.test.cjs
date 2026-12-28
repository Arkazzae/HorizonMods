// The editor in a browser. Run with Node and Playwright installed.
//   FROST_EDITOR=dist/frostui-editor.html  tests the portable file
//   FROST_STUDIO=http://127.0.0.1:18634/   adds the live Java checks
//   FROST_MINECRAFT=1                      adds a check against Mojang's servers
const { chromium } = require('playwright');
const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { readFile } = require('node:fs/promises');
const { deflateRawSync, crc32 } = require('node:zlib');
const editor = pathToFileURL(process.env.FROST_EDITOR || path.join(__dirname, 'index.html')).href;
const picture = path.join(__dirname, 'range.png');

let browser;
before(async () => (browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined })));
after(() => browser?.close());

// Every page must stay free of script errors.
async function visit(t, options = {}, url = editor) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: 'en-US', offline: true, ...options });
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  t.after(async () => {
    await context.close();
    assert.deepEqual(errors, []);
  });
  if (url) await page.goto(url);
  return page;
}
const layout = (page) => page.evaluate(() => JSON.parse(JSON.stringify(FrostUI.editor.project)));
const draft = (page) => page.evaluate(() => JSON.parse(localStorage.getItem('frostui/layout/v1')));
const piece = (id) => `.piece[data-id="${id}"]`;
async function choose(page, button, file = picture) {
  const chooser = page.waitForEvent('filechooser');
  await page.click(button);
  await (await chooser).setFiles(file);
  await page.waitForFunction(() => !document.getElementById('loading').open);
}
async function download(page) {
  await page.click('#export');
  const event = page.waitForEvent('download');
  await page.click('#notice .primary');
  return event;
}

test('Drag, undo, type, export and import a layout without a network', async (t) => {
  const page = await visit(t);
  assert.equal(await page.textContent('#presetName'), 'Vanilla');
  assert.equal(await page.locator('html').getAttribute('lang'), 'en');

  const box = await page.locator(piece('worlds')).boundingBox();
  await page.mouse.move(box.x + 15, box.y + 15);
  await page.mouse.down();
  await page.mouse.move(box.x - 110, box.y + 10, { steps: 10 });
  await page.mouse.up();
  const moved = await page.inputValue('#box-x');
  assert.notEqual(moved, '140');
  assert.equal(await page.textContent('#presetName'), 'Your layout');
  await page.click('#undo');
  assert.equal(await page.inputValue('#box-x'), '140');
  assert.equal(await page.isDisabled('#undo'), true, 'a drag is one step');
  await page.click('#redo');
  assert.equal(await page.inputValue('#box-x'), moved);

  await page.keyboard.press('1');
  await page.fill('#text-en', 'Snow test');
  await page.fill('#text-pl', 'Próba śniegu');
  await page.fill('#box-x', '22');
  await page.keyboard.press('Tab');
  const file = await download(page);
  assert.equal(file.suggestedFilename(), 'layout.json');
  const { title } = JSON.parse(await readFile(await file.path(), 'utf8'));
  assert.deepEqual([title.at(-1).x, title.at(-1).en, title.at(-1).label], [22, 'Snow test', 'Próba śniegu']);

  await page.click('#startOver');
  await page.waitForSelector('.piece[data-id^="text-"]', { state: 'detached' });
  await page.locator('#file').setInputFiles(await file.path());
  await page.waitForSelector('.piece[data-id^="text-"]');
  await page.reload();
  assert.equal(await page.getAttribute('.piece[data-id^="text-"]', 'aria-label'), 'Snow test');

  await page.locator('#file').setInputFiles({
    name: 'broken.json',
    mimeType: 'application/json',
    buffer: Buffer.from('{"version":99}'),
  });
  await page.waitForSelector('#notice[open]');
  await page.click('#notice .primary');
  assert.equal(await page.getAttribute('.piece[data-id^="text-"]', 'aria-label'), 'Snow test');
});

test('Grips resize, edges attract and Alt lets go', async (t) => {
  const page = await visit(t);
  await page.click(piece('worlds'));
  const unit = (await page.locator('#frame').boundingBox()).width / 480;
  async function pull(selector, dx, dy) {
    const box = await page.locator(selector).boundingBox();
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x + dx * unit, y + dy * unit, { steps: 6 });
    await page.mouse.up();
  }
  const box = () => page.evaluate(() => ['x', 'y', 'w', 'h'].map((key) => +document.getElementById('box-' + key).value));
  await page.keyboard.down('Alt');
  await pull('[data-grip=e]', 31, 0);
  assert.deepEqual(await box(), [140, 115, 231, 20]);
  await pull('[data-grip=nw]', -11, -7);
  assert.deepEqual(await box(), [129, 108, 242, 27]);
  await page.keyboard.up('Alt');
  await page.click('#restore');
  await pull(piece('worlds'), 2, 0);
  assert.deepEqual(await box(), [140, 115, 200, 20], 'the centre attracts');
  await page.keyboard.down('Alt');
  await pull(piece('worlds'), 2, 0);
  await page.keyboard.up('Alt');
  assert.deepEqual(await box(), [142, 115, 200, 20]);
  await page.fill('#box-w', '9999');
  assert.equal(await page.getAttribute('#box-w', 'aria-invalid'), 'true');
  assert.notEqual(await page.textContent('#inspector [role=alert]:not(:empty)'), '');
  await page.keyboard.press('Tab');
  assert.deepEqual(await box(), [142, 115, 200, 20]);
});

test('Captions in six languages, splash lines, layers, test mode and Polish', async (t) => {
  const page = await visit(t);
  for (const [code, expected] of Object.entries({
    pl_pl: 'Tryb jednoosobowy',
    de_de: 'Einzelspieler',
    fr_fr: 'Solo',
    ja_jp: 'シングルプレイ',
    es_es: 'Un jugador',
    en_us: 'Singleplayer',
  })) {
    await page.selectOption('#locale', code);
    assert.equal(await page.getAttribute(piece('worlds'), 'aria-label'), expected);
  }
  await page.click(piece('splash-main'));
  await page.uncheck('#gameSplash');
  await page.fill('#lines', 'First\nSecond');
  await page.keyboard.press('Tab');
  const saved = await draft(page);
  assert.deepEqual([saved.stock, saved.stock_pause], [false, true]);
  assert.deepEqual(saved.title.find((w) => w.id === 'splash-main').splashes, ['First', 'Second']);

  await page.click('[data-screen=submenu]');
  await page.click('#layers li:has-text("Mods") .icon');
  assert.equal(await page.locator(piece('mods')).count(), 0);
  await page.click('[data-screen=title]');
  await page.click('#test');
  assert.equal(await page.isVisible('aside'), false);
  await page.click(piece('worlds'));
  assert.match(await page.textContent('#testNote'), /Singleplayer/);
  await page.click(piece('submenu'));
  assert.equal(await page.textContent('#testNote'), 'Submenu');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  assert.equal(await page.isVisible('aside'), true);

  await page.click('#fixtures li:has-text("Snow") .pick');
  await page.check('#snow');
  assert.equal(await page.inputValue('#flakes'), '135');
  await page.click('#language');
  assert.equal(await page.textContent('#stack h2'), 'Warstwy');
  assert.equal(await page.locator('html').getAttribute('lang'), 'pl');
});

test('Images and a background travel in one archive', async (t) => {
  const page = await visit(t);
  await choose(page, '[data-add=image]');
  await page.waitForSelector('.piece[data-type=image] canvas');
  await page.click('#fixtures li:has-text("Background") .pick');
  await choose(page, '#inspector [value=media] + canvas');
  await page.waitForSelector('.backdrop:visible');
  await page.click(piece('language'));
  await choose(page, '#replaceImage');
  await page.waitForSelector('#removeImage');
  assert.equal(await page.inputValue('#action'), 'language');
  const file = await download(page);
  assert.equal(file.suggestedFilename(), 'frostui.zip');

  await page.click('#removeImage');
  assert.equal(await page.locator('#removeImage').count(), 0);
  await page.click('#undo');
  assert.equal(await page.locator('#removeImage').count(), 1);
  await page.click('#startOver');
  await page.locator('#file').setInputFiles(await file.path());
  await page.waitForSelector('.piece[data-type=image] canvas');
  await page.waitForSelector('.backdrop:visible');
  const { images, video, java_title } = await layout(page);
  assert.deepEqual([images, video, java_title], [3, 1, true]);
});

test('Without a connection the preview stays complete and says why', async (t) => {
  const page = await visit(t);
  await page.waitForFunction(() => /^No connection/.test(document.querySelector('#sourceName').textContent));
  assert.equal(await page.isVisible('.cube'), false);
  assert.match(await page.locator('.sky').evaluate((sky) => sky.style.backgroundImage), /url/);
  assert.equal(await page.textContent(piece('worlds')), 'Singleplayer');
  assert.equal(await page.isDisabled('#startOver'), true);
  await page.click(piece('worlds'));
  await page.fill('#box-x', '22');
  await page.click('#restore');
  assert.equal(await page.inputValue('#box-x'), '140');
  assert.equal(await page.textContent('#presetName'), 'Vanilla');
  await page.keyboard.press('2');
  assert.equal(await page.textContent('#presetName'), 'Your layout');
  await page.click('#startOver');
  assert.equal(await page.textContent('#presetName'), 'Vanilla');
  await page.click('#undo');
  assert.equal(await page.textContent('#presetName'), 'Your layout');
});

test('Phones and small laptops fit without a sideways scrollbar', async (t) => {
  const page = await visit(t);
  for (const [width, height] of [[375, 812], [812, 375], [1280, 586], [1000, 700]]) {
    await page.setViewportSize({ width, height });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
    const frame = await page.locator('#frame').boundingBox();
    assert.ok(frame.width >= 280 && frame.x >= 0 && frame.x + frame.width <= width, `${width}: ${frame.width}`);
  }
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.click('#zoom');
  assert.equal((await page.locator('#frame').boundingBox()).width, 1440);
});

// ---- Minecraft's own look -------------------------------------------------------

// The same layout as the game's archive: a ZIP at the end of a file of its size.
async function archive(page) {
  const png = async (color, width, height) => {
    const url = await page.evaluate(
      ([color, width, height]) => {
        const canvas = Object.assign(document.createElement('canvas'), { width, height });
        const ctx = canvas.getContext('2d');
        ctx.fillStyle = color;
        ctx.fillRect(0, 0, width, height);
        return canvas.toDataURL();
      },
      [color, width, height],
    );
    return Buffer.from(url.split(',')[1], 'base64');
  };
  const size = 41483720;
  const files = [
    ['gui/sprites/hud/hotbar', await png('#102030', 182, 22)],
    ['gui/sprites/widget/button', await png('#12ab34', 200, 20)],
    ['gui/title/background/panorama_0', await png('red', 1, 1)],
    ['gui/title/minecraft', await png('#ab1234', 1024, 256)],
  ];
  const local = [],
    central = [];
  let at = 0;
  for (const [id, data] of files) {
    const name = Buffer.from(`assets/minecraft/textures/${id}.png`);
    const packed = deflateRawSync(data);
    const header = Buffer.alloc(30);
    header.writeUInt32LE(0x04034b50, 0);
    header.writeUInt16LE(8, 8);
    header.writeUInt32LE(crc32(data), 14);
    header.writeUInt32LE(packed.length, 18);
    header.writeUInt32LE(data.length, 22);
    header.writeUInt16LE(name.length, 26);
    const entry = Buffer.alloc(46);
    entry.writeUInt32LE(0x02014b50, 0);
    header.copy(entry, 6, 4, 30);
    local.push(header, name, packed);
    central.push([entry, name, at]);
    at += 30 + name.length + packed.length;
  }
  const body = Buffer.concat(local);
  const length = central.reduce((sum, [entry, name]) => sum + entry.length + name.length, 0);
  const base = size - body.length - length - 22;
  for (const [entry, , offset] of central) entry.writeUInt32LE(base + offset, 42);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(files.length, 8);
  end.writeUInt16LE(files.length, 10);
  end.writeUInt32LE(length, 12);
  end.writeUInt32LE(size - 22 - length, 16);
  const data = Buffer.concat([body, ...central.flatMap(([entry, name]) => [entry, name]), end]);
  return { read: (from, to) => Buffer.concat([Buffer.alloc(Math.max(0, base - from)), data.subarray(Math.max(0, from - base), to + 1 - base)]), wall: await png('blue', 64, 64) };
}

test('A new project starts with the textures of the game and keeps them for later', async (t) => {
  const page = await visit(t, { offline: false }, null);
  const { read, wall } = await archive(page);
  const asked = [];
  let whole = 1;
  await page.route('https://piston-data.mojang.com/**', (route) => {
    const range = route.request().headers().range;
    asked.push(range);
    const [from, to] = range.match(/\d+/g).map(Number);
    const headers = { 'access-control-allow-origin': '*' };
    // The real server sometimes ignores the range.
    if (whole-- > 0) return route.fulfill({ status: 200, headers, body: 'whole file' });
    return route.fulfill({ status: 206, headers, body: read(from, to) });
  });
  await page.route('https://resources.download.minecraft.net/**', (route) =>
    route.fulfill({ status: 200, contentType: 'application/octet-stream', body: wall }),
  );
  await page.goto(editor);
  const named = () => page.waitForFunction(() => /^Minecraft 26\.3/.test(document.querySelector('#sourceName').textContent));
  await named();
  assert.equal(await page.textContent('#presetName'), 'Vanilla');
  const pixel = (selector, x, y) =>
    page.locator(selector).evaluate((canvas, [x, y]) => [...canvas.getContext('2d').getImageData(x, y, 1, 1).data], [x, y]);
  assert.deepEqual(await pixel(piece('worlds') + ' canvas', 60, 40), [0x12, 0xab, 0x34, 255]);
  assert.deepEqual(await pixel(piece('heading') + ' canvas', 300, 60), [0xab, 0x12, 0x34, 255]);
  assert.equal(await page.locator('.cube canvas').first().evaluate((canvas) => canvas.width), 64);
  assert.ok(asked.length <= 5, asked.join());

  await page.click('[data-screen=hud]');
  assert.deepEqual(await pixel('.guide', 480 * 1.5, 260 * 3), [0x10, 0x20, 0x30, 255]);
  assert.equal(await page.isVisible('.cube'), true);

  const before = asked.length;
  await page.reload();
  await named();
  assert.equal(asked.length, before, 'the second visit asks for nothing');
  assert.deepEqual(await pixel(piece('worlds') + ' canvas', 60, 40), [0x12, 0xab, 0x34, 255]);
  // Only a project with media is a ZIP, so none of this leaves with it.
  assert.equal((await download(page)).suggestedFilename(), 'layout.json');
});

test('Mojang still serves the pinned files', { skip: !process.env.FROST_MINECRAFT }, async (t) => {
  const page = await visit(t, { offline: false });
  await page.waitForFunction(() => FrostUI.editor.stage.source === 'minecraft', null, { timeout: 40000 });
  const side = await page.locator('.cube canvas').first().evaluate((canvas) => canvas.width);
  assert.equal(side, 1024);
});

// ---- Studio ---------------------------------------------------------------------

test('Java keeps its pixels while controls move and change', { skip: !process.env.FROST_STUDIO }, async (t) => {
  const page = await visit(t, { offline: false, viewport: { width: 1900, height: 1200 } }, process.env.FROST_STUDIO);
  page.setDefaultTimeout(20000);
  await page.waitForFunction(() => /^Drawn by Java 26\.3/.test(document.querySelector('#sourceName').textContent), null, {
    timeout: 90000,
  });
  // Whole buttons are opaque, so the panorama behind them does not matter.
  await page.evaluate(() => {
    window.signature = (x, y, w = 200) =>
      document
        .querySelector('.backdrop')
        .getContext('2d')
        .getImageData(x * 3, y * 3, w * 3, 60)
        .data.reduce((sum, byte) => Math.imul(sum ^ byte, 16777619), 2166136261);
  });
  const signature = (...box) => page.evaluate((box) => window.signature(...box), box);
  const settles = (box, value, same = true) =>
    page.waitForFunction(([box, value, same]) => (window.signature(...box) === value) === same, [box, value, same]);
  await page.waitForTimeout(1500);
  const solo = await signature(140, 115);
  const multi = await signature(140, 139);
  const icon = await signature(230, 187, 20);
  assert.notEqual(solo, multi);

  await page.click(piece('worlds'));
  await page.mouse.move(5, 5);
  await page.fill('#box-x', '22');
  await page.keyboard.press('Tab');
  await settles([22, 115], solo);
  assert.equal(await signature(140, 139), multi);
  await choose(page, '#replaceImage');
  await settles([22, 115], solo, false);
  assert.equal(await signature(230, 187, 20), icon);
  await page.click('#removeImage');
  await settles([22, 115], solo);

  for (const locale of ['pl_pl', 'de_de', 'es_es', 'ja_jp', 'fr_fr', 'en_us']) {
    const old = await signature(22, 115);
    await page.selectOption('#locale', locale);
    await settles([22, 115], old, false);
    assert.equal(await signature(230, 187, 20), icon);
  }
  await page.click('#fixtures li:has-text("Background") .pick');
  await choose(page, '#inspector [value=media] + canvas');
  await page.waitForTimeout(1500);
  assert.equal(await signature(22, 115), solo);
  await page.click('#startOver');
  await settles([140, 115], solo);
});
