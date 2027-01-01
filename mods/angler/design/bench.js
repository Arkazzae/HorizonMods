// Match the spruce desk in Furniture & Decor and the work height of the kitchen station.
const benchTiles = {};
function benchTile(name, palette, rows) {
  const colors = palette.split(' ').map((hex) => '#' + hex);
  if (rows.length !== 16 || rows.some((s) => s.length !== 16)) throw Error(name);
  benchTiles[name] = [...rows.join('')].map((ch) => colors[parseInt(ch, 16)]);
}
const benchWood = '291b13 392516 48311c 573a22 674829 765431 835e37 906b41 a37b4c b68b58';
benchTile('spruce', benchWood, [
  '7777777777777777',
  '6666666666555566',
  '6665555666666666',
  '4444444444444444',
  '7777777777777777',
  '6666666666666666',
  '5556666665555666',
  '4444444444444444',
  '7777777777777777',
  '6666666555666666',
  '6666666666666555',
  '4444444444444444',
  '7777777777777777',
  '6666666666666666',
  '6655556666666666',
  '4444444444444444',
]);
benchTile('joinery', benchWood, [...Array(12).fill('6542654265426542'), ...Array(4).fill('5442544254425442')]);
benchTile(
  'fittings',
  '20212a 38343a 514c50 706864 939091 c9c5b7 eff1db 3b2614 ad5b23 d58931 f3b849 ffe0a2 831e21 d0342f fceac7 49838c',
  [
    '5555555555555555',
    '3333333333333333',
    '3333333333333333',
    '2222222222222222',
    'bbbbbbbbbbbbbbbb',
    'aaaaaaaaaaaaaaaa',
    '9999999999999999',
    '8888888888888888',
    'dddddddddddddddd',
    'dddddddddddddddd',
    'cccccccccccccccc',
    'cccccccccccccccc',
    '0123456789abcdef',
    '0123456789abcdef',
    '0123456789abcdef',
    '0123456789abcdef',
  ],
);
// The cloth is woven like wool: short runs of two near tones. On the right is the label of the bait tin.
benchTile('angler_mat', '0c2831 123d47 1b555b 236b6c 398681 65aaa0 e7c48a fff3cd', [
  '1111111111111111',
  '1111111134443333',
  '2332223233777733',
  '3666666233766733',
  '2632232622777722',
  '3622332622222222',
  '2633223611111111',
  '3622372622222222',
  '2637772622222222',
  '3677022622222222',
  '2637772622222222',
  '3622372622222222',
  '2666666322222222',
  '2322323222222222',
  '1221221222222222',
  '6161616122222222',
]);
benchTile(
  'braid',
  '28455a 486e83 7196a7 a8c9d2 d4e8e7 f5fff4',
  [...'4343434343434343'].map((n) => n.repeat(16)),
);
function workbenchBlock() {
  const elements = [];
  function box(x, y, z, w, h, d, all, top = all, front = all, side = all) {
    const face = (material, width, height) => {
      const [tex, u = 0, v = 0, du = width, dv = height] = material;
      return { texture: '#' + tex, uv: [u, v, u + du, v + dv] };
    };
    elements.push({
      from: [x, y, z],
      to: [x + w, y + h, z + d],
      faces: {
        south: face(front, w, h),
        north: face(all, w, h),
        up: face(top, w, d),
        down: face(all, w, d),
        east: face(side, d, h),
        west: face(side, d, h),
      },
    });
  }
  const spruce = ['spruce'],
    post = ['joinery'],
    shadow = ['fittings', 7, 12, 1, 1],
    iron = ['fittings', 0, 0, 4, 4],
    brass = ['fittings', 0, 4, 4, 4],
    red = ['fittings', 13, 12, 1, 1],
    ivory = ['fittings', 14, 12, 1, 1],
    braid = ['braid', 0, 0, 1, 4],
    tin = ['angler_mat', 8, 1, 8, 4];
  const solid = (i) => ['fittings', i, 12, 1, 1];
  // Corner posts, inset side panels and lower stretcher.
  for (const x of [1, 12]) for (const z of [1, 12]) box(x, 0, z, 3, 14, 3, post, spruce);
  box(1.25, 1, 1.25, 13.5, 2, 13.5, spruce);
  box(3, 3, 1.5, 10, 11, 2, spruce);
  for (const x of [1.5, 12.5]) box(x, 3, 4, 2, 11, 8, spruce);
  box(4, 8, 3, 8, 1, 12, shadow);
  box(4, 9, 3, 8, 5, 11, spruce);
  box(4, 9, 14, 8, 4, 1, spruce);
  for (const x of [6, 9]) box(x, 10, 15, 1, 2, 0.5, solid(2));
  box(6, 10.5, 15.5, 4, 1, 0.5, solid(10));
  // A bait tin and two replacement spools on the open shelf.
  box(4, 3, 8, 5, 2.5, 6, tin, iron);
  box(4, 5.5, 8, 5, 0.75, 6, solid(4));
  box(6, 4.75, 14, 1, 1.5, 0.4, solid(10));
  function spool(x, y, z, size, h, thread) {
    for (const at of [y, y + h - 0.75]) box(x, at, z, size, 0.75, size, spruce);
    box(x + 0.4, y + 0.75, z + 0.4, size - 0.8, h - 1.5, size - 0.8, thread);
    box(x + size / 2 - 0.5, y + h, z + size / 2 - 0.5, 1, 0.3, 1, shadow);
  }
  spool(9.25, 3, 10.75, 2.75, 4, red);
  spool(9.25, 3, 7, 2.75, 4, braid);
  // Hemmed cloth and the two iron rests for the rod.
  box(0, 14, 0, 16, 2, 15, spruce);
  for (const x of [0, 12]) box(x, 14, 15, 4, 2, 1, spruce);
  box(4, 16, 4, 8, 0.2, 12, solid(7), ['angler_mat', 0, 2, 8, 12]);
  box(4, 14, 15, 8, 2, 1, solid(1), solid(1), ['angler_mat', 0, 14, 8, 2]);
  spool(0.75, 16, 1, 4, 5.5, braid);
  for (const x of [2, 12]) {
    box(x - 0.6, 16, 5.5, 2.2, 0.7, 3, solid(2));
    box(x, 16.7, 6.45, 1, 2.3, 1.1, solid(3));
    box(x - 0.25, 19, 5.9, 1.5, 0.6, 2.2, solid(9));
    for (const z of [5.9, 7.6]) box(x - 0.25, 19.5, z, 1.5, 1.1, 0.5, solid(3));
  }
  // Cork grip, copper wraps, tapered blank, bail and crank.
  box(0.05, 19.6, 6.46, 4.7, 1.08, 1.08, solid(8));
  box(4.75, 19.75, 6.6, 5.5, 0.8, 0.8, shadow);
  box(10.25, 19.88, 6.72, 5.65, 0.55, 0.55, shadow);
  for (const x of [4.15, 15.35]) box(x, 19.56, 6.41, 0.5, 1.17, 1.17, brass);
  for (const x of [7.9]) box(x, 19.63, 6.47, 0.5, 1.06, 1.06, red);
  box(5.5, 18.75, 6.7, 1.2, 1, 1, iron);
  box(4.9, 16.75, 6.25, 2.5, 2.5, 2, iron);
  box(5.2, 17, 8.25, 2, 2, 1.25, braid);
  box(4.95, 16.75, 9.5, 2.5, 2.5, 0.4, solid(9));
  box(5.55, 17.4, 9.9, 1.2, 1.2, 0.35, solid(2));
  box(6, 17.8, 10.25, 2.2, 0.5, 0.5, solid(10));
  box(7.7, 17.55, 10.75, 0.85, 0.95, 0.9, red);
  // Taut thread from the spool to the tip, with a red and white float.
  box(2.7, 20.95, 3, 0.18, 0.18, 4, solid(5));
  box(2.7, 20.95, 6.95, 12.95, 0.18, 0.18, solid(5));
  for (const x of [7.4, 11.25, 15.35]) box(x, 20.7, 6.92, 0.5, 0.4, 0.25, solid(2));
  box(15.16, 18.25, 6.95, 0.18, 2.8, 0.18, solid(5));
  box(14.5, 17.4, 6.25, 1.5, 1, 1.5, red);
  box(14.5, 16.65, 6.25, 1.5, 0.75, 1.5, ivory);
  box(15, 16, 6.75, 0.5, 0.65, 0.5, iron);
  return {
    parent: 'minecraft:block/block',
    textures: {
      particle: '#spruce',
      ...Object.fromEntries(Object.keys(benchTiles).map((k) => [k, 'angler:block/' + k])),
    },
    elements,
  };
}
const benchBlock = workbenchBlock();
function drawCuboids(block, tiles, patch) {
  const axes = [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
  ];
  for (const { from, to, faces, rotation } of block.elements) {
    const t = ((rotation?.angle ?? 0) * Math.PI) / 180;
    const turn = ([x, y, z]) => [x * Math.cos(t) - y * Math.sin(t), x * Math.sin(t) + y * Math.cos(t), z];
    const size = sub3(to, from);
    for (const [i, dir] of ['west', 'east', 'down', 'up', 'north', 'south'].entries()) {
      const axis = i >> 1,
        sign = i % 2 ? 1 : -1;
      const x = axis === 0 ? 2 : 0,
        y = axis === 1 ? 2 : 1;
      const [u, v, U, V] = faces[dir].uv;
      const name = faces[dir].texture.slice(1);
      const cols = Math.ceil(U - u),
        rows = Math.ceil(V - v);
      const a = mul3(axes[x], size[x] / cols),
        b = mul3(axes[y], size[y] / rows);
      for (let j = 0; j < rows; j++)
        for (let k = 0; k < cols; k++) {
          const point = from.slice();
          if (sign > 0) point[axis] = to[axis];
          point[x] += a[x] * (['north', 'east'].includes(dir) ? cols - k - 0.5 : k + 0.5);
          point[y] += b[y] * (dir === 'up' ? j + 0.5 : rows - j - 0.5);
          const tx = Math.floor(u + ((k + 0.5) * (U - u)) / cols),
            ty = Math.floor(v + ((j + 0.5) * (V - v)) / rows);
          const uv = [name, tx, ty];
          const outward = cross3(a, b)[axis] * sign > 0;
          const pos = rotation ? add3(rotation.origin, turn(sub3(point, rotation.origin))) : point;
          patch(pos, turn(outward ? a : mul3(a, -1)), turn(b), tiles[name][ty * 16 + tx], uv);
        }
    }
  }
}
