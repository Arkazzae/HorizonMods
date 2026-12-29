// Block models on a floor of flesh. The hash is { cols, views: [{ prop, yaw, pitch, ground }] }.
(async () => {
  const canvas = document.getElementById('c');
  [canvas.width, canvas.height] = [innerWidth, innerHeight];
  const stage = new Stage(canvas);
  const { names, frames, png } = DATA.tiles;
  const atlas = await stage.texture(png);
  const { cols, views } = JSON.parse(decodeURIComponent(location.hash.slice(1)));
  const [w, h] = [Math.floor(canvas.width / cols), Math.floor(canvas.height / Math.ceil(views.length / cols))];
  const cube = (tile) => ({ elements: [{ from: [0, 0, 0], to: [16, 16, 16], faces: Object.fromEntries(Object.keys(FACES).map((s) => [s, { uv: [0, 0, 16, 16], texture: '#' + tile }])) }] });
  views.forEach((view, i) => {
    const verts = [];
    const roof = view.roof;
    for (const a of [-1, 0, 1]) for (const b of [-1, 0, 1]) bake(verts, names, cube(view.ground ?? 'brood_flesh'), [a * 16, roof ? 16 : -16, b * 16]);
    if (view.prop) bake(verts, names, { elements: DATA.props[view.prop], textures: { all: 'x/' + (view.tile ?? view.prop) } });
    // The atlas has a row for every step of the loop.
    for (let at = 7; at < verts.length; at += STRIDE) verts[at] = (verts[at] + (view.step ?? 0)) / frames;
    const [yaw, pitch, dist] = [(view.yaw ?? 25) * RAD, (view.pitch ?? (roof ? -8 : 30)) * RAD, view.dist ?? 56];
    const at = [8, roof ? 8 : 6, 8];
    const eye = [at[0] + Math.sin(yaw) * Math.cos(pitch) * dist, at[1] + Math.sin(pitch) * dist, at[2] + Math.cos(yaw) * Math.cos(pitch) * dist];
    stage.begin({ eye, at, fov: 26, area: [(i % cols) * w, canvas.height - (((i / cols) | 0) + 1) * h, w - 3, h - 3] });
    stage.draw(stage.mesh(verts), 1, atlas);
  });
  document.title = 'ready';
})();
