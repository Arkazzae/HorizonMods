// The cross-section of the world on the home page: bands of 200 x 56 pixels from the sky down to
// bedrock, drawn with the kit of the README banners, and the tiles that fill the space between them.
import { ALEX, CREAM, H, INK, Layer, STEVE, W, bowl, cloud, fire, forest, gear, hash, husky, mix, outlined, peak, person, rgb, ridge, sleepy, snowTop, spruce, stamp, stars, step, tex, title } from '../tools/banners/kit.mjs';
import { encodePng } from '../mods/furnitureanddecor/design/lib/png.mjs';

const WARM = [1, 0.66, 0.34];
// One sky for the title, the mods under it and the horizon: stops at heights from 0 to 1.
const SKY = [[0, '#12123a'], [0.3, '#1a2460'], [0.55, '#343d86'], [0.75, '#6a5a9c'], [0.88, '#b9748c'], [0.95, '#eda079'], [1, '#ffd694']];
const skyAt = (t) => {
  const i = Math.max(1, SKY.findIndex(([at]) => at >= t));
  const [[a, from], [b, to]] = [SKY[i - 1], SKY[i]];
  return mix(from, to, (t - a) / (b - a));
};
const gradient = (from, to, bands) => (x, y) => skyAt(from + (to - from) * Math.min(1, step((y / H) * bands, x, y) / bands));

const LOFT = tex.plank('#8f5c38', '#5c3626');
const DIRT = tex.dirt('#5f3d33', '#432a29');
const ROCK = tex.rock('#4a4560', '#2f2b42');
const DEEP = tex.stone('#3a3a4c', '#242433');
const BED = (x, y) => [rgb('#15131c'), rgb('#2a2834'), rgb('#45434f'), rgb('#211f2a')][Math.floor(hash(x >> 1, y, 9) * 4)];

/* A cave cut into rock: everything inside the rough edge, darker towards the back. */
function cave(L, x0, x1, top, floor, seed, back) {
  for (let x = x0; x < x1; x++) {
    const edge = Math.min(x - x0, x1 - 1 - x);
    const rise = Math.max(0, 5 - edge) * 2;
    const roof = top + rise + Math.floor(hash(x >> 2, seed) * 4);
    for (let y = roof; y < floor; y++) L.set(x, y, y === roof ? mix(back, '#000000', 0.45) : hash(x >> 2, y >> 2, seed + 1) > 0.72 ? mix(back, '#ffffff', 0.06) : back);
  }
}
const shard = (L, x, y, h, w, [light, mid, dark]) =>
  outlined(L, (T) => {
    T.rect(x, y - h, w, h, (px, py, i) => (i === 0 ? light : i === w - 1 ? dark : mid));
    T.rect(x + 1, y - h - 1, Math.max(1, w - 2), 1, light);
  }, mix(dark, INK, 0.6));

const bands = {
  sky(L) {
    L.rect(0, 0, W, H, gradient(0, 0.42, 7));
    const night = new Layer();
    stars(night, 92, 50, 11);
    // None behind the title, the text and the search field.
    night.each((x, y) => night.has(x, y) && ((x - 100) / 50) ** 2 + ((y - 26) / 24) ** 2 > 1 && L.set(x, y, [0, 1, 2].map((k) => night.d[(y * W + x) * 4 + k])));
    // Aurora: three curtains that fade upwards.
    for (let x = 0; x < W; x++) {
      for (const [base, tall, wave, c] of [[25, 12, 17, '#3fd6a4'], [33, 9, 11, '#4fb4e0'], [19, 7, 23, '#9a7be8']]) {
        const y = base + Math.round(Math.sin(x / wave + base) * 4 + Math.sin(x / 7 + base) * 1.4);
        const k = Math.max(0, Math.sin(x / 31 + base * 2)) * 0.5;
        for (let j = 0; j < tall; j++) if ((1 - j / tall) * 3 > ((x + j) & 1) + 0.4) L.set(x, y - j, c, k * (1 - j / tall));
      }
    }
    L.rect(168, 9, 9, 9, '#f6f0dc').rect(168, 9, 9, 1, CREAM).rect(173, 12, 2, 2, '#d8d0c0').rect(169, 14, 2, 1, '#d8d0c0');
  },

  land(L) {
    const g = 43;
    L.rect(0, 0, W, H, gradient(0.7, 1, 9));
    cloud(L, 18, 9, 30, '#c98a9c', '#9a6a94');
    cloud(L, 148, 6, 36, '#c98a9c', '#9a6a94');
    cloud(L, 92, 13, 20, '#e8a488');
    L.rect(128, 27, 10, 10, '#fff2c4').rect(126, 29, 14, 6, '#fff2c4', 0.45);
    peak(L, 36, 42, 13, 4, '#7a6aa0', '#5d5288', 5);
    peak(L, 84, 42, 9, 4, '#8a74a4', '#6a5a90', 3);
    peak(L, 176, 42, 12, 4, '#7a6aa0', '#5d5288', 5);
    ridge(L, 39, 2, 4, '#4a4478');
    forest(L, g, 5, '#2f3a66', '#45558a', 19);
    L.rect(0, g, W, H - g, DIRT);
    snowTop(L, 0, W, g, 2);
    spruce(L, 12, g + 1, [[19, 5], [15, 4], [11, 4], [7, 3]]);
    spruce(L, 30, g + 1, [[13, 4], [9, 4], [5, 3]]);
    spruce(L, 190, g + 1, [[19, 5], [15, 4], [11, 4]]);
    // The signpost, the fire and the two who keep the wiki.
    outlined(L, (T) => T.rect(54, g - 13, 2, 13, '#6d4229').rect(47, g - 13, 15, 5, '#b07a48').rect(62, g - 12, 1, 3, '#b07a48'));
    L.rect(49, g - 11, 9, 1, '#5f3a28');
    outlined(L, (T) => T.rect(104, g - 2, 10, 2, tex.log()));
    fire(L, 105, g - 2);
    person(L, STEVE, 88, g, { sit: true, scarf: true, hands: [[2, 1], [4, 1]], eyes: 'happy' });
    person(L, ALEX, 130, g, { sit: true, flip: true, scarf: true, hands: [[3, 1], [5, 1]] });
    // A book as wide as its reader.
    stamp(L, ['rwwwrwwwr', 'rwkwrwkwr', 'rrrrrrrrr'], 117, g - 2, { r: '#9c3a35', w: '#f7eed8', k: '#b8a890' });
    husky(L, 72, g, 'sit');
    L.light((x, y) => (y > g + 1 ? [0.92, 0.88, 0.96] : [1, 0.97, 1]), [{ x: 109, y: g - 4, r: 34, c: WARM, p: 0.3, clip: (x, y) => y > 24 }]);
  },

  home(L) {
    const fl = 47;
    L.rect(0, 0, W, 6, DIRT).rect(0, 6, W, 4, tex.log('#7a4a2e', '#43261f')).rect(0, 10, W, fl - 10, LOFT);
    for (const x of [0, 64, 132, 196]) L.rect(x, 10, 4, fl - 10, tex.log('#7a4a2e', '#43261f'));
    L.rect(0, fl, W, H - fl, tex.plank('#6d4229', '#472a20')).rect(0, fl, W, 1, '#c08a55');
    // Kitchen on the left, hearth in the middle, wardrobe on the right.
    L.rect(14, 20, 40, 2, '#6d4229').rect(14, 22, 40, 1, '#3a2018');
    for (const [x, c] of [[17, '#c93a35'], [22, '#e0a030'], [27, '#7fb46c'], [45, '#6fb0e4'], [50, '#c93a5a']]) outlined(L, (T) => T.rect(x, 15, 3, 5, c).rect(x, 14, 3, 1, '#b07a48'));
    bowl(L, 35, 20);
    outlined(L, (T) => T.rect(10, fl - 9, 34, 2, '#b9855a').rect(11, fl - 7, 32, 7, '#7a4b2f').rect(21, fl - 7, 1, 7, '#4a2a22').rect(32, fl - 7, 1, 7, '#4a2a22'));
    for (const x of [18, 29, 40]) L.rect(x, fl - 5, 2, 1, '#e09a5a');
    bowl(L, 15, fl - 9);
    bowl(L, 30, fl - 9);
    outlined(L, (T) => T.rect(46, fl - 13, 14, 13, tex.brick('#8a4236', '#522629')).rect(49, fl - 7, 8, 5, '#1d0f14').rect(49, fl - 17, 8, 4, '#c87a48').rect(49, fl - 17, 8, 1, '#e8a86a'));
    L.rect(51, fl - 4, 4, 2, '#ffb53d');
    person(L, ALEX, 66, fl, { flip: true, hands: [[5, -2], [4, 0]], eyes: 'happy' });
    L.rect(90, 12, 26, fl - 12, tex.brick()).rect(95, fl - 13, 16, 13, '#1d0f14').rect(88, fl - 17, 30, 2, '#7a4a2e').rect(88, fl - 15, 30, 1, '#43261f');
    fire(L, 99, fl - 1);
    for (const [x, c] of [[90, '#c93a35'], [112, '#4f8a5c']]) outlined(L, (T) => T.rect(x, fl - 14, 3, 5, c).rect(x, fl - 14, 3, 1, CREAM).rect(x + 2, fl - 10, 2, 1, c));
    outlined(L, (T) => T.rect(76, fl - 9, 10, 7, '#9c3a35').rect(75, fl - 12, 2, 10, '#7a2c30').rect(75, fl - 2, 11, 2, '#6d4229'));
    husky(L, 119, fl, 'sleep');
    sleepy(L, 133, fl - 9, 2);
    outlined(L, (T) => T.rect(150, 16, 34, fl - 16, '#8a5533').rect(153, 19, 28, fl - 22, '#35201c').rect(152, 21, 30, 1, '#d8b070'));
    for (const [x, c, d] of [[155, '#2aa5a5', '#1f7880'], [162, '#c93a35', '#8f2430'], [169, '#86b46c', '#5d8a50'], [175, '#e0a030', '#a86a24']])
      L.rect(x, 23, 5, 9, (px, py, i) => (i === 0 ? d : c)).rect(x + 1, 22, 3, 1, c);
    for (const x of [156, 164, 173]) L.rect(x, fl - 5, 4, 2, '#7a5236').rect(x + 3, fl - 4, 2, 1, '#7a5236');
    person(L, STEVE, 142, fl, { eyes: 'up', mouth: 'flat' });
    L.light([0.7, 0.66, 0.72], [
      { x: 103, y: fl - 6, r: 74, c: WARM, p: 0.62 },
      { x: 53, y: fl - 5, r: 40, c: WARM, p: 0.35 },
    ]);
    fire(L, 99, fl - 1);
  },

  deep(L) {
    L.rect(0, 0, W, H, (x, y) => mix(ROCK(x, y), '#1a1830', y / 110));
    L.rect(0, 0, W, 3, tex.plank('#4f3024', '#331f1a')).rect(0, 3, W, 1, '#1d1420');
    for (const [x, y, c] of [[20, 9, '#e0b080'], [71, 47, '#5fd8d8'], [139, 8, '#e0b080'], [143, 46, '#f0c84c'], [186, 50, '#5fd8d8'], [6, 48, '#c93a35']])
      for (const [i, j] of [[0, 0], [4, 1], [1, 4], [5, 5]]) L.rect(x + i, y + j, 2, 2, c).rect(x + i + 1, y + j + 1, 1, 1, mix(c, INK, 0.45)).rect(x + i, y + j, 1, 1, mix(c, '#ffffff', 0.4));
    const fl = 44;
    cave(L, 8, 66, 12, fl, 3, '#1f3f6c');
    cave(L, 76, 134, 11, fl, 7, '#1f2f2c');
    cave(L, 144, 194, 12, fl, 12, '#2c1f48');
    // Ice, mushrooms, crystals.
    for (let x = 14; x < 60; x += 3) {
      const n = 2 + Math.floor(hash(x, 3) * 8);
      L.rect(x, 15, 3, 2, '#9fd4f0').rect(x + 1, 15, 1, n, '#7fbce0');
    }
    L.rect(9, fl - 1, 56, 3, (x, y, i, j) => (j ? '#4f86b4' : '#d8f3ff'));
    for (const [x, h, w] of [[16, 9, 3], [20, 14, 4], [25, 7, 3], [53, 11, 4], [58, 6, 3]]) shard(L, x, fl - 1, h, w, ['#e8fbff', '#8ad4f4', '#4f9ccc']);
    L.art(['.a...a.', 'a.a.a.a', '..aba..', '.a.b.a.', '...b...'], 30, fl - 6, { a: '#7fb4e8', b: '#4f86c8' });
    L.rect(77, fl - 1, 56, 3, (x, y, i, j) => (j ? '#4a3a34' : hash(x, 2) > 0.5 ? '#6f5f74' : '#8a7690'));
    for (const [x, h, w, c, d] of [[83, 17, 15, '#c9453a', '#8f2c30'], [103, 10, 9, '#3fc4a8', '#257c74'], [118, 20, 13, '#3fc4a8', '#257c74']]) {
      outlined(L, (T) => T.rect(x + (w >> 1) - 1, fl - 1 - h, 3, h, (px, py, i) => (i ? '#e8dcc0' : '#b8a890')).rect(x, fl - 4 - h, w, 4, c).rect(x + 1, fl - 6 - h, w - 2, 2, c).rect(x, fl - 1 - h, w, 1, d));
      for (let i = 2; i < w - 2; i += 4) L.rect(x + i, fl - 4 - h, 2, 1, CREAM);
    }
    L.rect(145, fl - 1, 48, 3, (x, y, i, j) => (j ? '#4f3f78' : '#8f78c8'));
    for (const [x, h, w, k] of [[150, 20, 5, 0], [156, 12, 4, 1], [176, 16, 5, 1], [182, 24, 5, 0], [188, 9, 3, 1]]) shard(L, x, fl - 1, h, w, k ? ['#ffd0e8', '#e07ab4', '#a8487c'] : ['#ecd8ff', '#a878e8', '#6a44ac']);
    L.light([0.66, 0.66, 0.78], [
      { x: 36, y: 34, r: 34, c: [0.5, 0.9, 1.1], p: 0.75 },
      { x: 108, y: 30, r: 32, c: [0.6, 1.1, 0.8], p: 0.7 },
      { x: 168, y: 32, r: 32, c: [0.95, 0.7, 1.2], p: 0.75 },
    ]);
    person(L, STEVE, 43, fl - 1, { scarf: true, walk: true, hands: [[4, -1], [-5, 1]] });
    outlined(L, (T) => T.rect(47, fl - 7, 3, 3, '#ffd98a').rect(47, fl - 8, 3, 1, '#6d432c'));
    for (const [x, c] of [[95, '#c9453a'], [112, '#e0a030']]) stamp(L, ['.ccc.', 'cwccc', '.sss.', '.eses', '.sss.', '.s.s.'], x, fl - 1, { c, w: CREAM, s: '#f0dfc0', e: INK });
    person(L, ALEX, 167, fl - 1, { scarf: true, flip: true, eyes: 'up', mouth: 'o', hands: [[4, -5], [-5, 1]] });
  },

  bedrock(L) {
    const fl = 44;
    L.rect(0, 0, W, H, (x, y) => (y < 4 ? mix(ROCK(x, y), '#1a1830', 0.5) : DEEP(x, y)));
    for (let x = 0; x < W; x++) {
      const y = fl + Math.floor(hash(x >> 2, 5) * 3);
      L.rect(x, y, 1, H - y, BED);
    }
    const pipe = (x, y, w, h) => L.rect(x, y, w, h, '#a85c38').rect(x, y, w > h ? w : 1, w > h ? 1 : h, '#e09a5a');
    pipe(0, 12, 44, 3);
    pipe(41, 12, 3, 22);
    pipe(150, 0, 3, 16);
    pipe(150, 14, 50, 3);
    for (const [x, y] of [[40, 11], [149, 13]]) L.rect(x, y, 5, 5, '#c27a48');
    outlined(L, (T) => T.rect(60, 10, 34, 21, '#5a3a30').rect(62, 12, 30, 17, '#0d1a18'));
    outlined(L, (T) => T.rect(160, 22, 28, 20, '#4a4a60').rect(162, 24, 24, 6, '#171726'));
    for (let i = 0; i < 4; i++) L.rect(164 + i * 6, 26, 2, 2, ['#5fe0a0', '#5fe0a0', '#ffd060', '#5fe0a0'][i]);
    for (let y = 33; y < 41; y += 3) L.rect(163, y, 22, 1, '#2a2a3c');
    gear(L, 122, 18, 9, 12, '#e8bc68', '#a8743c');
    gear(L, 139, 30, 5, 8, '#d08a50', '#8a4a30');
    gear(L, 107, 33, 4, 8, '#b9c4c8', '#6d7c84');
    L.light([0.66, 0.68, 0.8], [
      { x: 77, y: 22, r: 40, c: [0.4, 0.9, 0.7], p: 0.5 },
      { x: 24, y: 38, r: 44, c: WARM, p: 0.55 },
      { x: 174, y: 30, r: 34, c: [0.5, 0.9, 0.9], p: 0.4 },
    ]);
    for (let i = 0; i < 14; i++) {
      const h = i === 9 ? 13 : 3 + Math.floor(hash(i, 60) * 4);
      L.rect(64 + i * 2, 28 - h, 1, h, i === 9 ? '#ff6b3d' : '#5fe0a0');
    }
    outlined(L, (T) => T.rect(10, fl - 2, 10, 2, tex.log()));
    fire(L, 11, fl - 2);
    person(L, STEVE, 80, fl, { back: true, scarf: true, hands: [[-6, -3], [4, -3]] });
    husky(L, 23, fl, 'sleep');
    person(L, ALEX, 150, fl, { scarf: true, hands: [[6, -1], [-5, 1]], eyes: 'happy' });
  },
};

/* The windows of the game, drawn anew: a panel to stretch by its edges, the arrow of a recipe, and frames of achievements. */
const inside = (n, cut) => (x, y) => {
  const [i, j] = [Math.min(x, n - 1 - x), Math.min(y, n - 1 - y)];
  return i >= 0 && j >= 0 && cut(i, j);
};
/** A raised plate of any outline, `deep` pixels in from its black edge. */
const plate = (n, cut, [light, face, dark]) => {
  const at = inside(n, cut);
  const all = (x, y, r) => [...Array(r * 2 + 1).keys()].every((k) => at(x + k - r, y) && at(x, y + k - r));
  return [n, n, (x, y) => {
    if (!at(x, y)) return null;
    if (!all(x, y, 1)) return '#000000';
    const lit = !at(x - 2, y) || !at(x, y - 2);
    const dim = !at(x + 2, y) || !at(x, y + 2);
    return lit && !dim ? light : dim && !lit ? dark : face;
  }];
};
const GOLD = ['#ffe9a0', '#d8a03c', '#8a5a1c'];
const STONE = ['#ffffff', '#c6c6c6', '#555555'];
const frames = {
  panel: plate(16, (i, j) => i + j > 1, STONE),
  task: plate(26, (i, j) => i + j > 0, GOLD),
  goal: plate(26, (i, j) => i + j > 5 && i + 2 * j > 6 && 2 * i + j > 6, GOLD),
  challenge: plate(26, (i, j) => Math.min(i, j) > 2 || (Math.min(i, j) >= 0 && (Math.max(i, j) % 6) - Math.min(i, j) < 3 && Math.max(i, j) % 6 >= 2 - Math.min(i, j) && Math.max(i, j) > 2), GOLD),
  arrow: [22, 15, (x, y) => ((y > 5 && y < 9 && x < 15) || (x >= 14 && x - 14 <= 7 - Math.abs(y - 7)) ? '#8b8b8b' : null)],
};

/* Gravity Caves have no screenshot in docs yet: a hall above the bedrock, the broken Ring and nobody who knows where down is. */
function gravity(L) {
  const back = (x, y) => mix(ROCK(x, y), '#16151d', 0.62);
  L.rect(0, 0, W, H, back);
  for (let x = 0; x < W; x++) {
    const top = 5 + Math.floor(hash(x >> 2, 31) * 4) + (hash(x >> 3, 5) > 0.7 ? 3 : 0);
    const low = 48 - Math.floor(hash(x >> 2, 32) * 3) - (hash(x >> 3, 6) > 0.7 ? 3 : 0);
    L.rect(x, 0, 1, top, (px, y) => mix(ROCK(px, y), '#1d1b26', 0.25)).rect(x, top, 1, 1, '#6a6676');
    L.rect(x, low, 1, H - low, BED).rect(x, low, 1, 1, '#6a6676');
  }
  // The Ring: foreign rock, with pieces missing and its heart in the middle.
  for (let y = 8; y < 48; y++)
    for (let x = 78; x < 124; x++) {
      const [dx, dy] = [x - 100.5, y - 28];
      const r = Math.hypot(dx, dy);
      const turn = (Math.atan2(dy, dx) / Math.PI + 1) * 8;
      if (r < 14 || r > 19 || [2, 7, 12].includes(Math.floor(turn))) continue;
      const lit = r > 17.6 ? 0.42 : r < 15 ? 0.05 : 0.2;
      L.set(x, y, mix(mix('#3a3542', '#9a92a8', lit), '#16131b', hash(x >> 1, y >> 1, 4) * 0.45));
    }
  outlined(L, (T) => T.rect(98, 26, 5, 5, '#15141c').rect(99, 25, 3, 7, '#15141c').rect(99, 27, 1, 1, '#8fa8c4'));
  const island = (x, y, w, h, c = ROCK) => outlined(L, (T) => {
    for (let i = 0; i < w; i++) {
      const cut = Math.max(0, 3 - Math.min(i, w - 1 - i)) + Math.floor(hash(i >> 1, x) * 2);
      T.rect(x + i, y, 1, Math.max(1, h - cut), c);
      T.rect(x + i, y, 1, 1, '#8a8496');
    }
  });
  island(20, 33, 24, 8);
  island(51, 17, 13, 6);
  island(138, 36, 21, 7);
  island(168, 17, 17, 7);
  for (const [x, y, n] of [[70, 36, 3], [128, 17, 3], [46, 44, 2], [88, 20, 2], [113, 37, 2], [160, 29, 2], [12, 22, 3], [189, 35, 3], [74, 12, 2]]) outlined(L, (T) => T.rect(x, y, n, n, '#829bb4').rect(x, y, n, 1, '#b9d0e4'));
  // A mine in pieces: a beam, a rail and a chest.
  outlined(L, (T) => T.rect(150, 10, 3, 12, tex.log()).rect(144, 12, 15, 3, tex.plank()));
  outlined(L, (T) => T.rect(171, 11, 8, 6, '#a86a34').rect(171, 13, 8, 1, '#5c3626').rect(174, 13, 2, 2, '#ffd98a'));
  // Threads that show the way things fall: some up, some down.
  for (let i = 0; i < 26; i++) {
    const x = 4 + Math.floor(hash(i, 77) * 192);
    const n = 3 + Math.floor(hash(i, 78) * 5);
    L.rect(x, i % 2 ? 9 : 46 - n, 1, n, '#a8a298');
  }
  L.light([0.72, 0.74, 0.86], [{ x: 100, y: 28, r: 46, c: [0.75, 0.85, 1.05], p: 0.8 }, { x: 32, y: 26, r: 30, c: WARM, p: 0.6 }, { x: 176, y: 20, r: 26, c: WARM, p: 0.4 }]);
  outlined(L, (T) => T.rect(24, 29, 2, 4, '#8a5533').rect(24, 27, 2, 2, '#ffe08a'));
  person(L, STEVE, 34, 33, { scarf: true, eyes: 'up', mouth: 'o', hands: [[-5, -6], [4, -6]] });
  const over = new Layer();
  person(over, ALEX, 128, 30, { scarf: true, flip: true, eyes: 'wide', mouth: 'o', hands: [[5, -5], [-5, -5]] });
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) if (over.has(x, y)) L.set(x, 38 - y, [0, 1, 2].map((k) => over.d[(y * W + x) * 4 + k]));
}

/* Nor does the Underground Ocean: star kelp with its lights, one diver with a lamp, and how big the one behind them is. */
function ocean(L) {
  const fl = 46;
  L.rect(0, 0, W, H, (x, y) => mix('#14263a', '#05090f', step((y / H) * 6, x, y) / 6));
  for (let x = 0; x < W; x++) {
    const top = 3 + Math.floor(hash(x >> 2, 71) * 3) + (hash(x >> 4, 72) > 0.6 ? 4 : 0);
    L.rect(x, 0, 1, top, (px, y) => mix(ROCK(px, y), '#0b1018', 0.55)).rect(x, top, 1, 1, '#1b2836');
  }
  // The Leviathan, one arch of its back after another.
  const spine = (x) => 27 - Math.sin((x - 34) / 17) * 9 - (x - 100) * 0.03;
  const girth = (x) => 6.5 * Math.min(1, (176 - x) / 50) * Math.min(1, (x - 20) / 12);
  outlined(L, (T) => {
    for (let x = 34; x < 176; x++) {
      const [y, r] = [Math.round(spine(x)), Math.max(1, Math.round(girth(x)))];
      for (let j = -r; j <= r; j++) {
        const light = j < -r * 0.4 ? '#4c6a7e' : j < r * 0.45 ? '#2f4658' : '#1a2a38';
        T.set(x, y + j, hash(x >> 1, (y + j) >> 1, 73) > 0.8 ? mix(light, '#8aa4ae', 0.3) : x % 9 === 0 ? mix(light, '#05090f', 0.45) : light);
      }
      if (x % 9 > 1 && x % 9 < 6 && r > 2) T.rect(x, y - r - 2, 1, 2, '#3a5264');
    }
    // Its tail fin, and its head with the jaw open.
    for (let i = 0; i < 10; i++) T.rect(174 + i, Math.round(spine(174)) - Math.ceil(i * 0.7), 1, Math.ceil(i * 1.4) + 1, '#2f4658');
    T.rect(20, 20, 18, 8, '#3d586b').rect(20, 20, 18, 2, '#5b7a8c').rect(16, 22, 4, 5, '#3d586b').rect(18, 30, 18, 4, '#22343f').rect(34, 27, 5, 5, '#2f4658');
    for (let i = 0; i < 5; i++) T.rect(18 + i * 3, 28, 1, 1, CREAM).rect(19 + i * 3, 29, 1, 1, CREAM);
    T.rect(37, 24, 1, 7, '#7c332c').rect(40, 24, 1, 7, '#7c332c').rect(27, 23, 2, 2, '#ffe3a0');
  }, '#04070b');
  const ground = (x) => fl + Math.floor(hash(x >> 3, 74) * 3) - (x > 134 && x < 168 ? 3 : 0);
  for (let x = 0; x < W; x++) L.rect(x, ground(x), 1, H, (px, y) => mix('#4d4a3e', '#23262a', hash(px >> 1, y, 75) * 0.7 + 0.15)).rect(x, ground(x), 1, 1, '#6d6a58');
  const lights = [];
  const kelp = (x, h, lit) => {
    const y = ground(x);
    outlined(L, (T) => {
      for (let i = 0; i < h; i++) {
        const at = x + Math.round(Math.sin(i / 6 + x) * 1.2);
        T.rect(at, y - i, 2, 1, '#8a6c2c');
        if (i % 4 === 2) T.rect(at - 3, y - i, 3, 1, '#5c6e26').rect(at + 2, y - i - 1, 3, 1, '#748432');
      }
    }, '#0a1210');
    const top = [x + Math.round(Math.sin(h / 6 + x) * 1.2), y - h];
    if (lit) lights.push(top);
  };
  for (const [x, h, lit] of [[7, 30, 1], [15, 15, 0], [52, 19, 1], [60, 11, 0], [112, 14, 1], [146, 21, 0], [176, 27, 1], [185, 36, 1], [194, 20, 0]]) kelp(x, h, lit);
  // Blind fish: pale, and no eye to draw.
  for (const [x, y] of [[104, 13], [115, 19], [124, 11], [133, 16]])
    stamp(L, ['..lll...', '.ppppp.t', 'ppppppt.', '.ddddd.t'], x, y, { l: '#f3ddd2', p: '#e0b8ae', d: '#a8807c', t: '#c4978e' });
  person(L, STEVE, 88, ground(88), { scarf: true, flip: true, eyes: 'wide', mouth: 'o', hands: [[6, -4], [-4, 1]] });
  L.light([0.66, 0.72, 0.82], [
    { x: 80, y: 38, r: 46, c: [1.1, 0.82, 0.5], p: 0.85 },
    { x: 26, y: 24, r: 24, c: [0.8, 0.85, 0.8], p: 0.35 },
    ...lights.map(([x, y]) => ({ x, y, r: 15, c: [1, 0.95, 0.72], p: 0.5 })),
  ]);
  outlined(L, (T) => T.rect(79, 37, 3, 3, '#ffd98a').rect(79, 36, 3, 1, '#6d432c'));
  for (const [x, y] of lights) L.rect(x - 1, y - 2, 4, 2, '#fff3cf').rect(x - 2, y - 3, 1, 2, '#e6dca6').rect(x + 3, y - 3, 1, 2, '#e6dca6').rect(x, y, 2, 1, '#d8c98a');
  for (const [x, y] of [[90, 29], [88, 24], [91, 19], [89, 13], [45, 33], [44, 28]]) L.rect(x, y, 2, 2, '#7fa6b8').rect(x, y, 1, 1, '#dcecef');
}

const png = (w, h, at) => {
  const out = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) out.set([...at(x, y).map((v) => Math.max(0, Math.min(255, Math.round(v)))), 255], (y * w + x) * 4);
  return encodePng(w, h, out);
};
/** Pictures by file name. One pixel of the drawing is one pixel of the file. */
export function art() {
  const files = {};
  for (const [name, paint] of Object.entries({ ...bands, gravity, ocean })) {
    const L = new Layer();
    paint(L);
    files[`${name in bands ? 'band' : 'cave'}-${name}.png`] = png(W, H, (x, y) => [0, 1, 2].map((k) => L.d[(y * W + x) * 4 + k]));
  }
  // What lies behind the mods between two bands. The sky goes on where its band stopped.
  files['fill-sky.png'] = png(4, 64, (x, y) => skyAt(0.42 + (0.28 * step((y / 64) * 5, x, y)) / 5));
  files['fill-land.png'] = png(64, 64, (x, y) => mix(DIRT(x, y), '#1d1420', 0.42));
  files['fill-home.png'] = png(192, 64, (x, y) => mix(tex.plank('#6d4229', '#472a20')(x % 192, y), '#1d1018', 0.45));
  files['fill-deep.png'] = png(64, 64, (x, y) => mix(ROCK(x, y), '#15132a', 0.5));
  files['fill-bedrock.png'] = png(64, 64, (x, y) => mix(BED(x, y), '#0d0c14', 0.5));
  for (const [name, [w, h, at]] of Object.entries(frames)) {
    const out = new Uint8Array(w * h * 4);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) at(x, y) && out.set([...rgb(at(x, y)), 255], (y * w + x) * 4);
    files[`${name}.png`] = encodePng(w, h, out);
  }
  files['plank.png'] = png(192, 16, (x, y) => mix(tex.plank('#6d4229', '#472a20')(x, y), '#1d1018', 0.12));
  return files;
}

/* ----------------------------------------------------------- lettering */

// The two letters that the banners never needed.
const MORE = {
  M: '##.....## ###...### ####.#### ######### ##.###.## ##..#..## ##.....## ##.....## ##.....## ##.....##',
  Z: '####### ####### .....## ....### ...###. ..###.. .###... ###.... ####### #######',
};
/** HORIZONMODS in the letters of the banners, on nothing. */
function logo() {
  const letters = new Layer();
  let x = 1;
  const own = (ch) => {
    const rows = MORE[ch].split(' ');
    const T = new Layer();
    rows.forEach((row, j) => [...row].forEach((bit, i) => bit === '#' && T.set(x + i, 1 + j, j < 3 ? CREAM : j < 7 ? '#fbe0a8' : '#f0b45c')));
    const edge = new Layer();
    T.onto(edge);
    edge.outline();
    edge.each((px, py) => edge.has(px, py) && letters.set(px, py + 1, INK));
    edge.onto(letters);
    T.onto(letters);
    x += rows[0].length + 1;
  };
  const kit = (text, width) => (title(letters, text, x, 1), (x += width));
  kit('HORI', 27);
  own('Z');
  kit('ON', 16);
  own('M');
  kit('ODS', 24);
  const [w, h] = [x, 13];
  const out = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let px = 0; px < w; px++) {
      const at = (y * W + px) * 4;
      out.set([...[0, 1, 2].map((k) => Math.round(letters.d[at + k])), letters.d[at + 3] > 0.5 ? 255 : 0], (y * w + px) * 4);
    }
  return encodePng(w, h, out);
}

/** Undersky has no banner of its own in docs/banners yet. */
function undersky() {
  const L = new Layer();
  L.rect(0, 0, W, H, gradient(0.62, 1, 6));
  peak(L, 158, 19, 6, 4, '#7a6aa0', '#5d5288', 2);
  forest(L, 19, 5, '#2f3a66', '#45558a', 15, [0, 62]);
  L.rect(0, 18, W, 5, DIRT);
  snowTop(L, 0, W, 18, 1);
  L.rect(0, 23, W, 14, (x, y) => mix(ROCK(x, y), '#1a1830', 0.1)).rect(0, 37, W, 13, (x, y) => mix(DEEP(x, y), '#0d0c18', 0.35)).rect(0, 50, W, 6, BED);
  // A shaft with a rope that is too short.
  L.rect(150, 18, 14, 32, '#15132a').rect(149, 18, 1, 32, '#2f2b42').rect(164, 18, 1, 32, '#2f2b42');
  L.rect(157, 15, 1, 21, '#d8b070');
  outlined(L, (T) => T.rect(151, 14, 13, 2, '#8a5533'));
  person(L, STEVE, 157, 46, { eyes: 'up', mouth: 'o', hands: [[-5, -6], [4, -6]], scarf: true });
  person(L, ALEX, 178, 19, { flip: true, eyes: 'wide', mouth: 'flat', scarf: true });
  husky(L, 134, 19, 'stand');
  title(L, 'UNDERSKY', 6, 27);
  const big = 8;
  return png(W * big, H * big, (x, y) => [0, 1, 2].map((k) => L.d[(Math.floor(y / big) * W + Math.floor(x / big)) * 4 + k]));
}

/** A spruce in the snow: the tree of all achievements. */
function favicon() {
  const L = new Layer();
  L.rect(0, 0, 16, 16, '#1d2a6b').rect(0, 13, 16, 3, CREAM).rect(0, 15, 16, 1, '#a9bfe8').rect(12, 2, 2, 2, '#f6f0dc');
  spruce(L, 7, 15, [[11, 3], [9, 3], [5, 3], [3, 2]]);
  return png(64, 64, (x, y) => [0, 1, 2].map((k) => L.d[((y >> 2) * W + (x >> 2)) * 4 + k]));
}
export const signs = () => ({ 'logo.png': logo(), 'favicon.png': favicon(), 'banner/undersky.png': undersky() });
