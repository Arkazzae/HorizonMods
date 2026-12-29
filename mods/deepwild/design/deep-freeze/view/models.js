// Block models as meshes for the engine of Hot Springs, with the light that the game gives to each side.
const SHADE = { up: 1, down: 0.5, north: 0.8, south: 0.8, east: 0.6, west: 0.6 };
const FACES = {
  up: [[0, 1, 0], (f, t) => [[f[0], t[1], f[2]], [t[0], t[1], f[2]], [t[0], t[1], t[2]], [f[0], t[1], t[2]]]],
  down: [[0, -1, 0], (f, t) => [[f[0], f[1], t[2]], [t[0], f[1], t[2]], [t[0], f[1], f[2]], [f[0], f[1], f[2]]]],
  south: [[0, 0, 1], (f, t) => [[f[0], t[1], t[2]], [t[0], t[1], t[2]], [t[0], f[1], t[2]], [f[0], f[1], t[2]]]],
  north: [[0, 0, -1], (f, t) => [[t[0], t[1], f[2]], [f[0], t[1], f[2]], [f[0], f[1], f[2]], [t[0], f[1], f[2]]]],
  east: [[1, 0, 0], (f, t) => [[t[0], t[1], t[2]], [t[0], t[1], f[2]], [t[0], f[1], f[2]], [t[0], f[1], t[2]]]],
  west: [[-1, 0, 0], (f, t) => [[f[0], t[1], f[2]], [f[0], t[1], t[2]], [f[0], f[1], t[2]], [f[0], f[1], f[2]]]],
};
const apply = (m, [x, y, z], w = 1) => [0, 1, 2].map((r) => m[r] * x + m[4 + r] * y + m[8 + r] * z + m[12 + r] * w);
/** Adds a model to `out`. `names` are the tiles of the atlas, `at` the corner of the block in pixels, `turn` the x and y of a blockstate. */
function bake(out, names, { textures = {}, elements }, at = [0, 0, 0], [tx, ty] = [0, 0], light = 1) {
  const spin = M.mul(M.bone([8, 8, 8], [0, -ty, 0], [1, 1, 1]), M.bone([0, 0, 0], [-tx, 0, 0], [1, 1, 1]));
  const whole = M.mul(spin, M.bone([-8, -8, -8], [0, 0, 0], [1, 1, 1]));
  for (const { from, to, faces, rotation: r, light_emission: glow, shade } of elements) {
    const o = r?.origin ?? [0, 0, 0];
    const own = M.mul(M.bone(o, r ? [r.x, r.y, r.z] : [0, 0, 0], [1, 1, 1]), M.bone(o.map((v) => -v), [0, 0, 0], [1, 1, 1]));
    const m = M.mul(whole, own);
    for (const [side, { uv: [u0, v0, u1, v1], texture }] of Object.entries(faces)) {
      const [n, corners] = FACES[side];
      const normal = apply(m, n, 0);
      const [ax, ay, az] = normal.map(Math.abs);
      const facing = ay >= ax && ay >= az ? (normal[1] > 0 ? 'up' : 'down') : ax > az ? 'east' : 'north';
      const lit = glow ? Math.max(light, 0.45 + (0.55 * glow) / 15) * 1.12 : light * (shade === false ? 1 : SHADE[facing]);
      const tile = names.indexOf(texture === '#all' ? textures.all.split('/')[1] : texture.slice(1));
      const e = 0.01;
      const [du, dv] = [Math.sign(u1 - u0) * e, Math.sign(v1 - v0) * e];
      const uv = [[u0 + du, v0 + dv], [u1 - du, v0 + dv], [u1 - du, v1 - dv], [u0 + du, v1 - dv]].map(([u, v]) => [(tile * 16 + u) / (names.length * 16), v / 16]);
      corners(from, to).forEach((p, k) => out.push(...apply(m, p).map((v, i) => v + at[i]), ...normal, ...uv[k], lit, lit, lit, 1, 0, 0, 0, 0));
    }
  }
}
