// Draws the README banners for the winter valley.
// Run node tools/banners/scenes.mjs [mod…]; without a name it draws all of them.
import { mkdirSync } from 'node:fs';
import {
  ALEX,
  CREAM,
  H,
  INK,
  Layer,
  STEVE,
  W,
  bottle,
  bowl,
  bubble,
  cloud,
  cookie,
  fire,
  forest,
  gear,
  ground,
  hash,
  husky,
  mug,
  orb,
  outlined,
  peak,
  person,
  pierogi,
  ridge,
  sky,
  sleepy,
  snowTop,
  snowfall,
  spruce,
  stamp,
  stars,
  step,
  tex,
  textWidth,
  title,
} from './kit.mjs';

const ROOT = new URL('../../', import.meta.url);
const OUT = new URL('docs/banners/', ROOT);

const NIGHT = ['#151848', '#1d2a6b', '#2c4590', '#4a6cb0'];
const DAY = ['#4a8fd0', '#6fb0e4', '#9fd0f0', '#d8eefa'];
const WARM = [1, 0.6, 0.3];
const pick = (list, n) => list[Math.max(0, Math.min(list.length - 1, n))];

// ---------- the cabin ----------
function cabin(L, x, w, floor, top) {
  L.rect(x, top, w, floor - top, tex.plank('#b07a48', '#7a4b2f'));
  for (const px of [x, x + w - 4]) L.rect(px, top, 4, floor - top, tex.log('#7a4a2e', '#43261f'));
  L.rect(x, floor, w, 2, '#6d4229').rect(x, floor, w, 1, '#c08a55');
}
function roof(L, x, w, y) {
  L.rect(x - 4, y, w + 8, 3, '#5a3440').rect(x - 4, y + 3, w + 8, 1, '#24141d');
  snowTop(L, x - 5, w + 10, y - 3, 3);
}
function chimney(L, x, y) {
  L.rect(x, 0, 9, y, tex.brick('#7a4550', '#432b40'));
  snowTop(L, x - 1, 11, 0, 1);
}
function pane(L, x, y, w, h, fill) {
  L.rect(x - 1, y - 1, w + 2, h + 2, '#4a2a22')
    .rect(x - 2, y + h + 1, w + 4, 1, '#8a5533')
    .rect(x, y, w, h, fill);
  return () => L.rect(x + (w >> 1), y, 1, h, '#4a2a22').rect(x, y + (h >> 1), w, 1, '#4a2a22');
}
// Upper lights only, so nobody behind the glass gets a bar across the face.
function transom(L, x, y, w) {
  L.rect(x, y + 5, w, 1, '#4a2a22').rect(x + (w >> 1), y, 1, 5, '#4a2a22');
}
function hearth(L, x, floor) {
  L.rect(x, floor - 19, 18, 19, tex.brick())
    .rect(x + 4, floor - 10, 10, 10, '#1d0f14')
    .rect(x - 1, floor - 21, 20, 2, '#7a4a2e')
    .rect(x - 1, floor - 19, 20, 1, '#43261f');
}
function table(L, x, y, w, floor) {
  outlined(L, (T) =>
    T.rect(x, y, w, 2, '#a8703f')
      .rect(x + 2, y + 2, 2, floor - y - 2, '#6d4229')
      .rect(x + w - 4, y + 2, 2, floor - y - 2, '#6d4229'),
  );
}
function gift(L, x, floor, w, h, a, b) {
  const y = floor - h;
  const m = x + (w >> 1);
  outlined(L, (T) =>
    T.rect(x, y, w, h, a)
      .rect(m, y, 1, h, b)
      .rect(x, y + (h >> 1), w, 1, b)
      .rect(m - 1, y - 1, 1, 1, b)
      .rect(m + 1, y - 1, 1, 1, b),
  );
}
function lights(L, x0, x1, y, seed = 3) {
  const sag = [0, 1, 1, 2, 2, 2, 2, 2, 1, 1, 0, 0];
  for (let x = x0; x <= x1; x++) {
    const drop = y + sag[(x - x0) % 12];
    L.set(x, drop, '#24141d');
    if ((x - x0) % 4 === 2) L.rect(x, drop + 1, 1, 2, ['#ffcf5a', '#ff6b5a', '#7fe0d0', '#ffa24a'][Math.floor(hash(x, seed) * 4)]);
  }
}
function lantern(L, x, y) {
  outlined(L, (T) =>
    T.rect(x, y, 3, 3, '#ffd98a')
      .rect(x + 1, y + 1, 1, 1, CREAM)
      .rect(x, y - 1, 3, 1, '#6d432c'),
  );
}
function campfire(L, x, y) {
  outlined(L, (T) => T.rect(x, y - 2, 10, 2, tex.log()));
  fire(L, x + 1, y - 2);
}
const dashes = (L, x0, y0, x1, y1, c, on = 2, off = 2) => {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0));
  for (let i = 0; i <= n; i++) if (i % (on + off) < on) L.set(x0 + ((x1 - x0) * i) / n, y0 + ((y1 - y0) * i) / n, c);
};
const heart = (L, x, y, c = '#e0405a', hi = '#ffb0b8') => stamp(L, ['.a.a.', 'abaaa', 'aaaaa', '.aaa.', '..a..'], x, y, { a: c, b: hi });

const scenes = {
  breakfall(L) {
    const g = 48;
    sky(L, ['#463369', '#ba5885', '#fc9261', '#ffdf91'], 41);
    cloud(L, 83, 9, 24, '#f59d8a', '#d97583');
    cloud(L, 157, 5, 28, '#ed8e8a', '#c66682');
    orb(L, 67, 27, 6, '#fff5ce', '#ffb060');
    peak(L, 34, 41, 11, 2.4, '#a46080', '#66436e', 2);
    peak(L, 102, 41, 10, 2.6, '#a46080', '#66436e', 2);
    peak(L, 184, 41, 15, 2.3, '#a46080', '#66436e', 3);
    ridge(L, 37, 2, 5, '#643968');
    forest(L, 40, 42, '#393459', '#624267', 31, [46, 71]);
    L.rect(0, 40, W, 9, '#b7b3d6');
    spruce(L, 24, 46, [[21, 5], [17, 5], [13, 5], [9, 5], [5, 4]]);
    spruce(L, 37, 46, [[15, 4], [11, 4], [7, 4], [3, 3]]);
    ground(L, 0, W, g);
    snowfall(L, 48, 26);

    // Back at the farm, the dog is first to sound the alarm.
    cabin(L, -6, 20, g, 25);
    roof(L, -6, 20, 24);
    pane(L, 3, 30, 7, 8, '#ffd078');
    L.rect(3, 33, 7, 1, '#8a5533').rect(6, 30, 1, 8, '#8a5533');
    outlined(L, (T) => {
      for (const [x, y] of [[15, 40], [23, 40], [19, 32]]) {
        T.rect(x, y, 8, 8, '#d78a37').rect(x, y, 8, 6, '#f7be4d');
        for (const i of [1, 6]) T.rect(x + i, y, 1, 8, '#ac4530');
        T.rect(x + 2, y + 1, 4, 1, '#ffe891');
      }
    });
    husky(L, 47, g, 'run');
    L.rect(55, 42, 1, 1, '#5ffcea').rect(57, 42, 1, 1, '#5ffcea');
    L.line(61, 41, 63, 39, INK).line(62, 43, 64, 43, INK).line(61, 45, 63, 46, INK);

    // The bottom corner of the moving trunk still touches the stump.
    const tree = new Layer();
    tree.rect(37, 28, 6, 25, tex.log()).rect(37, 51, 6, 2, '#ffc76b');
    spruce(tree, 40, 37, [[25, 6], [21, 6], [17, 6], [13, 5], [9, 4], [5, 4]]);
    L.line(116, 6, 122, 7, '#ffd078').line(123, 7, 129, 10, '#ffd078');
    L.line(125, 3, 131, 5, CREAM).line(132, 5, 138, 9, CREAM);
    outlined(L, (T) => {
      T.each((x, y) => {
        const px = 40 + Math.round(0.6 * (x - 111) + 0.8 * (y - 40));
        const py = 52 + Math.round(0.6 * (y - 40) - 0.8 * (x - 111));
        const i = (py * W + px) * 4;
        if (tree.has(px, py)) T.set(x, y, tree.d.subarray(i, i + 3));
      });
    });
    outlined(L, (T) => T.rect(106, 43, 7, 5, tex.log()).rect(106, 42, 7, 2, '#ffc76b'));
    for (const [x, y] of [[105, 34], [110, 30], [117, 44], [122, 39]]) {
      stamp(L, ['.y', 'bb'], x, y, { y: '#ffcf7e', b: '#c4793f' });
    }
    person(L, ALEX, 90, g, { scarf: true, eyes: 'wide', mouth: 'o', walk: true, hands: [[-8, -3], [6, 0]] });
    stamp(L, ['....bb..', '...bwwb.', '....bwwl', '...ahwwl', '..ahbll.', '.ah..l..', 'ah......'], 96, 43, {
      b: '#7384a3', w: CREAM, l: '#b3d9eb', a: '#efac55', h: '#9b5630',
    });
    stamp(L, ['ww', 'ww', 'ww', 'yy', '..', 'yy'], 89, 29, { w: CREAM, y: '#ffd463' });

    // Steve has eyes only for the diamonds.
    const ore = { w: CREAM, c: '#5ffcea', d: '#138395' };
    for (const [x, y] of [[168, 40], [176, 32], [184, 24], [192, 16]]) {
      L.rect(x, y, 8, H - y, tex.rock('#565678', '#252840'));
      snowTop(L, x, 8, y - 2);
    }
    L.light([1, 1, 1], [{ x: 177, y: 40, r: 19, c: [0, 0.62, 0.37], clip: (x, y) => (x >= 168 && y >= 40) || (x >= 176 && y >= 32) }]);
    for (const [x, y] of [[168, 40], [176, 32], [176, 40], [184, 40], [184, 48], [192, 48]]) {
      L.art(['...wc.', '.c.cd.', '.d..d.', '...c..', 'wc..wc', 'cd..cd'], x + 1, y + 1, ore);
    }
    for (const [x, y] of [[169, 30], [172, 36], [162, 47]]) stamp(L, ['.wc', 'wcc', 'dd.'], x, y, ore);
    person(L, STEVE, 151, g, { scarf: true, snowy: true, eyes: 'happy', hands: [[-5, 1], [6, 0]] });
    stamp(L, ['....wcc..', '......cc.', '.....ahcd', '....ah..d', '...ah...d', '..ah.....', '.ah......', 'ah.......'], 157, 43, {
      ...ore, a: '#ffb850', h: '#9b5630',
    });
    heart(L, 157, 29, '#eb3b47', CREAM);
    title(L, 'BREAKFALL');
  },
  essentials(L) {
    const [hx, hw, fl] = [94, 103, 46];
    const inside = (x, y) => x >= hx && x < hx + hw && y >= 12 && y < fl + 2;
    sky(L, NIGHT, 48);
    stars(L, 30, 26);
    orb(L, 34, 29, 3, CREAM, '#8fb0ff');
    ridge(L, 46, 5, 2, '#24357a');
    forest(L, 48, 4, '#161d52', '#2c4590', 12, [52, 78]);
    ground(L, 0, W, 48, tex.dirt('#5c4152', '#38283f'), '#120f22');
    spruce(
      L,
      7,
      49,
      [
        [21, 5],
        [17, 5],
        [13, 4],
        [9, 4],
        [5, 3],
      ],
      '#17394a',
      '#2f6673',
    );
    cabin(L, hx, hw, fl, 12);
    hearth(L, 106, fl);
    L.rect(128, 45, 34, 1, '#c93a35');
    outlined(L, (T) =>
      T.rect(165, 41, 28, 3, '#8a5533')
        .rect(165, 37, 2, 9, '#6d432c')
        .rect(190, 30, 3, 16, '#6d432c')
        .rect(167, 38, 23, 3, '#f1ead9')
        .rect(181, 35, 9, 4, CREAM),
    );
    outlined(L, (T) =>
      T.rect(131, 31, 5, 13, '#2f7a6b').rect(131, 39, 15, 5, '#3a8f7c').rect(132, 44, 2, 2, '#43261f').rect(143, 44, 2, 2, '#43261f'),
    );
    L.light((x, y) => (inside(x, y) ? [0.62, 0.52, 0.58] : [0.82, 0.86, 0.96]), [{ x: 115, y: 41, r: 78, c: WARM, p: 0.7, clip: inside }]);
    pane(L, 149, 20, 11, 9, (x, y) => (y > 25 ? '#3a5aa4' : '#24387c'))();
    roof(L, hx, hw, 9);
    chimney(L, 111, 7);
    fire(L, 111, fl - 1);
    cookie(L, 112, fl - 21);
    person(L, ALEX, 139, 42, {
      sit: true,
      eyes: 'happy',
      snowy: true,
      scarf: true,
      flip: true,
      hands: [
        [4, 0],
        [5, 0],
      ],
    });
    mug(L, 129, 40);
    husky(L, 152, fl, 'sit', true);
    // Steve is already helping the server skip the night.
    stamp(L, ['...nnnnnn..', '..nnnnnnnnn', '..wwwwwwwnn', '..sssssshHn', '..EEsEEshHw', '..ssSSsshHw', '..smmmmshH.'], 179, 37, {
      n: '#4a7fc0',
      w: '#f6ead2',
      s: STEVE.skin,
      S: STEVE.shade,
      h: STEVE.hair,
      H: STEVE.hair2,
      E: INK,
      m: STEVE.mouth,
    });
    outlined(L, (T) =>
      T.rect(167, 37, 16, 5, (x, y) => (((x >> 1) + (y >> 1)) & 1 ? '#c93a35' : '#8f2430')).rect(181, 38, 3, 4, '#f0dfc0'),
    );
    sleepy(L, 173, 25);
    // What /home leaves behind.
    const ghost = new Layer();
    person(ghost, ALEX, 66, 48);
    ghost.each((x, y) => {
      if (!ghost.has(x, y)) return;
      const edge = !ghost.has(x - 1, y) || !ghost.has(x + 1, y) || !ghost.has(x, y - 1) || !ghost.has(x, y + 1);
      if (edge ? hash(x, y, 40) > (46 - y) / 40 : (x + y) & 1) L.set(x, y, edge ? '#8ff5e6' : '#3fa8c8');
    });
    for (let i = 0; i < 26; i++) {
      const t = i / 26;
      L.set(68 + t * 62, 30 - Math.sin(t * Math.PI) * 15 + t * 7 + (hash(i, 50) - 0.5) * 5, hash(i, 52) > 0.5 ? '#c8fff4' : '#59dcd8');
    }
    bubble(L, '/HOME', 50, 20, 11);
    snowfall(L, 34, 7, (x, y) => x < hx - 6 && y < 47);
    title(L, 'ESSENTIALS');
  },

  pulse(L) {
    const fl = 47;
    L.rect(0, 0, W, H, tex.stone('#5f7478', '#33474e'));
    L.rect(0, 0, W, 3, '#8a5533').rect(0, 3, W, 1, '#4f2d24');
    for (let x = 12; x < W; x += 36) L.rect(x, 4, 4, 2, '#4f2d24');
    L.rect(0, fl, W, H - fl, tex.stone('#3d4c54', '#1f2b34')).rect(0, fl, W, 1, '#8b9ea3');
    const pipe = (x, y, w, h) => L.rect(x, y, w, h, '#a85c38').rect(x, y, w > h ? w : 1, w > h ? 1 : h, '#e09a5a');
    pipe(38, 34, 20, 3);
    pipe(56, 9, 3, 26);
    pipe(56, 9, 27, 3);
    pipe(166, 4, 3, 26);
    pipe(160, 29, 40, 3);
    for (const [x, y] of [
      [55, 33],
      [55, 8],
      [81, 8],
      [165, 28],
    ])
      L.rect(x, y, 5, 5, '#c27a48');
    outlined(L, (T) => {
      T.rect(10, 29, 30, 16, (x, y) => (y < 32 ? '#c06a40' : '#a0503a'))
        .rect(12, 27, 26, 2, '#c27a48')
        .rect(9, 45, 32, 2, '#40251f');
      for (let x = 12; x < 40; x += 4) T.rect(x, 30, 1, 1, '#f0b070');
    });
    L.rect(13, 33, 13, 10, '#40251f').rect(14, 34, 11, 9, INK);
    stamp(L, ['.www.', 'wwwrw', 'wwrww', 'wwwww', '.www.'], 31, 41, { w: '#f7eed8', r: '#c93a35' });
    gear(L, 134, 16, 6, 8, '#d08a50', '#8a4a30');
    gear(L, 133, 40, 4, 8, '#b9c4c8', '#6d7c84');
    gear(L, 116, 29, 10, 12, '#e8bc68', '#a8743c');
    outlined(L, (T) => T.rect(172, 7, 25, 17, '#5a3a30').rect(174, 9, 21, 13, '#0d1a18'));
    L.light(
      [0.68, 0.76, 0.78],
      [
        { x: 20, y: 40, r: 62, c: WARM, p: 0.65 },
        { x: 95, y: 15, r: 50, c: [1, 0.75, 0.42], p: 0.5 },
      ],
    );
    for (let i = 0; i < 10; i++) {
      const h = i === 6 ? 11 : 2 + Math.floor(hash(i, 60) * 3);
      L.rect(175 + i * 2, 22 - h, 1, h, i === 6 ? '#ff6b3d' : '#5fe0a0');
    }
    fire(L, 16, 42);
    for (const x of [16, 19, 22]) L.rect(x, 34, 1, 9, '#40251f');
    L.rect(95, 4, 1, 8, INK);
    lantern(L, 94, 13);
    // The actual cause of the lag.
    stamp(L, ['..rr....', '..www...', '.wewwyy.', '..wwwr..', 'w.www...', 'wwwsww..', '.wwwww..', '..y.y...'], 122, 23, {
      r: '#c93a35',
      w: CREAM,
      s: '#d9cdbd',
      e: INK,
      y: '#e0a030',
    });
    for (const [x, y] of [
      [119, 15],
      [118, 18],
      [133, 27],
      [136, 30],
    ])
      L.rect(x, y, 2, 1, CREAM);
    L.line(130, 23, 149, 42, '#f0dfc0');
    person(L, STEVE, 156, fl, {
      flip: true,
      eyes: 'closed',
      mouth: 'grit',
      lean: -2,
      hands: [
        [7, -2],
        [5, 0],
      ],
    });
    person(L, ALEX, 78, fl, {
      eyes: 'wide',
      mouth: 'o',
      hands: [
        [-5, 1],
        [6, -1],
      ],
    });
    stamp(L, ['......b', '.bbb.b.', 'bbbbb..', 'bbbb...'], 86, 41, { b: '#b9c4c8' });
    L.rect(94, 39, 1, 1, '#e0a030').rect(94, 42, 1, 1, '#e0a030');
    husky(L, 46, fl, 'sleep', true);
    sleepy(L, 49, 24, 1);
    title(L, 'PULSE');
  },

  angler(L) {
    const sea = 34;
    sky(L, ['#5a3a78', '#a84a7c', '#e8607a', '#ff9a5a', '#ffd98a'], sea, 7);
    orb(L, 98, 22, 4, CREAM, '#fff0a0');
    cloud(L, 58, 8, 28, '#ffb08a', '#e8788a');
    cloud(L, 134, 8, 34, '#ffb08a', '#e8788a');
    cloud(L, 12, 25, 28, '#ffc890');
    ridge(L, sea, 4, 1, '#a04a74');
    forest(L, sea + 1, 9, '#6d3566', '#a04a74', 14, [74, 118]);
    L.rect(0, sea, W, H - sea, (x, y) => pick(['#8a4a80', '#5f3c7c', '#403470', '#262a62', '#1c2050'], step((y - sea) / 4.5, x, y))).rect(
      0,
      sea,
      W,
      1,
      '#ffe0b0',
    );
    for (const [y, x, w] of [
      [36, 93, 10],
      [38, 96, 8],
      [40, 94, 6],
      [42, 97, 4],
    ])
      L.rect(x, y, w, 1, '#ffd890');
    for (let x = 0; x < W; x += 2) L.rect(x, H - 2 - Math.round(1.4 * Math.sin(x / 15) + 0.8 * Math.sin(x / 5)), 2, 4, '#2a2148');
    for (const [x, h] of [
      [10, 8],
      [14, 5],
      [106, 7],
      [110, 10],
      [132, 6],
    ])
      for (let j = 0; j < h; j++) L.set(x + ((j >> 1) & 1), H - 3 - j, j % 3 ? '#2f6a72' : '#54a08c');
    // The one that always gets away.
    stamp(
      L,
      [
        '......................AA......................',
        '.....................AAAA.....................',
        'AA..................AAAAAA....................',
        '.AA...........AAAAAAAAAAAAAAAAAAAA...........',
        '..AA.....AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA......',
        '...AAAAAAAAAAAAAAAAAAAAAAAAAAAKAKAAAwwAAA....',
        '...AAAAAAAAAAAAAAAAAAAAAAAAAAAKAKAAAwkAAAA...',
        '..AAA.BBBBAAAAAAAAAAAAAAAAAAAAKAKAAAAAAAAA...',
        '.AA......BBBBBBBBBBBBBBBBBBBBBBBBBBkwkwkwk...',
        'AA............BBBBBBBBBBBBBBBBBBBBBBBBB......',
        '......................DDDD...................',
        '.......................DD....................',
      ],
      28,
      53,
      { A: '#3f5596', B: '#7f97cc', D: '#33467c', K: '#24387c', k: INK, w: CREAM },
      false,
      '#1a1c40',
    );
    outlined(L, (T) =>
      T.rect(126, 31, 3, 23, tex.log('#7a4a3a', '#43262c'))
        .rect(145, 31, 3, 23, tex.log('#7a4a3a', '#43262c'))
        .rect(119, 29, 40, 2, '#a8683f'),
    );
    ground(L, 156, 44, 29, tex.rock('#7a4a5a', '#3a2444'), '#3a2444');
    L.rect(155, 30, 1, 26, INK).rect(120, 28, 36, 1, CREAM);
    spruce(
      L,
      192,
      30,
      [
        [21, 5],
        [17, 5],
        [13, 4],
        [9, 4],
        [5, 3],
      ],
      '#5a3a5c',
      '#c87068',
    );
    outlined(L, (T) => T.rect(150, 17, 2, 11, '#6d432c').rect(147, 17, 4, 1, '#6d432c'));
    lantern(L, 146, 20);
    L.line(121, 25, 98, 13, '#4a2f1f').line(98, 13, 88, 33, CREAM).line(88, 36, 88, 43, '#a9bfe8');
    person(L, ALEX, 126, 30, {
      sit: true,
      flip: true,
      scarf: true,
      eyes: 'closed',
      mouth: 'flat',
      hands: [
        [3, 0],
        [5, 0],
      ],
    });
    outlined(L, (T) => T.rect(87, 33, 3, 1, '#c93a35').rect(87, 34, 3, 1, CREAM));
    stamp(L, ['.ooo.o', 'oeyyoo', '.ooo.o'], 88, 46, { o: '#ffa24a', y: '#ffd98a', e: INK });
    person(L, STEVE, 172, 29, {
      flip: true,
      scarf: true,
      eyes: 'wide',
      mouth: 'o',
      hands: [
        [-5, 1],
        [6, -2],
      ],
    });
    stamp(L, ['.b.b.', '..b..', 'wwwww', 'aaaaa', 'aaaaa'], 157, 29, { b: '#7f97cc', w: CREAM, a: '#a9bfe8' });
    sleepy(L, 118, 11);
    title(L, 'ANGLER');
  },

  heknockstwice(L) {
    const fl = 47;
    const [wx, wy, ww, wh] = [101, 7, 31, 25];
    const glass = (x, y) => x >= wx && x < wx + ww && y >= wy && y < wy + wh;
    L.rect(0, 0, W, fl, tex.plank('#94603e', '#5f382a')).rect(0, 0, W, 3, '#43261f');
    for (const x of [0, 86, 196]) L.rect(x, 3, 4, fl - 3, tex.log('#7a4a2e', '#43261f'));
    L.rect(0, fl, W, H - fl, tex.plank('#7a4a33', '#3f2422')).rect(0, fl, W, 1, '#b07a50');
    pane(L, wx, wy, ww, wh, (x, y) => pick(['#101a4c', '#1c2f74', '#2c4a9c', '#4668b0'], step((y - wy) / 7, x, y)));
    spruce(
      L,
      68,
      fl,
      [
        [19, 5],
        [15, 5],
        [9, 4],
        [5, 3],
      ],
      '#2a6452',
      '#4a9474',
      null,
    );
    const room = (x, y) => !glass(x, y);
    L.light(
      (x, y) => (glass(x, y) ? [1, 1, 1] : [0.52, 0.46, 0.56]),
      [
        { x: 68, y: 38, r: 32, c: [1, 0.7, 0.4], p: 0.45, clip: room },
        { x: 170, y: 34, r: 66, c: WARM, p: 0.8, clip: room },
      ],
    );
    for (const [x, y, c] of [
      [62, 42, '#ffcf5a'],
      [68, 43, '#ff6b5a'],
      [74, 41, '#7fe0d0'],
      [65, 37, '#ff6b5a'],
      [71, 37, '#ffcf5a'],
      [68, 32, '#7fe0d0'],
    ])
      L.set(x, y, c);
    gift(L, 28, fl, 9, 7, '#c93a35', '#f0dfc0');
    gift(L, 42, fl, 7, 5, '#2f7a5b', '#e0a030');
    // He is very polite about it.
    const post = new Layer();
    post.art(
      [
        'h..h.............h..h',
        'hh.h.............h.hh',
        '.hhh...rrrrrrr...hhh.',
        '..hh..rrrrrrrrr..hh..',
        '...hhRrrrrrrrrrrhh...',
        '.....Rrrsssssrrr.....',
        '.....RreeeseeeRr.....',
        '.....RreOeseOeRr.....',
        '.....Rrsssssssrr.....',
        '.....RrskwkwksRr.....',
        '.....RrswkwkwsRr.....',
        '....RRrrsssssrrrr....',
        '..RRRrrrrccccrrrrrr..',
        '.RRRrrrrrcdccrrrrrrr.',
        '.RRRrrrrrccccrrrrrrr.',
        '.RRRrrrrrcdccrrrrrrr.',
        '.RRRrrrrrccccrrrrrrr.',
        '.RRRrrrrrcdccrrrrrrr.',
        '.RRRrrrrrccccrrrrrrr.',
        '.RRRrrrrrcdccrrrrrrr.',
        '.RRRrrrrrccccrrrrrrr.',
      ],
      106,
      11,
      { h: '#6a4a48', r: '#a02c38', R: '#6e1e2e', s: '#b99a86', e: INK, O: '#f0b45c', k: INK, w: CREAM, c: '#e0cc9c', d: '#8a6f58' },
    );
    post.outline().onto(L, glass);
    snowfall(L, 120, 21, glass);
    transom(L, wx, wy, ww);
    outlined(L, (T) => T.rect(125, 23, 4, 4, '#d0ae98').rect(125, 27, 3, 5, '#8a2434'));
    snowTop(L, wx - 1, ww + 2, wy + wh - 1, 2);
    L.text('KNOCK', 139, 12, CREAM).text('KNOCK', 145, 19, '#ffb08a');
    for (const [a, b, c, d] of [
      [134, 21, 136, 19],
      [135, 24, 137, 24],
      [134, 27, 136, 29],
    ])
      L.line(a, b, c, d, CREAM);
    table(L, 158, 38, 24, fl);
    person(L, ALEX, 151, fl, { flip: true, eyes: 'wide', mouth: 'flat' });
    person(L, STEVE, 189, fl, {
      flip: true,
      eyes: 'wide',
      mouth: 'grit',
      hands: [
        [3, 0],
        [4, 0],
      ],
    });
    mug(L, 160, 37);
    pierogi(L, 173, 37);
    outlined(L, (T) => T.rect(168, 33, 2, 4, '#f7eed8'));
    L.rect(168, 30, 1, 2, '#ffd060');
    L.rect(165, 43, 8, 4, INK).set(167, 44, '#9fe4ff').set(170, 44, '#9fe4ff');
    title(L, 'HE KNOCKS\nTWICE');
  },

  betterperspective(L) {
    const g = 47;
    sky(L, DAY, 45);
    orb(L, 188, 10, 3, CREAM, '#fff0c0');
    cloud(L, 98, 8, 25, CREAM, '#c4dcf0');
    peak(L, 60, 46, 8, 4, '#7f9cc4', '#6a86b4', 3);
    peak(L, 108, 46, 11, 4, '#8aa6cc', '#7490bc', 4);
    peak(L, 176, 46, 8, 5, '#7f9cc4', '#6a86b4', 3);
    forest(L, g + 1, 12, '#3f7480', '#5f9a9c', 13);
    ground(L, 0, W, g);
    spruce(L, 9, g + 1, [
      [19, 5],
      [15, 4],
      [11, 4],
    ]);
    // The camera follows him. He would like to know who is holding it.
    dashes(L, 121, 25, 136, 23, CREAM);
    dashes(L, 121, 27, 137, 46, CREAM);
    stamp(
      L,
      [
        'B...........B',
        'BBB.b...b.BBB',
        '.BBBbbbbbBBB.',
        '..Bbwwbwwb...',
        '...bwebewb...',
        '...bbboobb...',
        '...bcccccb...',
        '....cbcbc....',
        '....bcbcb....',
        '....o...o....',
      ],
      107,
      23,
      { b: '#a8743c', B: '#6d4229', c: '#f0dfc0', w: '#ffd060', e: INK, o: '#e0a030' },
    );
    outlined(L, (T) => T.rect(110, 24, 6, 4, '#4a5068').rect(116, 25, 2, 2, '#8a97a8').rect(111, 25, 1, 1, '#ff5a3a'));
    for (const [x, y, dx, dy] of [
      [138, 24, 1, 1],
      [166, 24, -1, 1],
      [138, 53, 1, -1],
      [166, 53, -1, -1],
    ]) {
      outlined(L, (T) => T.rect(dx > 0 ? x : x - 4, y, 5, 1, CREAM).rect(x, dy > 0 ? y : y - 4, 1, 5, CREAM));
    }
    person(L, STEVE, 151, g, {
      flip: true,
      scarf: true,
      walk: true,
      mouth: 'flat',
      eyes: 'up',
      hands: [
        [-6, -1],
        [4, 1],
      ],
    });
    stamp(L, ['......bb', '.....bb.', '....bb..', 'h..bb...', '.hbb....', '.hh.....', 'h..h....'], 155, 42, { b: '#5fd8d8', h: '#4a2f1f' });
    L.text('?', 158, 28, INK);
    outlined(L, (T) => T.rect(170, 21, 11, 8, CREAM).rect(170, 29, 11, 1, '#a9bfe8'));
    L.text('F5', 172, 23, INK);
    person(L, ALEX, 186, g, {
      flip: true,
      scarf: true,
      eyes: 'happy',
      hands: [
        [-5, 1],
        [4, -7],
      ],
    });
    husky(L, 62, g, 'stand');
    title(L, 'BETTER\nPERSPECTIVE');
  },

  deepwild(L) {
    const g = 48;
    L.rect(0, 0, W, H, tex.rock('#28528a', '#18305c'));
    ground(L, 0, W, g, tex.stone('#4f86b4', '#2f5a8c'), '#122448');
    for (let x = 0; x < W; x += 3) {
      const n = 2 + Math.floor(hash(x, 3) * 4) * (x > 85 ? 2 : 1);
      L.rect(x, 0, 3, Math.ceil(n * 0.5), (px, py, i) => (i ? '#7fbce0' : '#d8f3ff')).rect(x + 1, 0, 1, n, '#7fbce0');
    }
    const FERN = ['.a...a.', 'a.a.a.a', '..aba..', '.a.b.a.', '...b...'];
    const LEAF = ['..a....', 'a.a.a..', 'ab.ab.a', '.bab.b.', '..bbb..'];
    const MOSS = ['a..a..a', '.a.a.a.', 'bbbbbbb'];
    for (const [x, h] of [
      [68, 8],
      [73, 13],
      [78, 6],
    ])
      outlined(
        L,
        (T) => T.rect(x, g - h + 1, 3, h, (px, py, i) => ['#e8fbff', '#8ad4f4', '#4f9ccc'][i]).rect(x + 1, g - h, 1, 1, '#e8fbff'),
        '#142a50',
      );
    L.light(
      [0.62, 0.68, 0.86],
      [
        { x: 130, y: 41, r: 46, c: [1, 0.72, 0.4], p: 0.75 },
        { x: 75, y: 40, r: 30, c: [0.4, 0.8, 1], p: 0.6 },
      ],
    );
    for (const [rows, x] of [
      [FERN, 9],
      [LEAF, 21],
      [MOSS, 34],
      [FERN, 48],
      [LEAF, 176],
      [FERN, 188],
      [MOSS, 164],
    ])
      L.art(rows, x, g - rows.length + 1, { a: '#7fb4e8', b: '#4f86c8' });
    L.art(['..a.a..', 'a.www.a', '.wwbww.', 'a.www.a', '..aca..', '...c...', '.c.c.c.', '..ccc..'], 145, g - 7, {
      a: '#a8e4ff',
      w: '#f4feff',
      b: '#ffe08a',
      c: '#6ab4e0',
    });
    for (const [x, y] of [
      [141, 37],
      [154, 39],
      [150, 35],
      [156, 44],
    ])
      L.set(x, y, '#e8fbff');
    person(L, ALEX, 134, g, {
      scarf: true,
      duck: 1,
      eyes: 'happy',
      hands: [
        [-5, 1],
        [6, 0],
      ],
    });
    person(L, STEVE, 110, g, {
      scarf: true,
      eyes: 'happy',
      hands: [
        [-5, 1],
        [6, -1],
      ],
    });
    lantern(L, 117, 45);
    // One of these icicles blinks.
    outlined(L, (T) => {
      for (const [y, h, w] of [
        [0, 11, 12],
        [11, 3, 8],
        [14, 3, 6],
        [17, 2, 4],
        [19, 2, 2],
      ])
        T.rect(134 - w / 2, y, w, h, (px, py, i) => (i < w * 0.25 ? '#e8fbff' : i < w * 0.75 ? '#8ad4f4' : '#4f9ccc'));
      T.rect(125, 6, 2, 6, '#8ad4f4').rect(141, 6, 2, 6, '#4f9ccc').rect(125, 12, 1, 3, '#e8fbff').rect(142, 12, 1, 3, '#e8fbff');
    });
    L.rect(130, 4, 3, 2, INK).rect(135, 4, 3, 2, INK).set(131, 4, CREAM).set(136, 4, CREAM).rect(133, 8, 2, 1, INK);
    husky(L, 90, g, 'sit');
    L.text('!', 94, 30, CREAM);
    title(L, 'DEEPWILD', 6, 7);
  },

  foodandfestivities(L) {
    const fl = 47;
    L.rect(0, 0, W, fl, tex.plank('#b8824e', '#7f5033')).rect(0, 0, W, 3, '#5a3a28');
    L.rect(0, fl, W, H - fl, tex.plank('#8a5533', '#4f2d24')).rect(0, fl, W, 1, '#d09a60');
    for (const x of [94, 196]) L.rect(x, 3, 4, fl - 3, tex.log('#7a4a2e', '#43261f'));
    pane(L, 103, 10, 15, 11, (x, y) => (y > 16 ? '#7fa0d8' : '#4a6cb8'))();
    L.rect(126, 20, 34, 1, '#6d432c').rect(126, 21, 34, 1, '#40251f');
    outlined(L, (T) => T.rect(172, 33, 20, 14, tex.brick('#8a8494', '#5a5468')).rect(171, 31, 22, 2, '#5a5468').rect(177, 38, 10, 9, INK));
    L.rect(180, 3, 5, 28, tex.brick('#8a8494', '#5a5468'));
    L.light(
      [0.76, 0.66, 0.68],
      [
        { x: 181, y: 41, r: 74, c: WARM, p: 0.5 },
        { x: 120, y: 10, r: 60, c: [1, 0.8, 0.5], p: 0.3 },
      ],
    );
    [
      ['#e0702c', 128],
      ['#86b46c', 135],
      ['#ffcf5a', 142],
    ].forEach(([c, x]) => bottle(L, x, 20, c));
    cookie(L, 150, 20);
    lights(L, 98, 195, 4, 5);
    fire(L, 178, 46);
    outlined(L, (T) => T.rect(177, 26, 10, 5, '#4a5068').rect(176, 25, 12, 1, '#6d7690').rect(178, 24, 8, 1, '#c93a5a'));
    for (const [x, y] of [
      [180, 21],
      [181, 19],
      [184, 20],
      [183, 17],
    ])
      L.set(x, y, CREAM);
    table(L, 16, 40, 28, fl);
    bowl(L, 19, 39);
    pierogi(L, 26, 39);
    mug(L, 36, 39);
    person(L, ALEX, 163, fl, {
      eyes: 'happy',
      hands: [
        [-5, 1],
        [6, -9],
      ],
    });
    L.line(171, 30, 178, 23, '#8a5533');
    const cook = new Layer();
    person(cook, STEVE, 118, 41, {
      eyes: 'wide',
      mouth: 'o',
      hands: [
        [-5, 0],
        [6, 0],
      ],
    });
    cook.onto(L, (x, y) => y < 37);
    table(L, 110, 37, 38, fl);
    pierogi(L, 131, 36);
    pierogi(L, 140, 36);
    L.text('!', 126, 23, CREAM);
    // There were seven.
    husky(L, 66, fl, 'run', true);
    stamp(L, ['.ww', 'wsw'], 63, 45, { w: '#f7e2b0', s: '#d0a860' });
    for (const [x, y, w] of [
      [81, 40, 7],
      [83, 43, 10],
      [81, 46, 6],
    ])
      L.rect(x, y, w, 1, CREAM);
    title(L, 'FOOD &\nFESTIVITIES');
  },

  friendsandfoes(L) {
    const g = 46;
    sky(L, ['#5aa0d8', '#8cc8ec', '#c4e8f4', '#eef8f4'], 36);
    orb(L, 112, 11, 3, CREAM, '#fff4c8');
    cloud(L, 142, 10, 32, CREAM, '#c0dcec');
    peak(L, 150, 37, 9, 4, '#84b4d4', '#6a9cc4', 4);
    peak(L, 190, 37, 7, 5, '#94c0dc', '#7aa8cc', 3);
    peak(L, 85, 37, 5, 5, '#94c0dc', '#7aa8cc', 2);
    L.rect(0, 36, W, 10, (x, y) => pick(['#5ea8cc', '#3f88b8', '#2f6fa4'], step((y - 36) / 4, x, y))).rect(0, 36, W, 1, '#e8fbff');
    for (let i = 0; i < 16; i++)
      L.rect(Math.floor(hash(i, 4) * W), 38 + Math.floor(hash(i, 5) * 6), 3 + Math.floor(hash(i, 6) * 4), 1, '#a4d8ec');
    stamp(L, ['......hh', '...hhh..', '.aaaa...', 'aeaaaa..', 'bbaaaaa.'], 26, 43, { a: '#7f93b8', b: '#d8e2f0', h: CREAM, e: INK }, true);
    ground(L, 0, W, g, tex.stone('#a4d4ec', '#78b0d4'), '#4a86b4');
    const penguin = ['.kkkk..', '.kwkwk.', '.kekek.', '.kkoow.', 'kkwwwk.', 'kkwwwk.', '.kwwwk.', '..o.o..'];
    [84, 94, 104, 114, 124, 134].forEach((x, i) =>
      stamp(L, i === 3 ? penguin.filter((_, r) => r !== 5 && r !== 0) : penguin, x, g + (i % 2), {
        k: '#262a40',
        w: CREAM,
        e: INK,
        o: '#f08a30',
      }),
    );
    // The last one in the queue is not a penguin.
    stamp(
      L,
      [
        '..kkkkkkkkkk..',
        '..kwwwwwwwwk..',
        '..kwRRwwRRww..',
        '..kwRewwRewwoo',
        '..ssbbbbbbbw..',
        '..sswEwEwEww..',
        '..sswwwwwwww..',
        '.kswwwwwwwwwk.',
        'kksswwwwwwwwkk',
        'kksswwwwwwwwkk',
        'k.sswwwwwwww.k',
        '..sswwwwwwww..',
        '..sswwwwwwww..',
        '...ooo..ooo...',
      ],
      66,
      g,
      { k: '#262a40', w: CREAM, s: '#a9bfe8', R: INK, e: '#ff4a3a', E: INK, b: '#8a5533', o: '#f08a30' },
    );
    person(L, STEVE, 163, g, {
      flip: true,
      scarf: true,
      eyes: 'happy',
      hands: [
        [-5, 1],
        [7, -1],
      ],
    });
    stamp(L, ['.bb.b', 'ebbbb', '.bb.b'], 150, 42, { b: '#e8788a', e: INK });
    outlined(L, (T) =>
      T.rect(171, 42, 5, 4, '#8a97a8').rect(171, 42, 5, 1, '#cfd6e2').rect(172, 40, 1, 2, '#e8788a').rect(174, 41, 1, 1, '#7f97cc'),
    );
    person(L, ALEX, 187, g, {
      flip: true,
      scarf: true,
      eyes: 'wide',
      mouth: 'flat',
      hands: [
        [-5, 1],
        [5, -3],
      ],
    });
    L.text('5...6...', 157, 15, '#24387c').text('7?', 184, 23, '#c93a35');
    snowfall(L, 24, 3, (x, y) => y < 44 && x > 74);
    title(L, 'FRIENDS\n& FOES');
  },

  frostui(L) {
    const fl = 47;
    const [wx, wy, ww, wh] = [103, 5, 87, 38];
    const glass = (x, y) => x >= wx && x < wx + ww && y >= wy && y < wy + wh;
    L.rect(0, 0, W, fl, tex.plank('#94603e', '#5f382a')).rect(0, 0, W, 3, '#43261f');
    L.rect(0, fl, W, H - fl, tex.plank('#7a4a33', '#3f2422')).rect(0, fl, W, 1, '#b07a50');
    for (const x of [88, 196]) L.rect(x, 3, 4, fl - 3, tex.log('#7a4a2e', '#43261f'));
    pane(L, wx, wy, ww, wh, (x, y) => pick(['#2a478e', '#3f64ac', '#5a86c4', '#84b0dc'], step((y - wy) / 9, x, y)));
    L.light(
      (x, y) => (glass(x, y) ? [1, 1, 1] : [0.68, 0.58, 0.64]),
      [{ x: 22, y: 38, r: 64, c: WARM, p: 0.6, clip: (x, y) => !glass(x, y) }],
    );
    outlined(L, (T) => T.rect(50, 22, 23, 15, '#a8703f').rect(52, 24, 19, 11, (x, y) => (y > 32 ? CREAM : y > 28 ? '#e88c94' : '#8a5a9c')));
    for (const [cx, n] of [
      [57, 4],
      [65, 6],
    ])
      for (let r = 0; r < n; r++) L.rect(cx - r, 33 - n + r, r * 2 + 1, 1, r < 2 ? CREAM : '#4a3f7c');
    L.rect(60, 25, 2, 2, CREAM);
    outlined(L, (T) =>
      T.rect(12, 42, 20, 2, '#a8703f').rect(14, 44, 2, 3, '#6d4229').rect(28, 44, 2, 3, '#6d4229').rect(25, 38, 2, 4, '#f7eed8'),
    );
    L.rect(25, 35, 1, 2, '#ffd060');
    mug(L, 16, 41);
    // Frost creeps in from the frame.
    const FROST = [
      'wwwwwwwwwwwww',
      'wwwwawwwaww.a',
      'wwawwaaw.a...',
      'wwwaw.a..a...',
      'wawwa........',
      'wwaw.a.......',
      'wwa..........',
      'waw.a........',
      'wa...........',
      'w.a..........',
      'w............',
      'a............',
    ];
    const corner = (x, y, dx, dy, n = 12) =>
      FROST.slice(0, n).forEach((row, j) =>
        [...row].forEach(
          (ch, i) => ch !== '.' && glass(x + i * dx, y + j * dy) && L.set(x + i * dx, y + j * dy, ch === 'w' ? '#eaf8ff' : '#b4d8f4'),
        ),
      );
    corner(wx, wy, 1, 1);
    corner(wx + ww - 1, wy, -1, 1);
    corner(wx, wy + wh - 1, 1, -1, 7);
    corner(wx + ww - 1, wy + wh - 1, -1, -1, 7);
    const button = (x, y, label, c) => {
      outlined(L, (T) => T.rect(x, y, 37, 7, c), '#1c2f74');
      L.rect(x, y + 6, 37, 1, '#7f97cc').text(label, x + Math.round((37 - textWidth(label)) / 2), y + 1, '#1c2f74');
    };
    button(126, 8, 'PLAY', '#d8eefa');
    for (const y of [19, 27]) dashes(L, 125, y, 135, y, CREAM);
    dashes(L, 125, 19, 125, 27, CREAM);
    button(126, 32, 'OPTIONS', '#d8eefa');
    // She is moving the other button by hand.
    button(136, 20, 'MODS', '#ffd98a');
    for (const [x, y] of [
      [134, 18],
      [173, 18],
      [134, 27],
      [173, 27],
    ])
      outlined(L, (T) => T.rect(x, y, 2, 2, CREAM));
    outlined(L, (T) => T.rect(175, 39, 16, 2, '#a8703f').rect(177, 41, 2, 6, '#6d4229').rect(187, 41, 2, 6, '#6d4229'));
    person(L, ALEX, 184, 39, {
      flip: true,
      hands: [
        [-5, 1],
        [6, -6],
      ],
    });
    person(L, STEVE, 110, fl, {
      eyes: 'happy',
      hands: [
        [-5, 1],
        [6, -4],
      ],
    });
    L.art(['w.w.w', '.www.', 'wwwww', '.www.', 'w.w.w'], 118, 31, { w: CREAM });
    husky(L, 78, fl, 'sit');
    title(L, 'FROST UI');
  },

  furnitureanddecor(L) {
    const [hx, hw, fl] = [107, 90, 46];
    const inside = (x, y) => x >= hx && x < hx + hw && y >= 12 && y < fl + 2;
    sky(L, ['#38509c', '#6a78bc', '#b08cb8', '#f0b0a0'], 47);
    ridge(L, 46, 5, 5, '#6a6aa8');
    forest(L, 49, 14, '#3c4a84', '#6a78b0', 14, [56, 100]);
    ground(L, 0, W, 48, tex.dirt('#6e4a50', '#43303f'), '#1a1428');
    cabin(L, hx, hw, fl, 12);
    L.rect(hx, 23, 4, fl - 23, '#c08a9c');
    hearth(L, 171, fl);
    L.rect(124, 45, 34, 1, '#2f7a5b');
    L.light((x, y) => (inside(x, y) ? [0.68, 0.58, 0.62] : [0.94, 0.92, 1]), [{ x: 180, y: 41, r: 76, c: WARM, p: 0.62, clip: inside }]);
    roof(L, hx, hw, 9);
    chimney(L, 176, 7);
    fire(L, 176, fl - 1);
    spruce(
      L,
      158,
      fl,
      [
        [17, 5],
        [13, 5],
        [9, 4],
        [5, 3],
      ],
      '#2a6452',
      '#4a9474',
      null,
    );
    for (const [x, y, c] of [
      [152, 41, '#ffcf5a'],
      [158, 42, '#ff6b5a'],
      [163, 40, '#7fe0d0'],
      [155, 36, '#ff6b5a'],
      [161, 36, '#ffcf5a'],
      [158, 31, '#7fe0d0'],
    ])
      L.set(x, y, c);
    L.art(['.y.', 'yyy', '.y.'], 156, 25, { y: '#ffd060' });
    lights(L, 112, 192, 13, 5);
    // It fitted in the plan.
    outlined(L, (T) => {
      for (let x = 0; x < 26; x++) {
        const y = 29 + (x >> 3);
        if (x < 3 || x > 22) T.rect(96 + x, y + 3, 1, 7, '#8f2430').rect(96 + x, y + 3, 1, 1, '#c93a35');
        else
          T.rect(96 + x, y, 1, 5, x === 12 ? '#8f2430' : '#c93a35')
            .rect(96 + x, y + 5, 1, 2, '#e0605a')
            .rect(96 + x, y + 7, 1, 3, '#8f2430');
        if (x === 1 || x === 24) T.rect(96 + x, y + 10, 1, 1, '#40251f');
      }
    });
    L.rect(hx - 1, 21, 6, 2, '#8a5533').rect(hx - 1, 23, 6, 1, '#43261f');
    for (const [a, b, c, d] of [
      [104, 20, 102, 18],
      [108, 19, 108, 17],
      [113, 20, 115, 18],
    ])
      L.line(a, b, c, d, CREAM);
    person(L, STEVE, 89, 48, {
      scarf: true,
      lean: 1,
      eyes: 'closed',
      mouth: 'grit',
      hands: [
        [6, -2],
        [6, 0],
      ],
    });
    L.set(81, 32, '#9fe4ff').set(80, 35, '#9fe4ff');
    person(L, ALEX, 130, fl, {
      flip: true,
      eyes: 'wide',
      mouth: 'flat',
      hands: [
        [-5, 1],
        [5, 0],
      ],
    });
    L.text('LEFT A BIT', 117, 22, CREAM);
    outlined(L, (T) => T.rect(12, 40, 1, 8, '#8a5533').rect(12, 44, 6, 1, '#a8703f').rect(17, 45, 1, 3, '#8a5533'));
    outlined(L, (T) => T.rect(27, 39, 1, 8, '#d08a50').rect(26, 47, 3, 1, '#a86a24').rect(25, 35, 5, 4, '#ffd98a'));
    gift(L, 38, 48, 9, 7, '#4a7fc0', '#f0dfc0');
    husky(L, 58, 48, 'sit');
    title(L, 'FURNITURE\n& DECOR');
  },

  hydroflow(L) {
    sky(L, ['#2c5c8e', '#5590bb', '#98c6d8', '#e6f1e4'], 40);
    orb(L, 104, 20, 4, CREAM, '#fff0c0');
    cloud(L, 86, 8, 26, '#dbe8f2', '#a5bfd8');
    cloud(L, 124, 14, 20, '#dbe8f2', '#a5bfd8');
    peak(L, 52, 42, 8, 4, '#7fa3c4', '#6488b0', 4);
    peak(L, 20, 42, 6, 5, '#7fa3c4', '#6488b0', 3);
    // A river leaves the valley over the edge.
    L.rect(158, 19, 42, 37, tex.rock('#66708a', '#444c68'));
    L.rect(154, 30, 4, 26, tex.rock('#566079', '#3a4260'));
    snowTop(L, 156, 44, 17, 3);
    snowTop(L, 153, 5, 28, 2);
    spruce(L, 194, 18, [[11, 4], [9, 4], [5, 4]]);
    spruce(L, 162, 18, [[9, 4], [7, 3], [3, 3]]);
    L.rect(171, 16, 14, 40, (x, y, i) => {
      const long = hash(x, (y + Math.floor(hash(x, 5) * 9)) >> 2, 9);
      return i === 0 || i === 13 ? '#3f8fb8' : long > 0.68 ? CREAM : long > 0.34 ? '#a8e0ee' : '#5cb8d4';
    });
    L.rect(171, 15, 14, 2, '#a8e0ee').rect(173, 15, 5, 1, CREAM);
    // Three waves, each with a narrow crest and a wide trough.
    const wave = (x, base, high, long, from) => base - Math.round(high * Math.exp(2 * (Math.cos(((x - from) * 2 * Math.PI) / long) - 1)));
    const sea = (base, high, long, from, [lit, body, deep]) => {
      for (let x = 0; x < W; x++) {
        const y = wave(x, base, high, long, from);
        const rise = base - y;
        const front = wave(x + 2, base, high, long, from) > y;
        for (let j = y; j < H; j++) {
          const d = j - y;
          const c = d < 1 + (rise > high * 0.55 ? 1 : 0) ? CREAM : d < 3 && rise > 2 ? lit : step((d + (front ? 4 : 0)) / 8, x, j) > 0 ? deep : body;
          L.set(x, j, c);
        }
      }
    };
    sea(42, 5, 62, 30, ['#86cfd8', '#3f8fb0', '#2f6f98']);
    const ride = 118;
    sea(47, 15, 104, ride, ['#7fe0d8', '#2fa0b4', '#1f6f98']);
    // The crest breaks and runs down ahead of the boat.
    for (const [x, y, w] of [[130, 37, 5], [133, 39, 6], [137, 41, 6], [126, 35, 4], [141, 43, 5]]) L.rect(x, y, w, 2, CREAM).rect(x + 1, y + 2, w - 2, 1, '#a8e0ee');
    for (let k = 0; k < 26; k++) L.set(130 + Math.floor(hash(k, 61) * 22), 26 + Math.floor(hash(k, 62) * 14), k % 3 ? CREAM : '#a8e0ee');
    // Where the fall meets the sea.
    for (let k = 0; k < 15; k++) {
      const x = 164 + Math.floor(hash(k, 63) * 26);
      L.rect(x, 42 + Math.floor(hash(k, 64) * 4), 4, 3, k % 3 ? CREAM : '#cfeef4');
    }
    // He has never had this much fun. She has had enough, and the dog steers.
    person(L, ALEX, 106, 31, { sit: true, scarf: true, eyes: 'wide', mouth: 'grit', hands: [[-5, 2], [4, 2]] });
    person(L, STEVE, 121, 31, { sit: true, scarf: true, eyes: 'happy', mouth: 'o', hands: [[-8, -6], [6, -6]] });
    husky(L, 130, 29, 'sit');
    outlined(L, (T) =>
      T.rect(98, 30, 42, 2, '#c08a55')
        .rect(99, 32, 39, 2, '#a8703f')
        .rect(102, 34, 33, 2, '#8a5533')
        .rect(139, 28, 2, 3, '#c08a55')
        .rect(97, 29, 2, 2, '#c08a55'),
    );
    L.rect(104, 35, 24, 1, CREAM).rect(100, 36, 14, 1, '#7fe0d8');
    sea(56, 7, 74, 62, ['#a8f0e0', '#48bcc4', '#2f8fae']);
    title(L, 'HYDROFLOW');
  },
  lifeline(L) {
    const g = 46;
    sky(L, ['#5a78b4', '#86a0cc', '#b8c8e0', '#e4e4ec'], 45);
    peak(L, 186, 47, 14, 4, '#6a7eac', '#566a9a', 3);
    peak(L, 100, 47, 9, 5, '#8a9cc4', '#7488b4', 3);
    peak(L, 45, 47, 8, 5, '#8a9cc4', '#7488b4', 4);
    forest(L, g + 1, 6, '#4a6690', '#7088b0', 14, [108, 200]);
    ground(L, 0, W, g);
    spruce(L, 8, g + 1, [
      [21, 5],
      [17, 5],
      [13, 4],
      [9, 4],
      [5, 3],
    ]);
    for (let x = 90; x < W; x++) {
      const y = Math.round(47 - 14 * Math.exp(-(((x - 134) / 17) ** 2)) - 6 * Math.exp(-(((x - 164) / 16) ** 2)));
      for (let j = y; j < 49; j++) L.set(x, j, j - y < 2 ? CREAM : j - y > 7 ? '#a9bfe8' : '#dce8f8');
    }
    // Someone found the deep snow.
    stamp(L, ['s.s.s', 's.s.s', 'sssss', '.sss.', '.sSs.', '.ttt.', '.tTt.'], 132, 34, {
      s: STEVE.skin,
      S: STEVE.shade,
      t: STEVE.top,
      T: STEVE.top2,
    });
    L.rect(129, 33, 11, 2, CREAM);
    heart(L, 132, 23);
    for (const [a, b, c, d] of [
      [127, 21, 129, 21],
      [140, 21, 142, 21],
      [134, 14, 134, 15],
    ])
      L.line(a, b, c, d, CREAM);
    husky(L, 147, 40, 'run', true);
    for (let i = 0; i < 12; i++) L.set(160 + hash(i, 1) * 13, 33 + hash(i, 2) * 7 - hash(i, 1) * 5, CREAM);
    person(L, ALEX, 102, g, {
      scarf: true,
      walk: true,
      lean: 1,
      eyes: 'wide',
      mouth: 'o',
      hands: [
        [-4, -1],
        [6, 0],
      ],
    });
    outlined(L, (T) => T.line(99, 45, 113, 41, '#8a5533').rect(113, 39, 4, 4, '#8a97a8'));
    stamp(L, ['.ggggg.', 'RrrrrrR', 'RrrwrrR', 'RrwwwrR', 'RrrwrrR', 'RrrrrrR'], 89, 43, {
      g: '#2f7a5b',
      r: '#c93a35',
      w: CREAM,
      R: '#8f2430',
    });
    // The locator bar points the way.
    outlined(L, (T) => T.rect(148, 6, 46, 3, '#4a5068').rect(148, 6, 46, 1, '#7f8ca4'));
    heart(L, 155, 10);
    L.rect(184, 6, 2, 3, '#ffd060');
    snowfall(L, 34, 9);
    title(L, 'LIFELINE');
  },

  sightline(L) {
    const g = 47;
    sky(L, ['#58a4dc', '#8cc8ec', '#c0e4f0', '#f0f4e0'], 46);
    cloud(L, 107, 23, 23, CREAM, '#c4dcec');
    cloud(L, 8, 27, 26, CREAM, '#c4dcec');
    peak(L, 32, 48, 7, 5, '#86a8cc', '#6f92bc', 3);
    peak(L, 126, 48, 8, 5, '#86a8cc', '#6f92bc', 3);
    forest(L, g + 1, 22, '#4a8088', '#6fa8a4', 13);
    ground(L, 0, W, g);
    outlined(L, (T) => T.rect(84, 42, 22, 6, tex.log('#8a5533', '#5a3425')).rect(103, 42, 4, 6, '#d09a60').rect(104, 44, 2, 2, '#8a5533'));
    L.rect(84, 41, 22, 1, CREAM);
    // It says it is a bush.
    outlined(L, (T) => {
      T.rect(152, 45, 4, 3, '#4fae4a').rect(158, 45, 4, 3, '#4fae4a');
      T.rect(149, 31, 16, 14, (x, y, i, j) => (i === 0 || i === 15 || j === 13 ? '#4a9474' : '#2a6452'))
        .rect(151, 27, 12, 4, (x, y, i) => (i === 0 || i === 11 ? '#4a9474' : '#2a6452'))
        .rect(151, 26, 12, 1, CREAM)
        .rect(149, 30, 2, 1, CREAM)
        .rect(163, 30, 2, 1, CREAM);
      T.rect(153, 33, 8, 8, '#5fbe54');
    });
    for (const [x, y] of [
      [153, 29],
      [156, 30],
      [160, 28],
      [150, 34],
      [150, 40],
      [163, 33],
      [162, 38],
      [164, 42],
      [151, 43],
      [157, 43],
    ])
      L.set(x, y, '#4a9474');
    L.art(['........', 'aa....aa', 'aa....aa', '...aa...', '..aaaa..', '..aaaa..', '..a..a..'], 153, 33, { a: INK });
    dashes(L, 111, 36, 146, 38, CREAM, 2, 3);
    for (const [x, y, dx, dy] of [
      [147, 29, 1, 1],
      [166, 29, -1, 1],
      [147, 44, 1, -1],
      [166, 44, -1, -1],
    ])
      L.rect(dx > 0 ? x : x - 2, y, 3, 1, CREAM).rect(x, dy > 0 ? y : y - 2, 1, 3, CREAM);
    outlined(L, (T) => T.rect(147, 5, 47, 17, '#6a5a94').rect(148, 6, 45, 15, '#241c34'));
    L.text('CREEPER', 151, 8, CREAM).text('20/20', 159, 15, '#d6bfa4');
    L.art(['.a.a.', 'aaaaa', 'aaaaa', '.aaa.', '..a..'], 151, 15, { a: '#e0405a' });
    person(L, STEVE, 96, 42, {
      scarf: true,
      eyes: 'closed',
      mouth: 'flat',
      hands: [
        [4, 0],
        [6, -3],
      ],
    });
    outlined(L, (T) => T.rect(101, 34, 4, 2, '#d08a50').rect(105, 33, 3, 4, '#e8bc68').rect(108, 33, 1, 4, '#a86a24'));
    outlined(L, (T) => T.rect(172, 46, 26, 2, (x, y) => (((x >> 1) + y) & 1 ? '#c93a35' : CREAM)));
    person(L, ALEX, 186, 47, {
      flip: true,
      scarf: true,
      sit: true,
      eyes: 'happy',
      hands: [
        [3, 0],
        [5, 0],
      ],
    });
    mug(L, 177, 43);
    husky(L, 62, g, 'stand');
    L.text('!', 71, 32, INK);
    title(L, 'SIGHTLINE');
  },

  skyreach(L) {
    sky(L, ['#2f5c9c', '#5a94c0', '#a8c4b8', '#ffd890', '#ffb068'], 45, 8);
    const [sx, sy] = [113, 29];
    L.each((x, y) => {
      if (y > 43 || !((x + y) & 1)) return;
      const d = Math.hypot(x - sx, y - sy);
      if (Math.sin(Math.atan2(y - sy, x - sx) * 9 + 0.6) > 0.35 && d > 13 && d < 46) L.set(x, y, '#fff0c0', 0.6);
    });
    orb(L, sx, sy, 5, CREAM, '#fff4c0');
    cloud(L, 130, 9, 46, '#ffe4c0', '#e8a890');
    cloud(L, 58, 24, 28, '#ffe4c0', '#e8a890');
    cloud(L, 166, 21, 36, '#ffd8b0', '#e09a88');
    peak(L, 26, 48, 8, 5, '#6a7ca8', '#546894', 3);
    peak(L, 72, 48, 6, 6, '#7f8cb0', '#6a7ca8', 2);
    peak(L, 194, 48, 11, 5, '#6a7ca8', '#546894', 4);
    L.rect(0, 44, W, H, (x, y) => pick(['#e8b088', '#a89aa8', '#5a84a8', '#3a6490'], step((y - 44) / 3, x, y))).rect(
      0,
      44,
      W,
      1,
      '#fff0c0',
    );
    for (const [y, x, w] of [
      [46, 106, 14],
      [48, 109, 11],
      [50, 107, 10],
      [52, 110, 7],
      [54, 109, 5],
    ])
      L.rect(x, y, w, 1, '#fff0c0');
    forest(L, 46, 31, '#3a5478', '#6a7c98', 9, [76, 200]);
    ground(L, 0, 50, 50, tex.dirt('#6e4a50', '#43303f'), '#1a1428');
    spruce(
      L,
      13,
      51,
      [
        [19, 5],
        [15, 5],
        [11, 4],
        [7, 3],
      ],
      '#2a5058',
      '#d09868',
    );
    spruce(
      L,
      36,
      51,
      [
        [13, 5],
        [9, 4],
        [5, 3],
      ],
      '#2a5058',
      '#d09868',
    );
    // The best seats in the valley.
    for (let r = 0; r < 8; r++)
      L.rect(131 - r * 3, 40 + r * 2, W, 2, tex.plank('#8a4c58', '#5a3040')).rect(131 - r * 3, 40 + r * 2, 3, 1, '#ffe4c0');
    snowTop(L, 130, W - 130, 38, 2, CREAM, '#e8b8a8');
    outlined(L, (T) => T.rect(184, 28, 8, 11, tex.brick('#a85a50', '#5a3040')));
    snowTop(L, 183, 10, 27, 1, CREAM, '#e8b8a8');
    for (let i = 0; i < 5; i++) L.rect(187 - i * 2, 23 - i * 4, 3, 2, '#e8d8d0');
    person(L, STEVE, 144, 41, { back: true, scarf: true });
    husky(L, 151, 39, 'sit', true);
    person(L, ALEX, 167, 41, { back: true, scarf: true });
    mug(L, 175, 38);
    for (const [x, y] of [
      [88, 12],
      [94, 15],
      [84, 16],
    ])
      L.set(x, y, '#2f3c64')
        .set(x + 1, y + 1, '#2f3c64')
        .set(x + 2, y, '#2f3c64');
    title(L, 'SKYREACH');
  },

  snowbound(L) {
    const g = 46;
    sky(L, ['#20265c', '#3f3f84', '#8a5a9c', '#e88c94'], 46);
    stars(L, 24, 20, 8);
    orb(L, 178, 12, 3, CREAM, '#c8b0ff');
    peak(L, 100, 47, 9, 5, '#5a4c8c', '#4a3f7c', 4);
    peak(L, 160, 47, 7, 6, '#5a4c8c', '#4a3f7c', 3);
    forest(L, g + 1, 41, '#2c2c64', '#4a3f7c', 14);
    ground(L, 0, W, g, tex.dirt('#54405c', '#352a44'), '#141028');
    spruce(
      L,
      6,
      g + 1,
      [
        [21, 5],
        [17, 5],
        [13, 4],
        [9, 4],
        [5, 3],
      ],
      '#1f3c5c',
      '#4a6c94',
    );
    L.rect(66, 49, 42, 1, '#7f97cc');
    // Four dogs, one sled, one passenger too few.
    L.line(122, 40, 192, 41, '#c93a35');
    outlined(L, (T) => {
      T.rect(103, 37, 17, 3, '#a8703f').rect(102, 29, 2, 11, '#6d4229').rect(100, 29, 3, 2, '#8a5533');
      T.rect(105, 40, 1, 4, '#8a5533')
        .rect(116, 40, 1, 4, '#8a5533')
        .rect(100, 44, 22, 2, '#a8703f')
        .rect(121, 42, 2, 3, '#a8703f')
        .rect(106, 34, 12, 3, '#c93a35');
    });
    person(L, ALEX, 112, 37, {
      sit: true,
      scarf: true,
      eyes: 'happy',
      hands: [
        [4, -1],
        [6, -1],
      ],
    });
    lantern(L, 121, 39);
    [128, 145, 162, 179].forEach((x, i) => husky(L, x, g + (i % 2), 'run'));
    for (let i = 0; i < 14; i++) L.set(84 + hash(i, 1) * 15, 39 + hash(i, 2) * 6, i % 3 ? CREAM : '#a9bfe8');
    outlined(L, (T) =>
      T.rect(56, 37, 2, 5, STEVE.legs).rect(61, 36, 2, 6, STEVE.legs).rect(56, 36, 3, 1, STEVE.boot).rect(61, 35, 3, 1, STEVE.boot),
    );
    for (let x = 48; x < 72; x++) {
      const y = Math.round(47 - 7 * Math.exp(-(((x - 60) / 6) ** 2)));
      L.rect(x, y, 1, 48 - y, (px, py) => (py - y < 2 ? CREAM : '#a9bfe8'));
    }
    outlined(L, (T) => T.rect(73, 45, 6, 1, STEVE.scarf).rect(75, 45, 1, 1, STEVE.scarf2));
    stamp(
      L,
      [
        '......h.h.h.h',
        '......hhh.hhh',
        '........h.h..',
        '.......bbbb..',
        '......bbbebb.',
        '.......bbbccn',
        'cbbbbbbbbcc..',
        'bbbBbbbbbc...',
        'bbbbbbBbb....',
        '.bcccccbb....',
        '.b.b..b.b....',
        '.b.b..b.b....',
        '.B.B..B.B....',
      ],
      28,
      47,
      { h: '#d0b088', b: '#a06a44', B: '#5a3a28', c: '#f0dfc0', e: INK, n: INK },
    );
    snowfall(L, 40, 5);
    title(L, 'SNOWBOUND');
  },

  toysandgadgets(L) {
    const g = 47;
    sky(L, ['#4a94d4', '#7cbce8', '#b4dcf0', '#ecf4ec'], 46);
    cloud(L, 124, 7, 20, CREAM, '#c4dcec');
    peak(L, 86, 48, 8, 5, '#86a8cc', '#6f92bc', 4);
    forest(L, g + 1, 52, '#4a8088', '#6fa8a4', 13);
    ground(L, 0, W, g);
    outlined(L, (T) => T.rect(20, 47, 58, 3, '#9fd8f0'));
    L.rect(24, 48, 14, 1, CREAM).rect(54, 48, 10, 1, CREAM);
    // A house has more hooks than a tree.
    L.rect(153, 24, 47, 24, tex.plank('#b07a48', '#7a4b2f')).rect(153, 24, 4, 24, tex.log('#7a4a2e', '#43261f'));
    pane(L, 163, 30, 13, 9, '#ffd98a')();
    outlined(L, (T) => T.rect(185, 33, 9, 15, '#8a5533').rect(187, 35, 5, 4, '#6d4229').rect(192, 41, 1, 1, '#ffd060'));
    roof(L, 153, 60, 21);
    outlined(L, (T) => {
      for (let y = 0; y < 10; y++) T.rect(161 + (y >> 1), 9 + y, 8, 1, (x, py, i) => tex.brick('#a85448', '#6a3038')(i, y));
    });
    for (const [x, y] of [
      [153, 14],
      [149, 19],
      [146, 26],
    ])
      outlined(L, (T) => T.rect(x, y, 2, 2, '#a85448'));
    L.line(132, 35, 158, 11, '#f0dfc0');
    outlined(L, (T) => T.rect(157, 10, 3, 1, '#b9c4c8').rect(159, 9, 1, 3, '#b9c4c8'));
    person(L, STEVE, 126, 46, {
      scarf: true,
      eyes: 'wide',
      mouth: 'grit',
      walk: true,
      hands: [
        [-6, -1],
        [5, -5],
      ],
    });
    outlined(L, (T) => T.rect(131, 34, 3, 3, '#4a5068'));
    for (const [a, b, c, d] of [
      [116, 37, 113, 39],
      [116, 41, 113, 44],
    ])
      L.line(a, b, c, d, CREAM);
    // Alex reads the manual, so she has a glider.
    outlined(L, (T) => {
      for (let i = 0; i < 24; i++) T.rect(93 + i, 11 + Math.floor(Math.abs(i - 11.5) / 4), 1, 3, (i >> 2) & 1 ? CREAM : '#c93a35');
    });
    L.rect(98, 15, 1, 6, '#6d4229').rect(111, 15, 1, 6, '#6d4229');
    person(L, ALEX, 105, 35, {
      eyes: 'happy',
      scarf: true,
      hands: [
        [-8, -9],
        [6, -9],
      ],
    });
    husky(L, 42, g, 'stand');
    for (const [x, y, w] of [
      [27, 40, 9],
      [23, 43, 11],
      [28, 46, 7],
    ])
      L.rect(x, y, w, 1, CREAM);
    title(L, 'TOYS &\nGADGETS');
  },

  trailbound(L) {
    const g = 48;
    L.rect(0, 0, W, H, tex.rock('#6a6070', '#464052'));
    for (let x = 0; x < W; x += 4) L.rect(x, 0, 4, 2 + Math.floor(hash(x, 5) * 3), '#2c2636');
    L.rect(0, g, W, H - g, (x, y) => (y > g + 3 ? '#2c2636' : tex.stone('#7a7084', '#4f485c')(x, y))).rect(0, g, W, 1, '#a89cb0');
    L.light(
      [0.62, 0.58, 0.72],
      [
        { x: 170, y: 42, r: 66, c: WARM, p: 0.8 },
        { x: 108, y: 40, r: 40, c: [1, 0.78, 0.45], p: 0.55 },
      ],
    );
    const chalk = (c, ...points) => points.slice(1).forEach(([x, y], i) => L.line(...points[i], x, y, c));
    const arrow = (x, y, dir, c = '#f4efe2') => {
      chalk(c, [x, y], [x + 9 * dir, y]);
      chalk(c, [x + 6 * dir, y - 3], [x + 9 * dir, y], [x + 6 * dir, y + 3]);
    };
    // Every arrow was drawn by the same person, on the same lap.
    arrow(92, 11, 1);
    arrow(127, 11, 1, '#ffd870');
    arrow(167, 11, 1);
    chalk('#f4efe2', [184, 11], [190, 14], [190, 20]);
    chalk('#f4efe2', [187, 17], [190, 20], [193, 17]);
    arrow(146, 24, -1, '#8fd0f0');
    arrow(106, 24, -1);
    arrow(70, 24, -1, '#ffa0a0');
    chalk('#f4efe2', [12, 23], [9, 27], [9, 34]);
    chalk('#f4efe2', [6, 31], [9, 34], [12, 31]);
    arrow(16, 41, 1, '#ffd870');
    L.text('EXIT', 107, 9, '#f4efe2').text('EXIT', 149, 22, '#8fd0f0').text('EXIT?', 74, 22, '#ffa0a0');
    chalk('#8fd0a0', [33, 34], [33, 27], [38, 22], [43, 27], [43, 34], [33, 34]);
    chalk('#8fd0a0', [37, 34], [37, 30], [39, 30], [39, 34]);
    heart(L, 48, 33, '#e08090', '#ffc0c8');
    stamp(L, ['.gggg', 'gGGgg', 'ggggg', 'gyyGg', 'gyyGg', '.gggg'], 92, 45, { g: '#4a7a4a', G: '#335a38', y: '#d09a40' });
    person(L, STEVE, 103, g, {
      eyes: 'wide',
      mouth: 'flat',
      hands: [
        [-5, 1],
        [6, -1],
      ],
    });
    lantern(L, 110, 45);
    L.text('?', 111, 29, CREAM);
    for (let i = 0; i < 5; i++) L.rect(50 + i * 8, 49 + (i % 2), 2, 1, '#38324a');
    campfire(L, 162, g);
    outlined(L, (T) => T.rect(178, 44, 17, 4, tex.log('#8a5533', '#5a3425')));
    person(L, ALEX, 186, 45, {
      flip: true,
      sit: true,
      eyes: 'happy',
      hands: [
        [4, 0],
        [6, 0],
      ],
    });
    L.line(178, 40, 171, 37, '#8a5533');
    outlined(L, (T) => T.rect(169, 36, 2, 2, CREAM));
    L.text('LAP 4?', 173, 25, CREAM);
    husky(L, 143, g, 'sleep');
    title(L, 'TRAILBOUND');
  },

  voxtrail(L) {
    const g = 47;
    sky(L, NIGHT, 50);
    stars(L, 40, 30, 56);
    forest(L, g + 1, 61, '#161d52', '#2c4590', 13, [134, 200]);
    // Everyone sleeps at this hour. Everyone.
    for (let r = 0; r < 19; r++) {
      const half = 10 + Math.floor(r / 2) * 3;
      L.rect(172 - half, 10 + r * 2, half * 2, 2, (x, y) =>
        r < 3 || (r === 3 && (x >> 1) & 1) ? (x < 175 ? CREAM : '#a9bfe8') : tex.rock(x < 178 ? '#4f5fa0' : '#3a4684', '#2c3670')(x, y),
      );
    }
    for (const x of [161, 176]) {
      outlined(L, (T) => T.rect(x, 25, 7, 5, CREAM));
      L.rect(x, 25, 7, 2, '#3a4684').rect(x, 27, 3, 3, INK);
    }
    L.rect(160, 21, 7, 1, INK).rect(159, 22, 2, 1, INK).rect(177, 21, 7, 1, INK).rect(183, 22, 2, 1, INK);
    outlined(L, (T) => T.rect(168, 35, 9, 3, '#241c44').rect(169, 35, 2, 1, CREAM).rect(174, 35, 2, 1, CREAM));
    ground(L, 0, W, g, tex.dirt('#5c4152', '#38283f'), '#120f22');
    spruce(
      L,
      8,
      g + 1,
      [
        [21, 5],
        [17, 5],
        [13, 4],
        [9, 4],
        [5, 3],
      ],
      '#17394a',
      '#2f6673',
    );
    outlined(L, (T) => T.rect(52, 43, 19, 4, tex.log('#8a5533', '#5a3425')));
    L.light([0.9, 0.9, 1], [{ x: 82, y: 41, r: 40, c: WARM, p: 0.7 }]);
    [
      [8, '#fff0c0'],
      [15, '#ffd98a'],
      [22, '#ffa24a'],
      [29, '#e07a38'],
      [36, '#a86a24'],
    ].forEach(([r, c], n) => {
      for (let y = -r; y <= r; y++) {
        const i = Math.round(Math.sqrt(Math.max(0, r * r - y * y)));
        if (Math.abs(y) > r * 0.6 || 37 + y > 46 || (n > 2 && y % 4 === 0)) continue;
        L.set(108 + i, 37 + y, c);
      }
    });
    campfire(L, 77, g);
    person(L, STEVE, 101, g, {
      scarf: true,
      eyes: 'closed',
      mouth: 'o',
      lean: 1,
      hands: [
        [4, -2],
        [6, -1],
      ],
    });
    person(L, ALEX, 61, 44, {
      sit: true,
      scarf: true,
      eyes: 'wide',
      mouth: 'flat',
      hands: [
        [-6, -4],
        [5, -4],
      ],
    });
    bubble(L, 'HELLO!', 92, 18, 8);
    L.text('HELLO', 119, 9, '#a9bfe8').text('HELLO', 138, 3, '#7f97cc');
    husky(L, 32, g, 'sleep', true);
    title(L, 'VOXTRAIL');
  },

  wardrobe(L) {
    const fl = 47;
    L.rect(0, 0, W, fl, (x) => (x % 8 === 0 ? '#6a3648' : '#8c4e5e')).rect(0, 0, W, 3, '#4a2834');
    L.rect(0, 37, W, 1, '#5f3040').rect(0, 38, W, fl - 38, (x) => (x % 4 === 3 ? '#5a3230' : '#7a4a3a'));
    L.rect(0, fl, W, H - fl, tex.plank('#8a5533', '#4f2d24')).rect(0, fl, W, 1, '#d09a60');
    const sweater = (x, y, c, d, t) =>
      stamp(L, ['..cttc..', '.dccccd.', 'ddccccdd', 'd.tttt.d', 'd.cccc.d', '..dddd..'], x, y + 6, { c, d, t });
    outlined(L, (T) =>
      T.rect(165, 13, 31, 34, '#a8703f').rect(167, 15, 27, 30, '#3a2028').rect(167, 17, 27, 1, '#d08a50').rect(167, 35, 27, 1, '#8a5533'),
    );
    outlined(L, (T) =>
      T.rect(159, 14, 5, 33, '#b88048').rect(160, 16, 3, 13, '#8a5533').rect(160, 31, 3, 14, '#8a5533').rect(160, 29, 1, 2, '#ffd060'),
    );
    L.rect(103, 46, 42, 1, '#2f7a6b');
    L.light([0.9, 0.84, 0.86], [{ x: 123, y: 25, r: 64, c: [1, 0.75, 0.5], p: 0.3 }]);
    sweater(167, 19, '#c93a35', '#8f2430', CREAM);
    sweater(176, 19, '#7a4ab0', '#54308a', '#7fe0d0');
    sweater(185, 19, '#2f7a5b', '#1f5450', '#ffcf5a');
    for (const [x, c, t] of [
      [169, '#8f2430', CREAM],
      [181, '#2f4f86', '#ffcf5a'],
    ])
      stamp(L, ['tt..tt.', 'cc..cc.', 'ccc.ccc'], x, 45, { c, t });
    // One of everything, please.
    const x = 123;
    stamp(
      L,
      [
        'a..................a',
        'aa................aa',
        'aaa..............aaa',
        'aaAa............aAaa',
        'aaAAa..........aAAaa',
        '.aaAAa........aAAaa.',
        '..aaAA........AAaa..',
        '....AA........AA....',
      ],
      x - 10,
      43,
      { a: '#a070e0', A: '#6a3ab0' },
    );
    person(L, { ...STEVE, scarf: CREAM, scarf2: '#c93a35', top: '#c93a35', top2: '#8f2430' }, x, fl, {
      scarf: true,
      eyes: 'happy',
      hands: [
        [-6, -1],
        [4, -1],
      ],
    });
    stamp(
      L,
      [
        '......ppp...',
        '.....ppp....',
        '....pppp....',
        '...pppppp...',
        '...tttttt...',
        '.PPPPPPPPPP.',
        '...yyyyyg...',
        '...yyyyyg...',
        '..bbbbbbbb..',
        '..wwwwwwww..',
        '..wwwoowww..',
        '..nnnoonnnn.',
        '...yyyyyy...',
        '...rrrrrr...',
        '.YYYYYYYYYY.',
      ],
      x - 6,
      34,
      {
        p: '#7a4ab0',
        P: '#54308a',
        t: '#7fe0d0',
        y: '#e0a030',
        g: '#cfd6e2',
        b: '#a86a24',
        w: CREAM,
        n: '#2f4f86',
        o: '#ffd060',
        r: '#c93a35',
        Y: '#e8c860',
      },
    );
    person(L, ALEX, 149, fl, {
      flip: true,
      eyes: 'happy',
      mouth: 'o',
      hands: [
        [-5, 1],
        [6, -2],
      ],
    });
    stamp(L, ['...rrr.', '..rrrrw', '.rrrrr.', 'wwwwwww'], 135, 39, { r: '#c93a35', w: CREAM });
    husky(L, 92, fl, 'sit');
    outlined(L, (T) => T.rect(93, 42, 5, 1, '#c93a35').rect(95, 42, 1, 1, CREAM).rect(92, 43, 2, 3, '#c93a35').rect(92, 44, 2, 1, CREAM));
    stamp(L, ['yg...', '.ggg.', '.gggg', 'wwwww'], 92, 37, { g: '#4a9474', w: CREAM, y: '#ffd060' });
    outlined(L, (T) => T.rect(10, 25, 60, 1, '#8a5533'));
    for (const i of [0, 1, 2, 3, 4]) L.set(15 + i * 12, 27, '#ffd060');
    sweater(11, 28, '#4a7fc0', '#2f4f86', CREAM);
    outlined(L, (T) => T.rect(26, 28, 4, 9, (px, py) => (py % 3 === 2 ? CREAM : '#c93a35')));
    stamp(L, ['.oowoo.', 'ooowooo', 'oo...oo', 'ww...ww', 'oo...oo', 'ooowooo', '.oowoo.'], 36, 35, { o: '#e0602c', w: CREAM });
    sweater(47, 28, '#2f7a5b', '#1f5450', '#c93a35');
    stamp(L, ['h.h.h.h', 'hhh.hhh', '.rrrrr.'], 60, 32, { h: '#d0a878', r: '#c93a35' });
    title(L, 'WARDROBE');
  },

  weatherfront(L) {
    const g = 47;
    sky(L, ['#5aa4dc', '#8cc4e8', '#bcdcec', '#e8f0ec'], 46);
    peak(L, 60, 48, 9, 5, '#86a8cc', '#6f92bc', 4);
    peak(L, 15, 48, 7, 5, '#86a8cc', '#6f92bc', 3);
    forest(L, g + 1, 71, '#4a8088', '#6fa8a4', 13);
    orb(L, 123, 11, 3, CREAM, '#fff4c8');
    // The weather is not finished here.
    const front = (y) => 150 + Math.round(Math.sin(y / 5.5) * 5) - Math.round(y * 0.25);
    L.each((x, y) => {
      const d = x - front(y & ~1);
      if (d >= 0) L.set(x, y, pick(['#b4c0d4', '#8e9cb8', '#6c7a9c', '#55628a'], step(d / 11, x, y)));
    });
    for (const [x, y, w] of [
      [146, 5, 30],
      [150, 12, 22],
      [142, 20, 26],
      [145, 28, 22],
    ])
      cloud(L, x, y, w, '#d4dcec', '#9caac8');
    const depth = (x) => (x < 103 ? 0 : Math.round(((x - 103) / 97) ** 1.15 * 20));
    ground(L, 0, W, g);
    for (let x = 103; x < W; x++) {
      const y = g + 1 - depth(x);
      for (let j = y; j < g + 3; j++) L.set(x, j, j - y < 2 ? CREAM : j - y > 9 ? '#a9bfe8' : '#dce8f8');
    }
    L.rect(60, g, 43, 2, '#7a5a5c').rect(60, g, 43, 1, '#a07c74');
    L.rect(51, g - 2, 12, 4, CREAM)
      .rect(53, g - 4, 7, 2, CREAM)
      .rect(51, g + 1, 12, 1, '#a9bfe8');
    person(L, STEVE, 90, g, {
      flip: true,
      scarf: true,
      eyes: 'happy',
      hands: [
        [4, 1],
        [6, 0],
      ],
    });
    outlined(L, (T) => T.line(92, 43, 80, 45, '#8a5533').rect(75, 43, 5, 4, '#8a97a8'));
    L.rect(75, 41, 5, 2, CREAM);
    // Alex has been telling him for a while.
    const buried = new Layer();
    person(buried, ALEX, 153, 47, { flip: true, snowy: true, scarf: true, mouth: 'flat' });
    buried.onto(L, (x, y) => y < g + 1 - depth(x));
    outlined(L, (T) => T.rect(117, 35, 2, 10, '#8a5533').rect(113, 28, 9, 7, '#a8703f'));
    L.art(['w.w.w', '.www.', 'wwwww', '.www.', 'w.w.w'], 115, 29, { w: CREAM });
    husky(L, 36, g, 'sit');
    snowfall(L, 150, 33, (x, y) => x > front(y) - 12 && y < g - depth(x), 3);
    snowfall(L, 18, 34, (x, y) => x < 134 && y < 45);
    title(L, 'WEATHERFRONT');
  },
};

mkdirSync(OUT, { recursive: true });
const wanted = process.argv.slice(2);
for (const name of wanted.length ? wanted : Object.keys(scenes)) {
  if (!Object.hasOwn(scenes, name)) throw new Error(`No banner called ${name}`);
  const L = new Layer();
  scenes[name](L);
  L.reduce().save(new URL(`${name}.png`, OUT));
}
