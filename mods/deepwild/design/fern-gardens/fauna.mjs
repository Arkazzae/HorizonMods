// Native Deepwild models. The tendrils attach halfway through the grab clip.
import fs from 'node:fs';
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
const out = 'dist/fern-gardens/assets/deepwild/',
  rdir = 'dist/fern-gardens/src/models/';
fs.mkdirSync(rdir, { recursive: true });
fs.mkdirSync(out + 'textures/entity', { recursive: true });
const all = (i) => Array(6).fill(i),
  cube = (x, y, z, X, Y, Z, t) => [[x, y, z], [X, Y, Z], typeof t === 'number' ? all(t) : t];
function tile(pal, rows) {
  const c = pal.split(' ').map((s) => parseInt(s, 16)),
    w = rows[0].length,
    h = rows.length;
  const px = rows
    .join('')
    .split('')
    .map((v) => (v === '.' ? -1 : c[+v]));
  if (px.length !== w * h || px.includes(undefined)) throw Error(rows.join(','));
  return [w, h, px];
}
// Colour ramps follow dripleaf, spore blossom and cave vine fruit.
function leafSkin(s) {
  const forest = '314423 42552d 50692c 6c8031 70922d 84a83c 98c440 b4ce56';
  const leaf = [
    forest,
    '354027 42552d 50692c 6f8131 858f31 9da439 b8b34b e4c474',
    '23432d 315030 436836 527d38 689640 7fa649 9db954 c6d969',
  ][s];
  const edge = [
    '53192d 823138 ad3c38 c95036 e06c39 f5944c ffbd70 fcd293',
    '663921 94512e c67834 d99335 eeac3f fbc44c fbdc75 fff1a2',
    '572444 7d3761 954677 b64d90 dc5baa f469bd fd87cf fbb2d6',
  ][s];
  const mouth = [
    '301824 561723 791e28 a12c2d c13c33 d85142 ea7660 ffaa82',
    '391c23 732722 9b3320 b95727 cd7228 df8837 edb557 ffcd6a',
    '401a36 652349 7d3761 954677 b64d90 dc5baa f469bd fd87cf',
  ][s];
  const blade = tile(leaf, [
    '1112234554322211',
    '1122234554332221',
    '2223334554333322',
    '2233433554333332',
    '2333443554433342',
    '2344344554434442',
    '2344443553444442',
    '3444543553444543',
    '3455443553445553',
    '3455443553445553',
    '4455443553445544',
    '4455334554355444',
    '4443444554443444',
    '4434555555544444',
    '3555555665555553',
    '3334444554444333',
  ]);
  const lance = tile(leaf, [
    '11112221111111',
    '22223232222221',
    '22334343433322',
    '23333444433322',
    '23343344343332',
    '33343355344333',
    '34444355334443',
    '34454355334543',
    '34445355334543',
    '34444366344443',
    '34545366355443',
    '34553466335554',
    '34434466444354',
    '44445566555544',
    '44445566555444',
    '34444455444443',
  ]);
  const lip = [
    '3444455444',
    '3455555654',
    '3444333454',
    '4332233445',
    '3222232345',
    '2222233345',
    '2311223445',
    '1111233445',
    '1111223445',
    '2102223345',
    '2222123345',
    '2222232345',
    '3232333445',
    '3433443554',
    '3445555544',
    '3455544443',
  ];
  return [
    blade,
    tile(leaf, ['1122223232334333', '1223333343444554', '0122122233233332', '0011111212222221']),
    tile(forest, [
      '2311',
      '2311',
      '1321',
      '1321',
      '1421',
      '1321',
      '1321',
      '2311',
      '2311',
      '3311',
      '3412',
      '1422',
      '1421',
      '1311',
      '1311',
      '2312',
    ]),
    lance,
    tile(leaf, ['2333222222333344', '1122211222122222']),
    tile(mouth, [
      '2110000000000112',
      '3100000000000013',
      '3210000000000123',
      '3321000000011233',
      '4432100000012344',
      '4443221111233444',
      '4344332122334434',
      '4344443333444434',
      '5454444344444545',
      '5555444344445555',
      '4545544444555454',
      '4544455555544454',
      '5654555555554565',
      '5555566556555555',
    ]),
    tile('b88350 cd995c f0c581 ffe1a2 ffeec8 fff8d8', ['11', '23', '34']),
    tile('633615 97501b a46422 d16b20 eb8931 f39d34 f7c252 f7e26b', ['223', '474', '543']),
    tile(leaf, ['23332333232332', '34344333444333', '12122212222121']),
    tile(leaf, ['33323342', '34343432', '24433443', '43444343', '23434342', '23233232']),
    tile(edge, ['12332343332432', '24444545545543']),
    tile(forest, ['1331', '2321', '1432', '2411']),
    blade,
    lance,
    tile(edge, ['1322234333223212', '3433444454434432', '4455545665445544', '2233334443333332']),
    tile(forest, [
      '1222',
      '2332',
      '3342',
      '3432',
      '3422',
      '4422',
      '3432',
      '3322',
      '2332',
      '2331',
      '2431',
      '2331',
      '2331',
      '1332',
      '1221',
      '1211',
    ]),
    tile(leaf, ['343223', '355443', '465453', '344442', '233321']),
    tile('111f16 263f20 3b5229 4a682e 5d7932 809139 99be47 c8d469', [
      '1233333211',
      '2334443322',
      '2234564322',
      '2234544322',
      '2334544322',
      '3455555433',
      '3344554433',
      '2334554322',
      '2334444322',
      '2223443222',
      '2123333211',
    ]),
    tile(mouth, lip),
    tile(
      mouth,
      lip.map((row) => [...row].reverse().join('')),
    ),
    tile(leaf, ['3544444443', '4555655544', '3454444544']),
    tile(edge, [
      '454',
      '545',
      '434',
      '544',
      '454',
      '444',
      '434',
      '544',
      '455',
      '445',
      '545',
      '444',
      '534',
      '444',
    ]),
    tile('637b30 84a83c adc451 cdda65 d8e578 f1ed9e', ['44', '33', '32', '21', '11']),
    tile('2c441d 425c24 617e2a 819f37 a5bc48 c7d458 f2a9d8 fff0ed', [
      '122',
      '132',
      '143',
      '343',
      '342',
      '432',
      '431',
      '231',
      '231',
      '142',
      '142',
      '132',
      '233',
      '264',
      '273',
      '131',
    ]),
    tile('2e471f 3d5420 516d25 70862a 8fa837 b2c646', [
      '131',
      '231',
      '221',
      '321',
      '331',
      '132',
      '232',
      '142',
      '141',
      '132',
      '132',
      '221',
      '331',
      '231',
      '131',
      '142',
    ]),
    tile('31461d 445c1a 5f7c25 7a962e 9cb743 bdda65 f3aee3 ffe9f8', [
      '1223211132',
      '2233322133',
      '1133644223',
      '1226724321',
      '1233343211',
      '1332322112',
      '1222111122',
    ]),
    tile('2f471f 455d22 617e29 849f37 a4bb49 c3d760', [
      '232132212223',
      '232233212232',
      '223232221321',
      '123343332231',
      '123444333331',
      '234453333332',
      '244344433432',
      '344455345433',
      '454355444444',
      '343344434444',
      '233344453343',
      '233445543323',
      '343455434334',
      '434455444435',
    ]),
    tile('233a1a 344b21 425a27 658028 849f34 a8bd46', ['131', '231', '342']),
    tile('29441f 3e5822 566c26 789135 9bb638 bbd453', ['344', '123']),
    // Transparent pixels keep the silhouettes of leaves and flowers on the cards.
    tile(leaf, [
      '.....222211.....',
      '..22233433222...',
      '..233435434432..',
      '.23443554334432.',
      '.33445355354443.',
      '3344543553454433',
      '.34544355344454.',
      '.34454366345443.',
      '..445446645344..',
      '..344546654454..',
      '...4455665544...',
      '...4555655444...',
      '....44466544....',
      '.....445554.....',
      '.......54.......',
      '.......5........',
    ]),
    tile('2a4422 3a5623 506c26 718b31 95ad39 bdda54 e98bcb ffe2f9', [
      '............',
      '.....32.....',
      '.....43.....',
      '..54..33....',
      '..453.33....',
      '...44333....',
      '....3442355.',
      '....233344..',
      '.....3366...',
      '.....2676...',
      '.....2.6....',
      '...342......',
      '..4542......',
      '..443.......',
      '..4.........',
      '............',
    ]),
    tile('243e21 3e5924 527528 779635 9ab73d b6d357 d5e75d f7d673', [
      '..3.....',
      '..43....',
      '..542...',
      '..4542..',
      '...342..',
      '....21..',
      '....122.',
      '...22.3.',
      '..343...',
      '.4543...',
      '..45....',
      '...4....',
    ]),
    tile('2f4d24 486027 628334 80a137 9dc04b d36fab fc9cdd ffe2ee', [
      '....65.....',
      '...5675.5..',
      '..4.56566..',
      '..44.2567..',
      '...342.5...',
      '....322..44',
      '.44..22343.',
      '..344232...',
      '...3322....',
      '.....12....',
    ]),
    tile(leaf, [
      '....2.......',
      '....32..2...',
      '..2.432.33..',
      '.33.343.443.',
      '..43.43444..',
      '..44334343..',
      '...334334...',
      '....2332....',
      '..443232.34.',
      '.54332133344',
      '.43.321..343',
      '.....21....3',
    ]),
  ];
}
function snatcher(name) {
  const hanging = name === 'vine_snatcher',
    bones = [];
  const bone = (id, parent, pivot, turn, ...boxes) =>
    bones.push({
      name: id,
      parent: bones.findIndex((b) => b.name === parent),
      pivot,
      turn,
      shift: [0, 0, 0],
      boxes,
    });
  const zero = [0, 0, 0],
    blank = 65535;
  const sheet = (x, y, z, X, Y, Z, t, n = 0) =>
    cube(
      x,
      y,
      z,
      X,
      Y,
      Z,
      all(blank).map((_, i) => (Math.floor(i / 2) === n ? t : blank)),
    );
  bone('root', null, [0, 24, 0], [0, 0, hanging ? 180 : 0], cube(-5, 0, -5, 5, 4, 5, 1));
  for (let i = 0; i < 5; i++) {
    bone(
      'frond' + i,
      'root',
      [0, 2, 0],
      [-13 - (i % 2) * 18, i * 72 + 36, 0],
      sheet(-5.6, 2, 0, 5.6, 2.025, 15, 29),
    );
  }
  for (let i = 0; i < 3; i++)
    bone(
      'sprig' + i,
      'root',
      [0, 3, 0],
      [0, i * 60, 0],
      sheet(-7, 1, -0.01, 7, 11, 0.01, i === 1 ? 32 : 33, 2),
    );
  bone('stalk', 'root', [0, 2, 0], [-7, 0, 0], cube(-2, 1.9, -2, 2, 22, 2, 2));
  bone(
    'neck',
    'stalk',
    [0, 21, 0],
    [14, 0, 0],
    cube(-1.75, 20.4, -1.7, 1.75, 39, 1.7, 2),
    cube(-4, 31, -3, 4, 37, 2, 1),
  );
  bone('bud', 'neck', [0, 39, 0], [-13, 0, 0], cube(-1.8, 29, -2.5, 1.8, 48, 1.8, 2));
  for (let side of [-1, 1]) {
    const label = side === 1 ? 'left' : 'right';
    const make = (a, b, c, x, y, z, f) => cube(side === 1 ? a : -x, b, c, side === 1 ? x : -a, y, z, f);
    const lobe = [1, 1, 8, 8, side === 1 ? 18 : 19, 3];
    const rim = [8, 8, 1, 1, 20, 1];
    // A lobed paddle with a narrow hinge, a bright rim and interlocking cilia.
    const parts = [
      make(0.3, 30, -1.5, 10, 48, 0.85, lobe),
      make(10, 32, -1.45, 13, 46, 0.8, [8, 8, 1, 1, 21, 1]),
      make(2, 29, -1.4, 9, 30, 0.82, rim),
      make(2, 48, -1.4, 9, 49, 0.82, rim),
      make(9, 30, -1.41, 12, 32, 0.89, rim),
      make(9, 46, -1.41, 12, 48, 0.89, rim),
      make(12, 32, -1.5, 14, 46, 0.89, rim),
      make(2, 32, -2.48, 10, 46, -1.45, [1, 1, 1, 1, 0, 3]),
    ];
    for (let i = 0; i < 5; i++) {
      const y = 32.4 + i * 2.7 + (side > 0 ? 0 : 1.15);
      parts.push(make(12.85, y, 0.84, 14.04, y + 1.05, 5.6 + (i % 2) * 1.25, 22));
    }
    for (let i = 0; i < 3; i++) {
      let x = 2.48 + i * 2.65 + (side > 0 ? 0 : 1.13);
      for (let y of [29.05, 47.87]) parts.push(make(x, y, 0.8, x + 1.08, y + 1.09, 4.75 - (i % 2) * 0.7, 22));
    }
    bone('trap_' + label, 'bud', [0, 39, 0], zero, ...parts);
  }
  // Four pendant stems start under the same leaf rosette. All joints
  // share the world bind frame so the renderer can aim them independently.
  bone(
    'collar',
    'root',
    [0, 28, 0],
    zero,
    cube(-5, 23, -4, 5, 30, 5, [26, 1, 25, 25, 25, 25]),
    cube(-10, 26, -4.5, 10, 28, 4, [26, 26, 1, 1, 8, 1]),
    cube(-7, 26, 3, 7, 28, 8, [26, 26, 1, 1, 8, 1]),
  );
  for (let j = 0; j < 9; j++) {
    const length = [15, 18, 16, 14, 16, 17, 14, 16, 15][j];
    bone(
      'ruff' + j,
      'root',
      [0, 28, 0],
      [j % 2 ? 7 : -13, j * 40 + 14, 0],
      sheet(-6.3, 28, 2, 6.3, 28.024, length, 29),
    );
  }
  for (let j = 0; j < 5; j++) {
    bone(
      'foliage' + j,
      'root',
      [0, 28, 0],
      [0, 72 * j + 10, 0],
      sheet(-5.7, 26, 6, 5.7, 33, 6.024, j % 2 ? 32 : 33, 2),
    );
  }
  for (let i = 0; i < 4; i++) {
    const sign = i % 2 === 0 ? 1 : -1,
      outer = i < 2,
      x = sign * (outer ? 9.25 : 4.3),
      z = outer ? -2 : 6,
      y = 27,
      width = outer ? 1.95 : 1.74,
      len = outer ? 13 : 10.7;
    const middle = [23, 23, 24, 23, 2, 2];
    function segment(start, h, w, offset, end) {
      const long = end ? 31 : 30;
      return [
        cube(x - w, y - w, start - 0.04, x + w, y + w, start + h + 0.03, middle),
        sheet(x - 6, y, start - 0.01, x + 6, y + 0.02, start + h + 1, long),
        sheet(x - 0.02, y - 5, start + 0.4, x + 0.02, y + 5, start + h + 1, 31, 1),
        ...(end
          ? [
              cube(
                x - w - 0.09,
                y - w - 0.09,
                start + h - 1.9,
                x + w + 0.09,
                y + w + 0.09,
                start + h + 0.48,
                [27, 27, 27, 27, 27, 27],
              ),
            ]
          : []),
      ];
    }
    bone('reach' + i, 'root', [x, y, z], zero, ...segment(z, len, width, 3 + (i % 3), false));
    bone(
      'wrap' + i,
      'reach' + i,
      [x, y, z + len],
      zero,
      ...segment(z + len, len, width - 0.12, 4 + (i % 3), true),
    );
  }

  return { bones, skins: [0, 1, 2].map(leafSkin), ...clips(name, hanging) };
}
function clips(name, hanging) {
  const folder = out + 'neoforge/animations/entity/' + name + '/';
  fs.mkdirSync(folder, { recursive: true });
  function pose(open, lean = 0, reaching = 0, sway = 0) {
    let x = {};
    const r = (key, a, b = 0, c = 0) => (x[key] = { rotation: [a, b, c] });
    r('stalk', lean * 0.57, sway * 0.6, sway);
    r('neck', lean * 0.31, 0, -sway * 0.56);
    r('bud', 6 - lean * 0.7, 0, -sway * 0.5);
    for (let side of [-1, 1]) r(side === 1 ? 'trap_left' : 'trap_right', 0, -(83 - open * 55) * side, 0);
    for (let i = 0; i < 4; i++) {
      const sign = i % 2 === 0 ? 1 : -1;
      const tilt = [36, -38, 12, -14][i] + sway * 0.8;
      r('reach' + i, [80, 84, 54, 51][i] - reaching * 13, sign * 5, tilt);
      r('wrap' + i, [8, 5, 26, 28][i], -sign * (i < 2 ? 28 : 10), sway);
    }
    return x;
  }
  let hidden = pose(0.11, -3),
    alert = pose(0.98, 0, 0, 0),
    attack = pose(1, 3, 1),
    snap = pose(0.46, 2, 1),
    digest = pose(0.025, 3, 0.14);
  const list = {
    idle: [
      true,
      [
        [0, hidden],
        [1, pose(0.09, 1, 0, -2)],
        [2, hidden],
        [3, pose(0.05, -4, 0, 2)],
        [4, hidden],
      ],
    ],
    hide: [
      true,
      [
        [0, hidden],
        [3, pose(0, -6, 0, -3)],
        [6, hidden],
      ],
    ],
    reveal: [
      false,
      [
        [0, hidden],
        [0.42, pose(0.15, -7)],
        [0.8, alert],
        [1.3, pose(0.84, -3, 0.03, 3)],
        [3.1, alert],
        [5, alert],
      ],
    ],
    grab: [
      false,
      [
        [0, alert],
        [0.28, pose(0.92, -5, 0.16)],
        [0.65, attack],
        [0.75, attack],
        [1.42, pose(1, 0, 0.5)],
        [1.5, snap],
      ],
    ],
    hold: [
      true,
      [
        [0, snap],
        [0.24, pose(0.82)],
        [0.6, pose(0.46)],
        [0.8, snap],
        [1, digest],
        [1.8, pose(0.1, 6, 0.1, 2)],
        [2.5, hidden],
      ],
    ],
  };
  if (!hanging)
    list.grow = [
      false,
      [
        [0, pose(0.01, 54)],
        [1.7, pose(0.01, 27)],
        [3.9, pose(0.22, -8)],
        [5, hidden],
      ],
    ];
  let raw = '\n';
  for (let [key, [loop, frames]] of Object.entries(list)) {
    let length = frames.at(-1)[0];
    let animations = Object.keys(hidden).map((bone) => ({
      bone,
      target: 'rotation',
      keyframes: frames.map(([timestamp, p]) => ({
        timestamp,
        target: p[bone].rotation,
        interpolation: 'linear',
      })),
    }));
    fs.writeFileSync(folder + key + '.json', JSON.stringify({ length, loop, animations }) + '\n');
    raw +=
      '        Clip { name: "' + key + '", seconds: ' + length.toFixed(1) + ', looped: ' + loop + ' },\n';
  }
  return {
    raw: raw + '    ',
  };
}
function snailSkin(s) {
  const back = '283f33 355740 486b4c 5a8055 78a364 98b664 bdc778 d8d78c';
  const shell = '573733 6e4333 855034 9c643f b77d4e ce9662 e5b67b f3d18f';
  const caps = [
    '164c4c 226762 30857d 399d96 6dc2ab a4e1c4',
    '861717 a61112 be1714 d43228 f8d09a fff3ca',
    '65554a 725643 916d55 b5947d cc9978 eedab9',
  ][s];
  const eye = '1a1922 29231e 395738 4b754d 628450 95ae6d e3dbad fff3d8';
  const bed = '354a25 42552d 495e27 50692c 647233 70922d 84a83c 98c440';
  return [
    tile('644c32 876639 a6904f b19e5f bead6a e3b373', ['2322332233233322', '3344443444344433']),
    tile(back, [
      '122332222223332333',
      '233222223233333334',
      '233232222233344444',
      '223222121223333334',
      '112221111122133333',
    ]),
    tile(eye, ['446', '300', '200']),
    tile(shell, [
      '123333432',
      '356666653',
      '461111264',
      '461454164',
      '461661164',
      '461111264',
      '456666653',
      '232333332',
      '122222111',
    ]),
    tile(shell, [
      '23443222',
      '33554332',
      '34455543',
      '34544444',
      '23433333',
      '23332222',
      '13322112',
      '12221111',
    ]),
    tile(bed, ['553434455', '435665444', '223544323', '112334322']),
    tile(caps, ['3432', '3543', '3222', '2123']),
    tile(caps, ['3233', '1221']),
    tile(
      s === 0 ? '286660 40857c 6cad95 9cceab c5f0c4 daffdc' : '8b6145 a9764d c88f60 e3b97f f3d499 ffeaaf',
      ['34', '23', '13'],
    ),
    tile(back, ['544', '443', '333']),
    tile('36462a 40583c 517444 64904f 84a655 9fb357 bf9b54 e1c46e', [
      '43344334',
      '33333333',
      '62233226',
      '34111143',
    ]),
    tile(bed, [
      '342344233',
      '334554343',
      '343344434',
      '334234455',
      '544334543',
      '443345423',
      '233343433',
      '334434443',
      '344533343',
    ]),
    tile(eye, ['644', '003', '002']),
    tile(
      shell,
      [
        '123333432',
        '356666653',
        '461111264',
        '461454164',
        '461661164',
        '461111264',
        '456666653',
        '232333332',
        '122222111',
      ].map((v) => [...v].reverse().join('')),
    ),
    tile('405834 517444 628450 88a344 acb14f d5c271', [
      '22334433',
      '33223344',
      '33333433',
      '22234432',
      '12233321',
      '02323221',
    ]),
  ];
}
function snail() {
  let bones = [];
  function bone(name, boxes) {
    bones.push({
      name,
      parent: name === 'body' ? -1 : 0,
      turn: [0, 0, 0],
      pivot: [0, 0, 0],
      shift: [0, 0, 0],
      boxes,
    });
  }
  bone('body', [
    cube(-3.5, 0, -8, 3.5, 1.4, 8.5, [1, 0, 0, 0, 0, 0]),
    cube(-2.5, 0, -10, 2.5, 1, -8, 0),
    cube(-3.45, 1.35, -7, 3.45, 3.1, 7.5, 1),
  ]);
  bone('head', [cube(-4, 1.3, 3.6, 4, 5.5, 9, [14, 0, 14, 14, 10, 1])]);
  for (let x of [-2.5, 2.5])
    bone(x < 0 ? 'eye_r' : 'eye_l', [
      cube(x - 0.78, 5, 6.45, x + 0.78, 6.9, 8.1, 9),
      cube(x - 1.5, 6.75, 6.1, x + 1.5, 9.75, 9.1, [9, 9, x > 0 ? 12 : 9, x > 0 ? 9 : 2, x > 0 ? 12 : 2, 9]),
    ]);
  bone('shell', [
    cube(-4.4, 2.84, -6.5, 4.4, 11.75, 2.5, [4, 4, 13, 3, 4, 4]),
    cube(-3.18, 4, -7.5, 3.18, 10, 3.5, 4),
    cube(-3.6, 11.73, -5.7, 3.6, 12.76, 1.7, [11, 5, 5, 5, 5, 5]),
    cube(-3.04, 12.75, -4.75, 3.04, 13.2, 0.9, 11),
    cube(-4.46, 10.6, -6.55, 4.46, 11.78, -3.3, 5),
    cube(-4.48, 10.12, -6.1, 4.48, 10.72, -5.27, 5),
  ]);
  bone('crop', [
    cube(0.2, 13, -4.1, 1.8, 15.2, -2.5, 8),
    cube(-1, 15, -5.3, 3, 16.75, -1.3, [6, 8, 7, 7, 7, 7]),
    cube(-2.3, 12.68, -0.54, -1.5, 14.22, 0.26, 8),
    cube(-3.4, 14.19, -1.64, -0.4, 15.2, 1.36, [6, 8, 7, 7, 7, 7]),
  ]);
  return { bones, skins: [0, 1, 2].map(snailSkin) };
}
function exportRig(id, v) {
  let { bones, skins, raw } = v,
    n = skins[0].length,
    rows = Math.ceil(n / 3);
  let names = id === 'moss_snail' ? ['default', 'red', 'brown'] : ['default', 'honey', 'rose'];
  let count = bones.reduce(
    (a, b) => a + b.boxes.reduce((sum, c) => sum + c[2].filter((v) => v !== 65535).length, 0),
    0,
  );
  let clips = raw || '';
  if (id === 'moss_snail') {
    clips = 'Clip { name: "idle", seconds: 4.0, looped: true },';
    let folder = out + 'neoforge/animations/entity/moss_snail/';
    fs.mkdirSync(folder, { recursive: true });
    fs.writeFileSync(
      folder + 'idle.json',
      JSON.stringify({
        length: 4,
        loop: true,
        animations: ['eye_r', 'eye_l'].map((bone, j) => ({
          bone,
          target: 'position',
          keyframes: [0, 1, 2, 3, 4].map((timestamp) => ({
            timestamp,
            target: [0, timestamp === 1 + j ? -0.52 : 0, 0],
            interpolation: 'catmullrom',
          })),
        })),
      }),
    );
  }
  let vec = (p) => '[' + p.map((x) => (Number.isInteger(x) ? x + '.0' : x)).join(', ') + ']';
  let lines = [
    'use super::*;',
    'pub static ' + id.toUpperCase() + ': Model = Model {',
    '    id: "' + id + '",',
    '    scale: ' + (id === 'moss_snail' ? '0.72' : '1.0') + ', lift: 0.0, pace: 2.0,',
    '    atlas: [3, ' + rows + '], glow_atlas: None,',
    '    skins: &' + JSON.stringify(names) + ', quads: ' + count + ',',
    '    options: &[' + (id === 'moss_snail' ? 'Choice { name: "crop", on: true, bones: &[5] }' : '') + '],',
    '    clips: &[' + clips + '],',
    '    paints: &[',
  ];
  skins[0].forEach((_, i) =>
    lines.push('        Paint { tile: Some(' + i + '), game: None, glow: Glow::Never },'),
  );
  lines.push('    ],', '    faces: &[');
  skins[0].forEach(([w, h], i) =>
    lines.push('        Face { paint: ' + i + ', cut: Cut::Window(' + vec([0, 0, w, h]) + ') },'),
  );
  lines.push('    ],', '    bones: &[');
  for (let b of bones) {
    lines.push(
      '        Bone { name: "' +
        b.name +
        '", parent: ' +
        (b.parent < 0 ? 'None' : 'Some(' + b.parent + ')') +
        ', pivot: ' +
        vec(b.pivot) +
        ', shift: ' +
        vec(b.shift) +
        ', turn: ' +
        vec(b.turn) +
        ', cubes: &[',
    );
    for (let [a, z, f] of b.boxes)
      lines.push(
        '            Cube { from: ' +
          vec(a) +
          ', to: ' +
          vec(z) +
          ', grow: 0.0, faces: [' +
          f.join(', ') +
          '] },',
      );
    lines.push('        ] },');
  }
  fs.writeFileSync(rdir + id + '.rs', lines.concat(['    ],', '};', '']).join('\n'));
  skins.forEach((textures, index) => {
    let p = { data: Buffer.alloc(48 * 16 * rows * 4) };
    textures.forEach(([w, h, rgb], i) => {
      for (let y = 0; y < 16; y++)
        for (let x = 0; x < 16; x++) {
          let ofs = ((Math.floor(i / 3) * 16 + y) * 48 + (i % 3) * 16 + x) * 4;
          const value = rgb[Math.min(y, h - 1) * w + Math.min(x, w - 1)];
          if (value >= 0) {
            p.data.writeUIntBE(value, ofs, 3);
            p.data[ofs + 3] = 255;
          }
        }
    });
    fs.writeFileSync(
      out + 'textures/entity/' + id + (index ? '_' + names[index] : '') + '.png',
      encodePng(48, 16 * rows, p.data),
    );
  });
  console.log(id, count, 'quads');
}
for (const name of ['vine_snatcher_ground', 'vine_snatcher']) {
  exportRig(name, snatcher(name));
}
exportRig('moss_snail', snail());
