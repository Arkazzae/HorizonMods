// The page: the cave, three lizards and the things that move. `#{"view":"terraces","t":3}` stops it for a picture.
const HEAT = { default: 'Rdza', dusk: 'Zmierzch', cold: 'Zmarznięta' };
const SHOTS = {
  terraces: { name: 'Tarasy', eye: [36.2, 12.6, 42.5], at: [27.5, 8.2, 21.5], fov: 60 },
  chimney: { name: 'Komin', eye: [31, 8.2, 35], at: [26, 17.5, 15], fov: 66 },
};
(async () => {
  const canvas = document.getElementById('c');
  const stage = new Stage(canvas);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  const cave = new Cave();
  const [atlas, mob] = await Promise.all([stage.texture(DATA.tiles.png), new Mob(stage, DATA.mobs[0]).load()]);
  const built = build(cave);
  const [solid, water] = [stage.mesh(built.solid), stage.mesh(built.water)];
  const [cx, cz] = cave.spring;

  /* ---- who lives here ---- */
  const lizards = DATA.lizards.map((l) => {
    const [x, z] = l.at;
    const y = cave.top(Math.floor(x), Math.floor(z));
    const wet = cave.get(Math.floor(x), y, Math.floor(z)) === WATER;
    const feet = [x * 16, wet ? y * 16 + 14 - 5.5 : (y + 1) * 16, z * 16];
    return { ...l, feet, light: cave.shine([[Math.floor(x), y + 1, Math.floor(z)]]), since: 0 };
  });
  const star = lizards[0];

  /* ---- steam, snow and light ---- */
  const COUNT = { steam: 260, snow: 200, puff: 40 };
  const total = COUNT.steam + COUNT.snow + COUNT.puff;
  const air = stage.mesh(new Float32Array(total * 4 * STRIDE), true);
  const pools = [];
  for (let x = 0; x < W; x++) for (let z = 0; z < L; z++) { const y = cave.top(x, z); if (cave.get(x, y, z) === WATER) pools.push([x, y, z, cave.tiers[z * W + x]]); }
  const near = pools.flatMap((p) => Array(p[3] < 1 ? 4 : p[3] < 2 ? 2 : 1).fill(p));
  const buffer = new Float32Array(total * 4 * STRIDE);
  function weather(time, eye, at) {
    const back = eye.map((v, i) => v - at[i]);
    const len = Math.hypot(back[0], back[2]) || 1;
    const right = [back[2] / len, 0, -back[0] / len];
    let n = 0;
    const board = (p, size, tile, tint) => {
      const uv = uvOf(tile);
      [[-1, 1], [1, 1], [1, -1], [-1, -1]].forEach(([a, b], k) => {
        buffer.set([p[0] + right[0] * a * size, p[1] + b * size, p[2] + right[2] * a * size, 0, 1, 0, ...uv[k], ...tint, 0, 0, 0, 0], (n * 4 + k) * STRIDE);
      });
      n++;
    };
    for (let i = 0; i < COUNT.steam; i++) {
      const [x, y, z, k] = near[Math.floor(rnd(i, 1) * near.length)];
      const life = 5 + rnd(i, 2) * 5;
      const f = (time / life + rnd(i, 3)) % 1;
      const rise = f * (k ? 34 : 105) * (0.7 + rnd(i, 4) * 0.6);
      const pull = k ? 0.1 : 0.55;
      const p = [x * 16 + 8 + Math.sin(time * 0.5 + i) * 5 * f, y * 16 + 15 + rise, z * 16 + 8 + Math.cos(time * 0.4 + i * 2) * 5 * f];
      p[0] += (cx * 16 + 8 - p[0]) * pull * f;
      p[2] += (cz * 16 + 8 - p[2]) * pull * f;
      const c = cave.shine([p.map((v) => Math.floor(v / 16))]);
      board(p, 5 + f * (k ? 10 : 20), 'puff', [...c.map((v) => 0.35 + v * 0.65), Math.sin(f * Math.PI) * (k ? 0.13 : 0.17)]);
    }
    for (const [j, l] of lizards.entries())
      for (let i = 0; i < 10; i++) {
        if (n >= COUNT.steam + COUNT.puff) break;
        const f = (time * 0.42 + i / 10 + j * 0.3) % 1;
        const v = l.vent ?? l.feet;
        board([v[0] + Math.sin(i * 7 + time) * 2 * f, v[1] + f * 15, v[2] + Math.cos(i * 5 + time) * 2 * f], 1 + f * 3.4, 'puff', [1, 1, 1, l.skin === 2 ? 0 : (1 - f) * 0.42]);
      }
    for (let i = 0; i < COUNT.snow; i++) {
      const [a, r] = [rnd(i, 11) * 6.28, Math.sqrt(rnd(i, 12)) * 3.5 * 16];
      const f = (time * (0.05 + rnd(i, 13) * 0.03) + rnd(i, 14)) % 1;
      const y = (39 - f * 27.5) * 16;
      const melt = Math.min(1, (y / 16 - 11.6) / 4);
      board([cx * 16 + 8 + Math.cos(a) * r + Math.sin(time + i) * 5, y, cz * 16 + 8 + Math.sin(a) * r + Math.cos(time * 0.8 + i) * 5], 0.9 + rnd(i, 15) * 0.7, 'flake', [0.92, 0.97, 1.05, melt * 0.95]);
    }
    buffer.fill(0, n * 4 * STRIDE);
    stage.update(air, buffer);
  }
  // The shaft of daylight: planes that cross, brightest at the top.
  const shaft = [];
  for (const [i, wide] of [58, 44, 30].entries())
    for (let k = 0; k < 4; k++) {
      const a = (k * 45 + i * 15) * RAD;
      const [dx, dz] = [Math.cos(a) * wide, Math.sin(a) * wide];
      const [x, z] = [cx * 16 + 8, cz * 16 + 8];
      push(shaft, [[x - dx, 640, z - dz], [x + dx, 640, z + dz], [x + dx * 1.25, 168, z + dz * 1.25], [x - dx * 1.25, 168, z - dz * 1.25]], [0, 1, 0], uvOf('beam'), [[0.7, 0.85, 1, 0.085], [0.7, 0.85, 1, 0.085], [0.6, 0.8, 1, 0.05], [0.6, 0.8, 1, 0.05]]);
    }
  const beam = stage.mesh(shaft);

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
  const lizardShot = () => {
    const at = star.feet.map((v, i) => v / 16 + [0, 0.35, 0][i]);
    aim({ at, eye: [at[0] - 1.1, at[1] + 1.9, at[2] + 2.9], fov: 38 });
  };
  const go = (name) => (name === 'lizard' ? lizardShot() : aim(SHOTS[name]));
  go(fixed?.view ?? 'terraces');

  function frame(time) {
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    // On a tall screen the picture keeps its width.
    const fov = w > h ? cam.fov : Math.min(95, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * 1.15 * h) / w)) / RAD);
    stage.begin({ eye, at: cam.at, fov, time, fog: [0.13, 0.15, 0.19], far: [260, 1150] });
    stage.draw(solid, 1, atlas);
    for (const l of lizards) {
      let t = time - l.since + (l.shift ?? 0);
      const clip = mob.model.clips[l.clip];
      if (!clip.loop) t %= clip.length + 0.9;
      const bones = mob.pose(l.clip, Math.max(0, t), place(l.feet, l.yaw));
      l.vent = mob.point('vent', [3, 13, 4]);
      mob.draw(bones, l.skin, l.light.map((v) => Math.min(1.15, 0.36 + v * 0.9)));
    }
    stage.draw(water, 2, atlas);
    weather(time, eye, cam.at);
    stage.draw(beam, 3, atlas, { add: true });
    stage.draw(air, 3, atlas);
  }
  if (fixed) {
    if (fixed.star) Object.assign(star, fixed.star);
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
    const buttons = items.map(([key, text]) => make('button', { type: 'button', textContent: text, onclick: () => (buttons.forEach((b) => b.setAttribute('aria-pressed', b === buttons[items.findIndex(([k]) => k === key)])), pick(key)) }));
    buttons.forEach((b, i) => b.setAttribute('aria-pressed', items[i][0] === start));
    const row = make('div', { className: 'row' }, ...buttons);
    row.setAttribute('role', 'group');
    row.setAttribute('aria-label', label);
    return { row, press: (key) => buttons[items.findIndex(([k]) => k === key)].click() };
  };
  let time = 0;
  const views = choice('Kamera', [['terraces', 'Tarasy'], ['chimney', 'Komin'], ['lizard', 'Źródlarka']], go, 'terraces');
  const moves = choice('Ruch', DATA.moves, (key) => { star.clip = key; star.since = time; star.shift = 0; views.press('lizard'); }, star.clip);
  const looks = choice('Barwa', mob.model.skins.map((s, i) => [i, HEAT[s]]), (key) => { star.skin = key; views.press('lizard'); }, star.skin);
  document.body.append(make('div', { className: 'panel' }, views.row, moves.row, looks.row));
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(620, Math.max(34, cam.dist * by)));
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
    cam.pitch = Math.min(1.35, Math.max(-0.5, cam.pitch + (e.clientY - was[1]) * 0.006));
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
