// Bundle the offline editor with no server, package manager or asset directory.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
const web = new URL('../../../web/', import.meta.url);
const read = (name) => readFileSync(new URL(name, web), 'utf8');
const range = readFileSync(new URL('range.png', web)).toString('base64');
const html = read('index.html')
  .replace(/<link rel="stylesheet" href="([a-z]+\.css)">/g, (_, name) => '<style>' + read(name) + '</style>')
  .replace(
    /<script src="([a-z]+\.js)"><\/script>/g,
    (_, name) =>
      '<script>' + read(name).replaceAll('range.png', 'data:image/png;base64,' + range) + '</script>',
  );
mkdirSync(new URL('../dist/', web), { recursive: true });
writeFileSync(new URL('../dist/frostui-editor.html', web), html);
