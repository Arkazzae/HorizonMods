// Optional browser smoke test. Run with Node and Playwright installed.
const { chromium } = require('playwright');
const { test } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { readFile } = require('node:fs/promises');
if (!process.env.FROST_EDITOR) {
  require('node:child_process').execFileSync(process.execPath, [
    path.join(__dirname, '../mods/frostui/design/theme.mjs'),
    '--web',
  ]);
}

test('offline layout, pointer editing, history and JSON round trip', async (t) => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  t.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  page.setDefaultTimeout(10000);
  const errors = [];
  page.on('pageerror', (err) => errors.push(err.message));
  const file = process.env.FROST_EDITOR || path.join(__dirname, 'index.html');
  await page.goto(pathToFileURL(file).href);
  assert.equal(await page.inputValue('#theme'), 'vanilla');
  await page.reload();
  assert.equal(await page.inputValue('#theme'), 'vanilla');
  assert.equal(await page.locator('html').getAttribute('lang'), 'en');
  assert.equal(await page.isChecked('#field-winter'), false);
  assert.equal(await page.inputValue('#field-opacity'), '255');
  const box = await page.locator('[data-id="worlds"]').boundingBox();
  await page.mouse.move(box.x + 15, box.y + 15);
  await page.mouse.down();
  await page.mouse.move(box.x - 110, box.y + 10, { steps: 10 });
  await page.mouse.up();
  const moved = await page.inputValue('#field-x');
  assert.notEqual(moved, '140');
  await page.click('#undo');
  assert.equal(await page.inputValue('#field-x'), '140');
  await page.click('#redo');
  assert.equal(await page.inputValue('#field-x'), moved);
  await page.click('#add');
  await page.click('#new-text');
  await page.fill('#field-en', 'Snow test');
  await page.fill('#field-label', 'Próba śniegu');
  await page.fill('#field-x', '22');
  await page.keyboard.press('Tab');
  await page.click('#export');
  const download = page.waitForEvent('download');
  await page.click('#accept');
  const exported = await download;
  const json = JSON.parse(await readFile(await exported.path(), 'utf8'));
  assert.equal(exported.suggestedFilename(), 'layout.json');
  assert.equal(json.title.at(-1).x, 22);
  await page.click('#reset');
  await page.click('#accept');
  await page.waitForSelector('[data-id^="text-"]', { state: 'detached' });
  await page.locator('#file').setInputFiles(await exported.path());
  await page.waitForSelector('[data-id^="text-"]');
  await page.reload();
  assert.equal(await page.locator('[data-id^="text-"]').textContent(), 'Snow test');
  await page.locator('#file').setInputFiles({
    name: 'invalid.json',
    mimeType: 'application/json',
    buffer: Buffer.from('{"version":99}'),
  });
  await page.waitForSelector('dialog[open]');
  await page.click('#accept');
  assert.equal(await page.locator('[data-id^="text-"]').textContent(), 'Snow test');
  await page.setViewportSize({ width: 375, height: 815 });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 375);
  assert.deepEqual(errors, []);
});

test('Vanilla, translated buttons, splash list, submenu visibility and safe navigation', async (t) => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  t.after(() => browser.close());
  const p = await browser.newPage({ offline: true });
  p.setDefaultTimeout(5000);
  const errors = [];
  p.on('pageerror', (err) => errors.push(err.message));
  await p.goto(pathToFileURL(process.env.FROST_EDITOR || path.join(__dirname, 'index.html')).href);
  const state = () => p.evaluate(() => JSON.parse(localStorage.getItem('frostui/layout/v1')));
  assert.equal((await state()).stock, true);
  for (const [code, expected] of Object.entries({
    pl_pl: 'Tryb jednoosobowy',
    de_de: 'Einzelspieler',
    fr_fr: 'Solo',
    ja_jp: 'シングルプレイ',
    es_es: 'Un jugador',
    en_us: 'Singleplayer',
  })) {
    await p.selectOption('#locale', code);
    assert.equal(await p.textContent('[data-id=worlds]'), expected);
  }
  await p.click('[data-id="splash-main"]');
  await p.uncheck('#field-game_splash');
  await p.fill('#splashLines', 'First\nSecond');
  await p.keyboard.press('Tab');
  const layout = await state();
  assert.equal(layout.stock, false);
  assert.equal(layout.stock_pause, true);
  assert.deepEqual(layout.title.find((w) => w.id === 'splash-main').splashes, ['First', 'Second']);
  await p.click('#screens button:nth-child(2)');
  await p.click('[aria-label="Hide · Mods"]');
  assert.equal(await p.locator('[data-id=mods]').count(), 0);
  await p.click('#screens button:first-child');
  await p.click('#preview');
  await p.click('[data-id=submenu]');
  assert.equal(await p.locator('[data-id=mods]').count(), 0);
  await p.keyboard.press('Escape');
  assert.equal(await p.textContent('#screenName'), 'Title menu');
  assert.equal(await p.locator('#theme option[value=winter]').count(), 0);
  await p.check('#field-winter');
  assert.equal(await p.inputValue('#field-snow'), '135');
  await p.click('#language');
  assert.equal(await p.textContent('#screenName'), 'Menu główne');
  assert.deepEqual(errors, []);
});

test('image layer and background export as one reloadable archive', async (t) => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  t.after(() => browser.close());
  const p = await browser.newPage({ offline: true });
  p.setDefaultTimeout(5000);
  const errors = [];
  p.on('pageerror', (err) => errors.push(err.message));
  await p.goto(pathToFileURL(process.env.FROST_EDITOR || path.join(__dirname, 'index.html')).href);
  async function upload(id) {
    const chooser = p.waitForEvent('filechooser');
    await p.click(id);
    await (await chooser).setFiles(path.join(__dirname, 'range.png'));
    await p.waitForFunction(() => !document.getElementById('loading').open);
  }
  await p.click('#add');
  await upload('#new-image');
  await p.waitForSelector('[data-id=image0] canvas');
  await p.click('#mediaTab');
  await upload('#upload-video');
  await p.waitForSelector('#movie:visible');
  await p.click('#export');
  const dl = p.waitForEvent('download');
  await p.click('#accept');
  const file = await dl;
  assert.equal(file.suggestedFilename(), 'frostui.zip');
  await p.selectOption('#theme', 'alpine');
  await p.locator('#file').setInputFiles(await file.path());
  await p.waitForSelector('[data-id=image0] canvas');
  await p.waitForSelector('#movie:visible');
  assert.deepEqual(errors, []);
});

test('Vanilla layers keep actions and other controls when moved, replaced and restored', async (t) => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  t.after(() => browser.close());
  const p = await browser.newPage({ offline: true });
  p.setDefaultTimeout(5000);
  const errors = [];
  p.on('pageerror', (err) => errors.push(err.message));
  await p.goto(pathToFileURL(process.env.FROST_EDITOR || path.join(__dirname, 'index.html')).href);
  for (const id of ['friends', 'language', 'accessibility', 'realms', 'version', 'copyright']) {
    await p.click('[data-id=' + id + ']');
    assert.equal(await p.locator('#replaceArt').isEnabled(), true);
  }
  await p.click('[data-id=language]');
  await p.fill('#field-x', '400');
  await p.keyboard.press('Tab');
  await p.reload();
  await p.click('[data-id=language]');
  assert.equal(await p.inputValue('#field-x'), '400');
  await p.click('#zoom');
  assert.equal((await p.locator('#frame').boundingBox()).width, 1440);
  await p.click('#zoom');
  const chooser = p.waitForEvent('filechooser');
  await p.click('#replaceArt');
  await (await chooser).setFiles(path.join(__dirname, 'range.png'));
  await p.waitForSelector('#removeArt');
  assert.equal(await p.inputValue('#binding'), 'language');
  assert.equal(await p.locator('[data-id=realms]').count(), 1);
  await p.click('#export');
  const dl = p.waitForEvent('download');
  await p.click('#accept');
  const file = await dl;
  assert.equal(file.suggestedFilename(), 'frostui.zip');
  await p.click('#removeArt');
  assert.equal(await p.locator('#removeArt').count(), 0);
  await p.click('#undo');
  assert.equal(await p.locator('#removeArt').count(), 1);
  await p.click('#redo');
  assert.equal(await p.locator('#removeArt').count(), 0);
  await p.locator('#file').setInputFiles(await file.path());
  await p.waitForSelector('[data-id=language] canvas[width="256"]');
  await p.click('[data-id=language]');
  await p.click('#removeArt');
  const layout = await p.evaluate(() => JSON.parse(localStorage.getItem('frostui/layout/v1')));
  assert.equal(layout.java_title, true);
  assert.equal(layout.stock, false);
  assert.equal(layout.images, 0);
  assert.equal(layout.title.find((w) => w.id === 'language').x, 400);
  assert.deepEqual(errors, []);
});

test(
  'Java title preserves rendered pixels after moving and replacing controls',
  { skip: !process.env.FROST_STUDIO },
  async (t) => {
    const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
    t.after(() => browser.close());
    const p = await browser.newPage({ viewport: { width: 1480, height: 910 } });
    const errors = [];
    p.on('pageerror', (err) => errors.push(err.message));
    p.setDefaultTimeout(15000);
    await p.goto(process.env.FROST_STUDIO);
    await p.waitForFunction(() => document.querySelector('#source').textContent === 'Java 26.3');
    // Compare full opaque button rectangles, independent of the moving panorama.
    await p.evaluate(() => {
      window.signature = (x, y, w = 200) => {
        const bytes = document
          .getElementById('client')
          .getContext('2d')
          .getImageData(x * 3, y * 3, w * 3, 60).data;
        return bytes.reduce((v, n) => Math.imul(v ^ n, 16777619), 2166136261);
      };
    });
    await p.waitForTimeout(500);
    const [solo, multi, icon] = await p.evaluate(() => [
      signature(140, 115),
      signature(140, 139),
      signature(230, 187, 20),
    ]);
    assert.notEqual(solo, multi);
    await p.fill('#field-x', '22');
    await p.keyboard.press('Tab');
    await p.waitForFunction((s) => signature(22, 115) === s, solo);
    assert.equal(await p.evaluate(() => signature(140, 139)), multi);
    const pick = p.waitForEvent('filechooser');
    await p.click('#replaceArt');
    await (await pick).setFiles(path.join(__dirname, 'range.png'));
    await p.waitForFunction((s) => signature(22, 115) !== s, solo);
    assert.equal(await p.evaluate(() => signature(230, 187, 20)), icon);
    await p.click('#removeArt');
    await p.waitForFunction((s) => signature(22, 115) === s, solo);
    await p.click('[data-id=language]');
    await p.fill('#field-x', '390');
    await p.keyboard.press('Tab');
    await p.waitForFunction((s) => signature(390, 187, 20) === s, icon);
    for (const locale of ['pl_pl', 'de_de', 'es_es', 'ja_jp', 'fr_fr', 'en_us']) {
      const old = await p.evaluate(() => signature(22, 115));
      await p.selectOption('#locale', locale);
      await p.waitForFunction((s) => signature(22, 115) !== s, old);
      assert.equal(await p.evaluate(() => signature(390, 187, 20)), icon);
    }
    await p.click('#mediaTab');
    const movie = p.waitForEvent('filechooser');
    await p.click('#upload-video');
    await (await movie).setFiles(path.join(__dirname, 'range.png'));
    await p.waitForSelector('#upload-video[title="Replace background"]');
    await p.waitForTimeout(600);
    assert.equal(await p.evaluate(() => signature(22, 115)), solo);
    await p.click('#reset');
    await p.click('#accept');
    await p.waitForFunction((s) => signature(140, 115) === s, solo);
    assert.deepEqual(errors, []);
  },
);

test('Vanilla and Alpine keep their artwork and independently editable layers offline', async (t) => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  t.after(() => browser.close());
  const p = await browser.newPage({ offline: true });
  p.setDefaultTimeout(7500);
  const errors = [];
  p.on('pageerror', (err) => errors.push(err.message));
  const file = pathToFileURL(process.env.FROST_EDITOR || path.join(__dirname, 'index.html')).href;
  await p.goto(file);
  await p.waitForSelector('#client:visible');
  await p.waitForSelector('[data-id=heading] canvas');
  const signature = (selector) => p.locator(selector).evaluate((node) => node.toDataURL());
  const vanilla = await signature('[data-id=heading] canvas');
  const icon = await signature('[data-id=friends] canvas');
  await p.fill('#field-x', '22');
  await p.keyboard.press('Tab');
  assert.equal(await signature('[data-id=friends] canvas'), icon);
  await p.click('#resetLayer');
  assert.equal(await p.inputValue('#field-x'), '140');
  assert.equal(await p.inputValue('#theme'), 'vanilla');
  await p.selectOption('#theme', 'alpine');
  assert.notEqual(await signature('[data-id=heading] canvas'), vanilla);
  await p.uncheck('#field-panorama');
  assert.equal(await p.locator('#client').isVisible(), false);
  await p.check('#field-panorama');
  await p.waitForSelector('#client:visible');
  const frame = await signature('#client');
  await p.waitForTimeout(300);
  assert.notEqual(await signature('#client'), frame);
  await p.reload();
  await p.waitForSelector('#client:visible');
  assert.equal(await p.inputValue('#theme'), 'alpine');
  await p.selectOption('#theme', 'vanilla');
  assert.equal(await signature('[data-id=heading] canvas'), vanilla);
  await p.goto('about:blank');
  await p.goto(file + '#alpine');
  assert.equal(await p.inputValue('#theme'), 'alpine');
  assert.equal(await p.evaluate(() => JSON.parse(localStorage.getItem('frostui/layout/v1')).alpine), false);
  assert.deepEqual(errors, []);
});
