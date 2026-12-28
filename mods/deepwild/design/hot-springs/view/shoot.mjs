// node view/shoot.mjs <out.png> <width> <height> <json>: a contact sheet of the models, drawn by headless Chrome.
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { readModel } from './model.mjs';

const dist = new URL('../../../../../dist/', import.meta.url);
const text = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
export const picture = (png) => 'data:image/png;base64,' + png.toString('base64');
export const packed = (id, dir) => {
  const m = readModel(id, new URL(dir, dist));
  return { ...m, pictures: m.pictures.map((pair) => pair.map(picture)) };
};
export function page(main, data) {
  const parts = { DATA: JSON.stringify(data), ENGINE: text('engine.js') + (main === 'main.js' ? text('scene.js') : ''), MAIN: text(main) };
  return text('page.html').replace('/*DATA*/null', () => parts.DATA).replace('/*ENGINE*/', () => parts.ENGINE).replace('/*MAIN*/', () => parts.MAIN);
}
/** Opens the page in headless Chrome, waits until it is ready and saves what it shows. */
export async function shoot(file, hash, out, width, height) {
  const profile = mkdtempSync(tmpdir() + '/hot-springs-');
  const flags = ['--headless=new', '--no-sandbox', '--hide-scrollbars', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--remote-debugging-port=0'];
  const browser = spawn(process.env.CHROME ?? 'google-chrome-stable', [...flags, `--user-data-dir=${profile}`, `--window-size=${width},${height}`, 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  try {
    const port = await new Promise((done, fail) => {
      let log = '';
      browser.stderr.on('data', (d) => ((log += d), log.match(/127\.0\.0\.1:(\d+)/) && done(log.match(/127\.0\.0\.1:(\d+)/)[1])));
      setTimeout(() => fail(Error('Chrome did not start: ' + log)), 15000).unref();
    });
    const [tab] = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).filter((t) => t.type === 'page');
    const socket = new WebSocket(tab.webSocketDebuggerUrl);
    await new Promise((done) => (socket.onopen = done));
    let id = 0;
    const waiting = new Map();
    socket.onmessage = ({ data }) => {
      const m = JSON.parse(data);
      if (m.method === 'Runtime.exceptionThrown') console.error(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
      waiting.get(m.id)?.(m.result);
    };
    const send = (method, params = {}) => new Promise((done) => (waiting.set(++id, done), socket.send(JSON.stringify({ id, method, params }))));
    await send('Runtime.enable');
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await send('Page.navigate', { url: pathToFileURL(file) + (hash ? '#' + encodeURIComponent(hash) : '') });
    for (let i = 0; ; i++) {
      await new Promise((done) => setTimeout(done, 200));
      const { result } = await send('Runtime.evaluate', { expression: "document.title === 'ready' || document.body?.dataset.ready ? 'ready' : ''" });
      if (result.value === 'ready') break;
      if (i > 200) throw Error('The page is not ready');
    }
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(out, Buffer.from(data, 'base64'));
    socket.close();
  } finally {
    browser.kill();
    await new Promise((done) => (browser.exitCode === null && browser.signalCode === null ? browser.once('exit', done) : done()));
    rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
}
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [out, width, height, json] = process.argv.slice(2);
  const mobs = [packed('springback', 'hot-springs/')];
  mkdirSync(new URL('hot-springs/', dist), { recursive: true });
  const file = fileURLToPath(new URL('hot-springs/sheet.html', dist));
  writeFileSync(file, page('sheet.js', { mobs }));
  await shoot(file, json, out, +width, +height);
}
