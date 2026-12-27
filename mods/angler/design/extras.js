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

// One record on a one-block wall plaque. The game draws the current record.
// The gallery shows a sample, without loading a player's save.
const boardSample = ['ice_pike', 'Nilo', '112 cm'];
// Boxes in block pixels with the wall at z = 0, shared with the block model.
const boardBoxes = [
  [[1, 1, 0], [15, 15, 1], 'board_spruce'],
  [[0, 0, 0], [16, 1, 2], 'board_dark_oak'],
  [[0, 15, 0], [16, 16, 2], 'board_dark_oak'],
  [[0, 1, 0], [1, 15, 2], 'board_dark_oak'],
  [[15, 1, 0], [16, 15, 2], 'board_dark_oak'],
  [[2, 2, 1], [14, 6, 2], 'board_oak'],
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
  [boardSample[0]]: pixels[boardSample[0]],
};

function buildRecordBoard(patch) {
  const cells = new Map();
  const key = (x, y, z) => x + 64 * y + 4096 * z;
  for (const [from, to, material] of boardBoxes)
    for (let i = from[0]; i < to[0]; i++)
      for (let j = from[1]; j < to[1]; j++)
        for (let k = from[2]; k < to[2]; k++) cells.set(key(i, j, k), { at: [i, j, k], material });
  const axes = [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
  ];
  for (const { at, material } of cells.values()) {
    for (let axis = 0; axis < 3; axis++)
      for (const sign of [-1, 1]) {
        const normal = mul3(axes[axis], sign);
        if (cells.has(key(...add3(at, normal)))) continue;
        const a = mul3(axes[(axis + 1) % 3], sign),
          b = axes[(axis + 2) % 3];
        const u = at[axis === 0 ? 2 : 0] % 16,
          v = 15 - (at[axis === 1 ? 2 : 1] % 16);
        const uv = [material, u, v];
        const color = boardTiles[material][16 * v + u];
        patch(add3(at, mul3(normal, 0.5)), a, b, color, uv);
      }
  }

  // Smaller texels for the text, as on a sign. Keep all strokes on the wooden face.
  // The original MCC fishing HUD stores one 5-bit row per base32 digit.
  const glyphs = {
    N: 'hhpljhh',
    i: '4044444',
    l: '8888884',
    o: '00ehhhe',
    c: '00ehghe',
    m: '00qllll',
    1: '4c4444e',
    2: 'eh1248v',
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
        patch([x + (k - left) * size, top - j * size, 1.52], [size, 0, 0], [0, size, 0], '#29190e');
      }
      x += (Math.max(...strokes.map(([k]) => k)) - left + 2) * size;
    }
  }
  const [fish, name, score] = boardSample;
  lettering(name, 5.9, 5.1, 0.2);
  lettering(score, 5.3, 3.3, 0.2);
  const sprite = boardTiles[fish];
  sprite.forEach((color, index) => {
    if (!color) return;
    const u = index % 16,
      v = index >> 4;
    const center = [7.5 + (u - 7.5) * 0.5, 9.5 + (8 - v) * 0.5, 1.1];
    patch(center, [0.5, 0, 0], [0, 0.5, 0], color, [fish, u, v]);
    for (const [dx, dy] of [
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
    ]) {
      if (u + dx >= 0 && u + dx < 16 && sprite[index + dx - 16 * dy]) continue;
      patch(
        add3(center, [dx * 0.25, dy * 0.25, -0.3]),
        [-dy * 0.5, dx * 0.5, 0],
        [0, 0, 0.6],
        shadeHex(color, 0.65),
      );
    }
  });
}
