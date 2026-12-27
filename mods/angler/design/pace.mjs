// Estimate album gates from successful catches. No bait, travel or fighting time.
// Each catch picks a biome uniformly among those accessible in the target dimension.
import { waters, stages, catchTable } from './assets.mjs';
let seed = 31;
function random() {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return seed / 4294967296;
}
for (const [i, step] of stages.entries()) {
  if (!i) continue;
  const d = step.requires.findIndex((n, j) => n > stages[i - 1].requires[j]);
  const pool = waters[d].flatMap((_, j) => (d === 2 && j >= 2 ? [] : [catchTable(d, j)]));
  const target = step.requires[d];
  const trials = Array.from({ length: 20000 }, () => {
    const seen = new Set();
    let n = 0;
    while (seen.size < target) {
      let roll = random() * 100;
      const choices = pool[Math.floor(random() * pool.length)];
      const item = choices.find(([, p]) => (roll -= p) <= 0);
      if (item !== choices.at(-1)) seen.add(item[0]);
      if (++n > 10000) throw Error('Unreachable album milestone');
    }
    return n;
  }).sort((a, b) => a - b);
  console.log(step.name, '· mediana', trials[10000], '· 90. percentyl', trials[18000]);
}
