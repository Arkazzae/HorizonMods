// node view/build.mjs [out.png width height json]: writes dist/brood-warrens/preview.html, and a picture of it when asked.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { shoot } from '../../hot-springs/view/shoot.mjs';
import { PROPS } from '../props.mjs';
import '../larva.mjs';
import '../spitter.mjs';
import '../burrower.mjs';
import '../keeper.mjs';
import '../mother.mjs';
import { dist, mobs, page } from './shoot.mjs';
import { atlas } from './tiles.mjs';

const data = {
  tiles: atlas(),
  props: PROPS,
  mobs: mobs(),
  // Who stands where. `room` keeps eggs out of the way, `rest` is what they go back to.
  cast: [
    { mob: 'brood_mother', at: [42, 12, 40], yaw: -35, clip: 'sleep', rest: 'sleep', room: 9, size: 1.75 },
    { mob: 'brood_keeper', at: [54, 14, 64], yaw: 0, clip: 'shut', rest: 'shut', room: 3, gate: true },
    { mob: 'brood_spitter', at: [60.5, 21, 78.5], yaw: -50, clip: 'idle', rest: 'idle', room: 1.6 },
    { mob: 'brood_larva', at: [54.5, 21, 83.5], yaw: 30, clip: 'idle', rest: 'idle', room: 1.3 },
    { mob: 'brood_larva', at: [57.5, 21, 85.5], yaw: 120, clip: 'walk', rest: 'walk', shift: 0.3, room: 1.3 },
    { mob: 'brood_larva', at: [52.5, 21, 79.5], yaw: -70, clip: 'walk', rest: 'walk', room: 1.3 },
    { mob: 'brood_burrower', at: [31.5, 24, 76.5], yaw: 60, clip: 'lurk', rest: 'lurk', room: 1.6 },
    { mob: 'brood_burrower', at: [88.5, 15, 33.5], yaw: 150, clip: 'idle', rest: 'idle', room: 2 },
    { mob: 'brood_larva', at: [95.5, 15, 45.5], yaw: 15, clip: 'walk', rest: 'walk', room: 1.3 },
    { mob: 'brood_larva', at: [94.5, 15, 42.5], yaw: -10, clip: 'walk', rest: 'walk', shift: 0.25, room: 1.3 },
    { mob: 'brood_spitter', at: [78.5, 14, 75.5], yaw: 150, clip: 'walk', rest: 'walk', room: 1.6 },
  ],
  places: {
    hall: { name: 'Sala matki', eye: [58, 16.5, 50.5], at: [43.5, 9.6, 36.5], fov: 66 },
    lake: { name: 'Jezioro kwasu', eye: [87, 17, 78], at: [85, 13, 55], fov: 66 },
    eggs: { name: 'Komora lęgowa', eye: [68, 23, 86], at: [54, 20, 78], fov: 62 },
    ribs: { name: 'Korytarz', eye: [94.6, 16, 53], at: [95, 15, 43], fov: 74 },
    larder: { name: 'Spiżarnia', eye: [92, 16.5, 38], at: [85, 17, 29], fov: 66 },
  },
  looks: {
    brood_larva: { name: 'Larwa', up: 0.2, far: 2.1, side: 35, high: 1 },
    brood_spitter: { name: 'Pluwacz', up: 0.75, far: 3.6, side: 35, high: 0.9 },
    brood_burrower: { name: 'Ryjec', up: 0.5, far: 3.6, side: 35, high: 1.5 },
    brood_keeper: { name: 'Odźwierny', up: 0.9, far: 4.2, side: 18, high: 0.7 },
    brood_mother: { name: 'Matka', up: 1.3, far: 6.6, side: 58, high: 3 },
  },
  moves: {
    brood_larva: [['idle', 'Węszy'], ['walk', 'Pełza'], ['leap', 'Skacze i gryzie'], ['hatch', 'Wykluwa się'], ['die', 'Ginie']],
    brood_spitter: [['idle', 'Rozgląda się'], ['walk', 'Idzie'], ['spit', 'Pluje kwasem'], ['dodge', 'Odskakuje'], ['die', 'Ginie']],
    brood_burrower: [['lurk', 'Czai się'], ['burst', 'Wyskakuje'], ['idle', 'Rozgląda się'], ['walk', 'Idzie'], ['slash', 'Tnie łopatami'], ['dig', 'Zakopuje się'], ['die', 'Ginie']],
    brood_keeper: [['shut', 'Zatyka tunel'], ['peek', 'Zagląda'], ['walk', 'Idzie'], ['ram', 'Taranuje'], ['die', 'Ginie']],
    brood_mother: [['sleep', 'Śpi'], ['wake', 'Budzi się'], ['idle', 'Czuwa'], ['walk', 'Idzie'], ['reap', 'Tnie kosami'], ['slam', 'Wbija kosy'], ['lay', 'Znosi jajo'], ['die', 'Ginie']],
  },
};
mkdirSync(dist, { recursive: true });
const file = fileURLToPath(new URL('preview.html', dist));
const html = page(['nest.js', 'main.js'], data)
  .replace('<title>Gorące Źródła</title>', '<title>Wylęgarnia</title>')
  .replace(/<meta name="claude:search"[^>]*>\n/, '')
  .replace(/aria-label="[^"]*"/, 'aria-label="Gniazdo robali pod ziemią. Przeciągnij, żeby obrócić widok, użyj kółka lub dwóch palców, żeby zbliżyć."')
  .replace('#a3481d', '#94a31a').replace('#c9622a', '#7d8a16').replace('#56210f', '#3a4309').replace('#4cc6c4', '#e4e95c')
  .replace('</style>', '.slot:empty{display:none}\n</style>');
writeFileSync(file, html);
const [out, width, height, json] = process.argv.slice(2);
if (out) await shoot(file, json ?? '', out, +width, +height);
