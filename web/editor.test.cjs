// Optional browser smoke test. Run with Node and Playwright installed.
const { chromium } = require('playwright');
const { test } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { readFile } = require('node:fs/promises');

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
  await p.selectOption('#theme', 'winter');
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
  await p.selectOption('#theme', 'winter');
  await p.locator('#file').setInputFiles(await file.path());
  await p.waitForSelector('[data-id=image0] canvas');
  await p.waitForSelector('#movie:visible');
  assert.deepEqual(errors, []);
});
