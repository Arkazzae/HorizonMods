// The same pixels define the held sections and the inventory silhouettes.
const palette = {
  c:'#eca25b', C:'#874422', r:'#b35430', R:'#65312d',
  w:'#fff8cb', W:'#bdaf91', b:'#6092be', B:'#304970',
  g:'#40b799', G:'#12545a', a:'#9bf9f5',
};

const drawings = {
  shark_tooth: `
..ccc
.ccrrcccc
crrrrrrrcc
rRrWWWrRrrc
.RWwwwwWRRr
..WwwwwwWRR
...WwwwwWW
...WwwwWW
....WwwW
....WwwW
.....WwW
.....Ww
.....W`,
  diver_pickaxe: `
..wwww
....Wawww
.....gaagw..c
......ggaggcr
.......GgggGg
.......crGgag
......crr.gaaw
.....crr...gaw
....crr....gaw
...crr.....gwW
..crr.......ww
.crr.........w
crr
rr`,
  glowing_lure: `
.....ccc
....cC.CC
....c..CC
.....ccc
......w
.....gag
....gwagg
...gwwaagG
...gwaaagG
....gaagG
.....GGG
......W
...W..W
...WWW`,
  glow_fish_bucket: `
...WWWWWWWW
.WWwwwwwwwwWW
WwbaaaaaaaabwW
WbbbbbbbbbbbbW
.WwwwwwwwwwwW
.WWbbbbbbbbBW
.WbbGGgggbbBW
..WbaagaggaW
..WggggaagbW
..WbbbgggbBW
...WwbbbbBW
...WWwwwwWW
....WWWWWW`,
};

export function drawing(id) {
  const rows = drawings[id].trim().split('\n');
  const icon = Array(256).fill(null);
  const x = Math.floor((16 - Math.max(...rows.map(s => s.length))) / 2);
  const y = Math.floor((16 - rows.length) / 2);
  for (const outline of [true, false]) {
    rows.forEach((s, j) => [...s].forEach((c, i) => {
      if (c === '.') return;
      const at = (y + j) * 16 + x + i;
      if (outline) {
        for (const step of [1, -1, 16, -16]) icon[at + step] = '#291e2a';
      } else {
        icon[at] = palette[c];
      }
    }));
  }
  return { rows, palette, icon };
}
