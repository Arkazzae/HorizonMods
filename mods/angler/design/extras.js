// The inventory view and the model share one pixel grid per item.
// Keep the original MCC sprites intact for the importer.
const tackle = { line: 'strong_line', hook: 'sharp_hook', reel: 'smooth_reel', bait: 'fishing_bait' };
sprite(
  'angler_strong_line',
  '303343 476079 7298af a6cfe0 d3edf1 f5ffff 372018 62351e 955127 c57a37 eda855 ffda88',
  [
    '...66666666.....',
    '..6ba98789a6....',
    '.6baaa9aa9986...',
    '.687887878776...',
    '...12332110.....',
    '...24554321.....',
    '...13433431.....',
    '...25545321.....',
    '...13354432.....',
    '...2543321451...',
    '...12221110.41..',
    '.6ba9aaaa99863..',
    '.69898898877641.',
    '..677877776..24.',
    '...6666666..131.',
    '...........041..',
  ],
);
sprite('angler_sharp_hook', '292732 484655 737583 a4acb5 d8e1e2 fffff6 531c22 9c2823 dc4528 ff8551', [
  '...00000........',
  '..0544430.......',
  '..040.020.......',
  '..030.020.......',
  '...13210........',
  '..698876....0...',
  '..687776...050..',
  '...0420...0430..',
  '...0520..04320..',
  '...0520.010420..',
  '...0420...0420..',
  '...03210.04310..',
  '....032213320...',
  '....014554210...',
  '.....0122210....',
  '......0000......',
]);
sprite(
  'angler_smooth_reel',
  '302127 654024 995724 ca8030 ebae43 ffda73 fff7ae 172939 285267 448797 8ccac8 cff5e8 591f29 9b2626 db3c27 ff8260',
  [
    '...00000000.....',
    '...15444321.....',
    '.....1001.......',
    '....000000......',
    '...065544320....',
    '..05111811230...',
    '.0519abba98120..',
    '.041aa001a8130..',
    '.0389064128130..',
    '.048905455553cc.',
    '.031890011122fec',
    '.021889998812edc',
    '..03111811230cc.',
    '...034443220....',
    '....0111110.....',
    '.....00000......',
  ],
);
sprite(
  'angler_fishing_bait',
  '212930 3d4854 73808b b1bfc5 e7eeea 153429 2b5341 417857 6ba06a a6ca75 51212a 872939 be4243 e96764 ff9985 ffc2a3',
  [
    '................',
    '...0000000000...',
    '..044433333320..',
    '..031111111120..',
    '..032223332210..',
    '..011111111110..',
    '.00aeea00adea00.',
    '04afbceaaeebad30',
    '03acaadefeaabd20',
    '02aadeedbaedbc10',
    '0443332223333220',
    '0598880440877765',
    '0587870330776765',
    '0566766006666655',
    '.55555555555555.',
    '................',
  ],
);

function buildGear(kind, v) {
  const name = 'angler_' + tackle[kind],
    tile = pixels[name];
  // Paint hidden layers and edges from the same material swatches as the front.
  function fill(x, y, back, front, u = x, row = y) {
    const color = tile[16 * row + u];
    if (!color) throw Error(name + ' has an empty swatch at ' + u + ',' + row);
    for (let z = back; z <= front; z++) v(x, -y, z, color, [name, u, row]);
  }
  for (let y = 0; y < 16; y++)
    for (let x = 0; x < 16; x++) {
      if (!tile[16 * y + x]) continue;
      const dx = Math.abs(x - 6.5);
      if (kind === 'hook') {
        const wrap = y === 5 || y === 6;
        const thick = wrap && x < 8;
        fill(x, y, thick ? -1 : 0, thick ? 2 : 1);
      } else if (kind === 'line') {
        if ((x >= 11 && y >= 9 && y <= 10) || (x >= 13 && y >= 11) || (y > 13 && x >= 11)) {
          fill(x, y, 1, 1);
          continue;
        }
        const rim = y < 4 || y > 10;
        const depth = rim ? [5, 5, 5, 4, 3, 2][Math.floor(dx)] : [4, 4, 3, 2][Math.floor(dx)];

        if (y === 0 || y === 14) {
          // The top of the wooden core has a square through hole.
          for (let z = -depth; z < depth; z++) {
            if (dx < 1 && z >= -1 && z <= 0) continue;
            if (z === -depth || z === depth - 1) fill(x, y, z, z);
            else fill(x, y, z, z, 3 + ((x + z + 9) % 7), 1);
          }
        } else {
          if (dx < 1) {
            fill(x, y, -depth, -2);
            fill(x, y, 1, depth - 1);
            fill(x, y, -2, -2, 5, 3);
            fill(x, y, 1, 1, 5, 3);
          } else fill(x, y, -depth, depth - 1);
        }
      } else if (kind === 'reel') {
        if (y < 3) fill(x, y, -2, 2);
        else if (x >= 13 && y >= 9 && y <= 12) fill(x, y, 4, 6);
        else {
          const d = Math.hypot(dx, y - 9.5);
          // Two brass flanges sandwich a recessed drum. Only the front has a crank.
          const arm = y >= 9 && y <= 10 && x > 7;
          if (d < 5.4) fill(x, y, -1, 1, 4 + (y % 3), 6);
          for (const z of [-3, 2]) {
            if (arm) fill(x, y, z, z + 1, x, 17 - y);
            else fill(x, y, z, z + 1);
          }
          if (d < 2 || arm) fill(x, y, 4, 4);
          if (arm && x > 10) fill(x, y, 5, 5);
        }
      } else if (kind === 'bait') {
        if (y <= 5) fill(x, y, -4, -3);
        else if (y >= 10) {
          const edge = x === 0 || x === 15;
          const depth = edge ? 2 : 3;
          const latch = x >= 6 && x <= 9 && y > 10 && y < 14;
          fill(x, y, -depth, depth, latch ? 5 : x, y);
          if (latch) fill(x, y, depth + 1, depth + 1);
        } else if (x <= 1 || x >= 14) fill(x, y, -2, 2);
        else {
          fill(x, y, -3, -3, x, 4);
          const strand = (x < 7 ? 0 : 1) + (y === 9 ? 1 : 0);
          fill(x, y, strand - 1, strand);
        }
      }
    }
}

// Three hanging signs in the same 48 × 32 footprint as MCC's trophy board.
// These entries illustrate the layout, without loading a player's save.
const boardRows = [
  ['ice_pike', 'Nilo', '112'],
  ['christmas_carp', 'Inga', '86'],
  ['polar_grayling', 'Otto', '51'],
];
function woodGrain(seed, palette) {
  const rand = rnd(seed);
  const tile = [];
  for (let y = 0; y < 16; y++) {
    let tone = 2;
    for (let x = 0; x < 16; x++) {
      if (x === 0 || rand() < 0.32) tone = 1 + Math.floor(rand() * 3);
      const knot = (y === 5 && x > 2 && x < 6) || (y === 12 && x > 10 && x < 15);
      tile.push(palette[knot ? 0 : rand() < 0.09 ? 4 : tone]);
    }
  }
  return tile;
}
const boardTiles = {
  board_oak: woodGrain(106, ['#ab783f', '#c2904c', '#d19e59', '#dda961', '#e8bd78']),
  board_spruce: woodGrain(47, ['#4c3019', '#6e4726', '#79512f', '#8b6036', '#976c40']),
  board_dark_oak: woodGrain(76, ['#29190f', '#3a2416', '#452c1c', '#523622', '#61412a']),
  board_iron: woodGrain(91, ['#292830', '#40404b', '#50525e', '#656875', '#8c8d96']),
  ...Object.fromEntries(boardRows.map(([id]) => [id, pixels[id]])),
};

function buildRecordBoard(patch) {
  const cells = new Map();
  const key = (x, y, z) => x + 64 * y + 4096 * z;
  const oak = 'board_oak',
    spruce = 'board_spruce',
    dark = 'board_dark_oak',
    iron = 'board_iron';
  function beam(x, y, z, w, h, d, material, across = false) {
    for (let i = x; i < x + w; i++)
      for (let j = y; j < y + h; j++)
        for (let k = z; k < z + d; k++) cells.set(key(i, j, k), { at: [i, j, k], material, across });
  }
  // The recessed backing and raised rim share a flush wall face.
  beam(2, 1, 0, 44, 25, 2, dark);
  for (const x of [1, 44]) beam(x, 1, 0, 3, 25, 4, spruce, true);
  for (const y of [0, 25]) {
    beam(0, y, 0, 48, 2, 5, spruce);
    beam(1, y === 0 ? 0 : 26, 0, 46, 1, 4, dark);
  }
  for (const x of [2, 43]) {
    for (const y of [0, 24]) {
      beam(x, y, 0, 3, 3, 5, iron);
      beam(x + 1, y + 1, 5, 1, 1, 1, '#a7a9ac');
    }
  }
  // Edge-on link through the eye of each broad iron link.
  for (const x of [7, 38]) {
    beam(x, 26, 1, 3, 1, 3, iron);
    beam(x, 27, 2, 3, 1, 1, iron);
    beam(x, 28, 2, 1, 2, 1, iron);
    beam(x + 2, 28, 2, 1, 2, 1, iron);
    beam(x, 30, 2, 3, 1, 1, iron);
    beam(x + 1, 29, 1, 1, 3, 1, iron);
    beam(x + 1, 29, 3, 1, 3, 1, iron);
    beam(x + 1, 31, 2, 1, 1, 1, iron);
    beam(x + 1, 29, 2, 1, 1, 1, iron);
  }
  for (let i = 0; i < 3; i++) {
    const y = 18 - i * 8;
    beam(4, y, 2, 40, 7, 2, oak);
    // Shadowed recess for a mounted catch and a strip of light oak for the score.
    beam(5, y, 3, 10, 7, 1, spruce);
    beam(6, y, 3, 8, 7, 1, dark);
    for (const x of [4, 43]) beam(x, y + 3, 4, 1, 1, 1, iron);
  }
  const axes = [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
  ];
  for (const { at, material, across } of cells.values()) {
    for (let axis = 0; axis < 3; axis++)
      for (const sign of [-1, 1]) {
        const normal = mul3(axes[axis], sign);
        if (cells.has(key(...add3(at, normal)))) continue;
        const a = mul3(axes[(axis + 1) % 3], sign),
          b = axes[(axis + 2) % 3];
        const u = at[axis === 0 ? 2 : 0] % 16,
          v = 15 - (at[axis === 1 ? 2 : 1] % 16);
        const uv = boardTiles[material] ? [material, across ? v : u, across ? u : v] : null;
        const color = uv ? boardTiles[material][16 * uv[2] + uv[1]] : material;
        patch(add3(at, mul3(normal, 0.5)), a, b, color, uv);
      }
  }

  // Smaller texels for the text, as on a sign. Keep all strokes on the wooden face.
  // The original MCC fishing HUD stores one 5-bit row per base32 digit.
  const glyphs = {
    N: 'hhpljhh',
    I: 'e44444e',
    O: 'ehhhhhe',
    i: '4044444',
    l: '8888884',
    o: '00ehhhe',
    n: '00mphhh',
    g: '00fhhhf1e',
    a: '00e1fhf',
    t: '88s8884',
    c: '00ehghe',
    m: '00qllll',
    1: '4c4444e',
    2: 'eh1248v',
    5: 'vggu1he',
    6: '68guhhe',
    8: 'ehhehhe',
  };
  function lettering(text, x, top, size) {
    for (const ch of text) {
      if (ch === ' ') {
        x += 2 * size;
        continue;
      }
      const strokes = [];
      [...glyphs[ch]].forEach((row, j) => {
        for (let k = 0; k < 5; k++) if (parseInt(row, 32) & (16 >> k)) strokes.push([k, j]);
      });
      const left = Math.min(...strokes.map(([k]) => k));
      for (const [k, j] of strokes) {
        patch([x + (k - left) * size, top - j * size, 3.52], [size, 0, 0], [0, size, 0], '#29190e');
      }
      x += (Math.max(...strokes.map(([k]) => k)) - left + 2) * size;
    }
  }
  boardRows.forEach(([fish, name, score], i) => {
    const y = 21 - i * 8;
    lettering(name, 15.85, y + 1.55, 0.515);
    lettering(score + ' cm', score.length === 3 ? 28.2 : 30.9, y + 1.35, 0.45);
    const sprite = boardTiles[fish];
    sprite.forEach((color, index) => {
      if (!color) return;
      const u = index % 16,
        v = index >> 4;
      const center = [9.5 + (u - 7.5) * 0.57, y + (8 - v) * 0.57, 4.1];
      patch(center, [0.57, 0, 0], [0, 0.57, 0], color, [fish, u, v]);
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        if (u + dx >= 0 && u + dx < 16 && sprite[index + dx - 16 * dy]) continue;
        patch(
          add3(center, [dx * 0.285, dy * 0.285, -0.3]),
          [-dy * 0.57, dx * 0.57, 0],
          [0, 0, 0.6],
          shadeHex(color, 0.65),
        );
      }
    });
  });
}
