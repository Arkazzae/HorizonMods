// The page: the nest, everybody who lives in it, and the buttons. `#{"view":"hall","t":3}` stops it for a picture.
(async () => {
  const canvas = document.getElementById('c');
  const stage = new Stage(canvas);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  const nest = new Nest();
  const mobs = {};
  const [atlas] = await Promise.all([stage.texture(DATA.tiles.png), ...DATA.mobs.map(async (m) => (mobs[m.id] = await new Mob(stage, m).load()))]);
  const built = build(nest);
  const [solid, wet] = [stage.mesh(built.solid), stage.mesh(built.wet)];

  /* ---- who lives here ---- */
  const cast = DATA.cast.map((c) => {
    const [x, y, z] = c.gate ? [nest.gate[0], nest.gate[1], nest.gate[2] + 1.375] : c.at;
    const ground = c.gate ? y : nest.floor(Math.floor(x), Math.floor(z), y);
    return { ...c, feet: [x * 16, ground * 16, z * 16], light: nest.lit([[Math.floor(x), ground, Math.floor(z)], [Math.floor(x), ground + 1, Math.floor(z)]]), since: 0 };
  });
  const star = (id) => cast.find((c) => c.mob === id);
  const mother = star('brood_mother');

  /* ---- bubbles over the acid and dust in the air ---- */
  const COUNT = 260;
  const air = stage.mesh(new Float32Array(COUNT * 4 * STRIDE), true);
  const buffer = new Float32Array(COUNT * 4 * STRIDE);
  const pools = [];
  nest.each(1, (x, y, z) => nest.get(x, y, z) === ACID && nest.get(x, y + 1, z) === AIR && pools.push([x, y, z]));
  function motes(time, eye, at) {
    const back = eye.map((v, i) => v - at[i]);
    const len = Math.hypot(back[0], back[2]) || 1;
    const right = [back[2] / len, 0, -back[0] / len];
    const uv = uvOf('blank');
    for (let n = 0; n < COUNT; n++) {
      const [x, y, z] = pools[Math.floor(rnd(n, 1) * pools.length)];
      const life = 2.5 + rnd(n, 2) * 3;
      const f = (time / life + rnd(n, 3)) % 1;
      const p = [x * 16 + rnd(n, 4) * 16 + Math.sin(time + n) * 3 * f, y * 16 + 14 + f * (18 + rnd(n, 5) * 40), z * 16 + rnd(n, 6) * 16 + Math.cos(time * 0.8 + n) * 3 * f];
      const size = (0.35 + rnd(n, 7) * 0.45) * (1 - f * 0.4);
      [[-1, 1], [1, 1], [1, -1], [-1, -1]].forEach(([a, b], k) => buffer.set([p[0] + right[0] * a * size, p[1] + b * size, p[2] + right[2] * a * size, 0, 1, 0, ...uv[k], 0.9, 0.95, 0.35, (1 - f) * 0.9, 0, 0, 0, 0], (n * 4 + k) * STRIDE));
    }
    stage.update(air, buffer);
  }

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 50 };
  const aim = ({ eye, at, fov }) => {
    const d = eye.map((v, i) => v - at[i]);
    cam.dist = Math.hypot(...d) * 16;
    cam.yaw = Math.atan2(d[0], d[2]);
    cam.pitch = Math.asin(d[1] / Math.hypot(...d));
    cam.at = at.map((v) => v * 16);
    cam.fov = fov;
  };
  const visit = (id) => {
    const c = star(id);
    const { side, ...look } = DATA.looks[id];
    const [up, far, high] = [look.up, look.far, look.high].map((v) => v * (c.size ?? 1));
    const at = c.feet.map((v, i) => v / 16 + [0, up, 0][i]);
    // From the first side where no wall stands in between.
    const eyes = [0, -2 * side, 20, -20, 45, -90, 90, 180].map((more) => {
      const a = (c.yaw + side + more) * RAD;
      return [at[0] + Math.sin(a) * far, at[1] + high, at[2] + Math.cos(a) * far];
    });
    const clear = (eye) => Array.from({ length: 24 }, (_, i) => at.map((v, k) => Math.floor(v + ((eye[k] - v) * (i + 2)) / 24))).every((p) => nest.open(...p));
    aim({ at, eye: eyes.find(clear) ?? eyes[0], fov: 46 });
  };
  const go = (name) => (DATA.places[name] ? aim(DATA.places[name]) : visit(name));
  go(fixed?.view ?? 'hall');
  let spread = true;

  function frame(time) {
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    // On a tall screen the picture keeps its width.
    const fov = w > h ? cam.fov : Math.min(95, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * 1.15 * h) / w)) / RAD);
    // Sixteen steps of four ticks each; the beat runs outwards from the mother.
    stage.begin({ eye, at: cam.at, fov, time, fog: [0.05, 0.045, 0.075], far: [230, 1000], loop: [DATA.tiles.frames, (time * 5) % DATA.tiles.frames], heart: [...mother.feet, spread ? 0.011 : 0] });
    stage.draw(solid, 1, atlas);
    for (const c of cast) {
      const mob = mobs[c.mob];
      const clip = mob.model.clips[c.clip];
      let t = time - c.since + (c.shift ?? 0);
      if (!clip.loop && t > clip.length + 1.2 && !fixed) (c.clip = c.rest), (c.since = time), (t = 0);
      const bones = mob.pose(c.clip, Math.max(0, t), place(c.feet, c.yaw, c.size));
      mob.draw(bones, 0, c.light.map((v) => Math.min(1.15, 0.25 + v * 0.85)));
    }
    stage.draw(wet, 2, atlas);
    motes(time, eye, cam.at);
    stage.draw(air, 3, atlas);
  }
  if (fixed) {
    if (fixed.star) Object.assign(star(fixed.star.mob), fixed.star);
    if (fixed.cam) aim(fixed.cam);
    Object.assign(cam, fixed.orbit);
    frame(0);
    frame(fixed.t ?? 3);
    document.title = 'ready';
    return;
  }

  /* ---- hands on ---- */
  const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
  const choice = (label, items, pick, start) => {
    const buttons = items.map(([key, text]) => make('button', { type: 'button', textContent: text, onclick: (e) => (buttons.forEach((b) => b.setAttribute('aria-pressed', b === e.currentTarget)), pick(key)) }));
    buttons.forEach((b, i) => b.setAttribute('aria-pressed', items[i][0] === start));
    const row = make('div', { className: 'row' }, ...buttons);
    row.setAttribute('role', 'group');
    row.setAttribute('aria-label', label);
    return { row, clear: () => buttons.forEach((b) => b.setAttribute('aria-pressed', false)) };
  };
  let time = 0;
  const moves = make('div', { className: 'slot' });
  const showMoves = (id) => {
    const c = star(id);
    moves.replaceChildren(choice('Ruch', DATA.moves[id], (key) => { c.clip = key; c.since = time; c.shift = 0; if (mobs[id].model.clips[key].loop) c.rest = key; }, c.clip).row);
  };
  const places = choice('Miejsce', Object.entries(DATA.places).map(([k, p]) => [k, p.name]), (key) => { who.clear(); moves.replaceChildren(); go(key); }, 'hall');
  const who = choice('Stwór', Object.entries(DATA.looks).map(([k, l]) => [k, l.name]), (key) => { places.clear(); go(key); showMoves(key); });
  const beat = choice('Puls', [[true, 'Puls falą (Skyreach)'], [false, 'Puls naraz (bez shaderów)']], (key) => (spread = key), true);
  document.body.append(make('div', { className: 'panel' }, places.row, who.row, moves, beat.row));
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(620, Math.max(24, cam.dist * by)));
  canvas.onpointermove = (e) => {
    const was = held.get(e.pointerId);
    if (!was) return;
    held.set(e.pointerId, [e.clientX, e.clientY]);
    if (held.size === 2) {
      const [a, b] = [...held.values()];
      const gap = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (pinch) zoom(pinch / gap);
      pinch = gap;
      return;
    }
    cam.yaw -= (e.clientX - was[0]) * 0.006;
    cam.pitch = Math.min(1.35, Math.max(-0.6, cam.pitch + (e.clientY - was[1]) * 0.006));
  };
  canvas.addEventListener('wheel', (e) => (e.preventDefault(), zoom(Math.exp(e.deltaY * 0.001))), { passive: false });
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  let last = 0;
  const loop = (now) => {
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    time += calm.matches ? dt * 0.35 : dt;
    frame(time);
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
  setTimeout(() => (document.body.dataset.ready = 'yes'), 1500);
})();
