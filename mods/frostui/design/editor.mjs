// Bundle the offline editor with no server, package manager or asset directory.
import './theme.mjs';
import { readFileSync, writeFileSync } from 'node:fs';
const web = new URL('../../../web/', import.meta.url);
const read = (name) => readFileSync(new URL(name, web), 'utf8');
const range = readFileSync(new URL('range.png', web)).toString('base64');
const html = read('index.html')
  .replace('<link rel="stylesheet" href="style.css">', () => '<style>' + read('style.css') + '</style>')
  .replace(
    /<script src="([a-z]+\.js)"><\/script>/g,
    (_, name) =>
      '<script>' + read(name).replaceAll('range.png', 'data:image/png;base64,' + range) + '</script>',
  );
writeFileSync(new URL('../dist/frostui-editor.html', web), html);
