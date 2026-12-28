// Several looks at the mobs on one picture. The hash is a JSON list of { mob, clip, t, skin, yaw, pitch, dist, hide }.
(async () => {
  const canvas = document.getElementById('c');
  [canvas.width, canvas.height] = [innerWidth, innerHeight];
  const stage = new Stage(canvas);
  const mobs = {};
  for (const m of DATA.mobs) mobs[m.id] = await new Mob(stage, m).load();
  const { cols, views } = JSON.parse(decodeURIComponent(location.hash.slice(1)));
  const rows = Math.ceil(views.length / cols);
  const [w, h] = [Math.floor(canvas.width / cols), Math.floor(canvas.height / rows)];
  views.forEach((v, i) => {
    const mob = mobs[v.mob ?? DATA.mobs[0].id];
    const [yaw, pitch, dist, at] = [(v.yaw ?? 35) * RAD, (v.pitch ?? 22) * RAD, v.dist ?? 62, v.at ?? [0, 5, -2]];
    const eye = [at[0] + Math.sin(yaw) * Math.cos(pitch) * dist, at[1] + Math.sin(pitch) * dist, at[2] + Math.cos(yaw) * Math.cos(pitch) * dist];
    stage.begin({ eye, at, fov: 32, area: [(i % cols) * w, canvas.height - ((((i / cols) | 0) + 1) * h), w, h], fog: v.bg ?? ((i + ((i / cols) | 0)) % 2 ? [0.3, 0.32, 0.35] : [0.34, 0.36, 0.39]) });
    mob.draw(mob.pose(v.clip ?? 'idle', v.t ?? 0, place([0, 0, 0]), { hidden: v.hide }), v.skin ?? 0);
  });
  document.title = 'ready';
})();
