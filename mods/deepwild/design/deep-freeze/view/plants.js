// Every plant in every stage on one picture. The hash is { rows: [[plant, stage…]], yaw, pitch }.
(async () => {
  const canvas = document.getElementById('c');
  [canvas.width, canvas.height] = [innerWidth, innerHeight];
  const stage = new Stage(canvas);
  const { names, png } = DATA.tiles;
  const atlas = await stage.texture(png);
  const { rows, yaw = 25, pitch = 30, dist = 58, fov = 26 } = JSON.parse(decodeURIComponent(location.hash.slice(1)));
  const cols = Math.max(...rows.map((r) => r.length - 1));
  const [w, h] = [Math.floor(canvas.width / cols), Math.floor(canvas.height / rows.length)];
  const cube = (tile) => ({ elements: [{ from: [0, 0, 0], to: [16, 16, 16], faces: Object.fromEntries(Object.keys(FACES).map((s) => [s, { uv: [0, 0, 16, 16], texture: '#' + tile }])) }] });
  rows.forEach(([name, ...stages], j) =>
    stages.forEach((s, i) => {
      const verts = [];
      const wall = name === 'echo_blossom' || name === 'ice_fan';
      const roof = name === 'cryococoon';
      for (const a of [-1, 0, 1]) for (const b of [-1, 0, 1]) bake(verts, names, cube('ground'), wall ? [a * 16, b * 16, -16] : [a * 16, roof ? 16 : -16, b * 16]);
      bake(verts, names, { ...DATA.plants[name][s], textures: { all: 'x/' + name } }, [0, 0, 0], name === 'echo_blossom' ? [90, 180] : [0, 0]);
      const tilt = roof ? -12 : wall ? Math.min(pitch, 22) : pitch;
      const at = [8, wall ? 8 : roof ? 9 : 6, wall ? 3 : 8];
      const eye = [at[0] + Math.sin(yaw * RAD) * Math.cos(tilt * RAD) * dist, at[1] + Math.sin(tilt * RAD) * dist, at[2] + Math.cos(yaw * RAD) * Math.cos(tilt * RAD) * dist];
      stage.begin({ eye, at, fov, area: [i * w, canvas.height - (j + 1) * h, w - 3, h - 3] });
      stage.draw(stage.mesh(verts), 1, atlas);
    }),
  );
  document.title = 'ready';
})();
