import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { build } from 'esbuild';
import { fileURLToPath } from 'node:url';
process.chdir(fileURLToPath(new URL('../', import.meta.url)));
const read = (path) => readFileSync(path, 'utf8');
const font = 'node_modules/@fontsource-variable/space-grotesk/';
const fonts = read(font + 'wght.css').replace(
  /url\(\.\/(.*?)\)/g,
  (_, file) => 'url(data:font/woff2;base64,' + readFileSync(font + file, 'base64') + ')',
);
const js = await build({
  entryPoints: ['design/viewer.mjs'],
  bundle: true,
  format: 'iife',
  target: 'es2022',
  write: false,
  minify: true,
  loader: { '.ogg': 'dataurl' },
});
const html = read('design/index.html')
  .replace('/*STYLE*/', () => fonts + read('design/style.css'))
  .replace('/*APP*/', () => js.outputFiles[0].text.replaceAll('</script', '<\\/script'))
  .replace(
    '<!--LICENSES-->',
    () => '<!--\n' + read(font + 'LICENSE') + '\n' + read('node_modules/three/LICENSE') + '\n-->',
  );
mkdirSync('../../dist', { recursive: true });
writeFileSync('../../dist/toysandgadgets.html', html);
console.log('dist/toysandgadgets.html', Buffer.byteLength(html), 'bytes');
