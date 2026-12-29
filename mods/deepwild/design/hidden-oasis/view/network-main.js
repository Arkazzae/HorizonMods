// The page of the cave network. `#{"view":"walk","seed":3,"mode":"night","t":20}` stops it for a picture.
const VIEWS = {
  net: { name: 'Cała sieć', kind: 'out', yaw: 0.62, pitch: 0.62, text: 'Dwie pętle spotykają się w oazie, więc nigdy nie wracasz tą samą drogą. Dno wszędzie opada w stronę wody.' },
  map: { name: 'Z góry', kind: 'out', yaw: 0, pitch: 1.5, text: 'Szkło na pustyni zdradza, co jest pod spodem: idąc od jednego fulgurytu do drugiego, idziesz dokładnie nad tunelem.' },
  side: { name: 'Z boku', kind: 'out', yaw: 0, pitch: 0.04, text: 'Wchodzisz kanionem i zjeżdżasz po piasku w Klepsydrze. Studnia nad cysterną to skrót: skok prosto do wody.' },
  walk: { name: 'Spacer', kind: 'walk', text: 'Cała trasa oczami gracza. Prowadzi światło: z każdej jasnej plamy widać następną. Przeciągnij, żeby się rozejrzeć.' },
  oasis: { name: 'Oaza', kind: 'room', up: 7, look: 4, text: 'Środek sieci. Tu wracają wszystkie drogi, tu rosną palmy i tu jest jedyna woda, z której piją zwierzęta.' },
  cistern: { name: 'Lustrzana Cysterna', kind: 'room', up: 3.4, look: 4, text: 'Jeden słup słońca ze starej studni wpada w wodę, a resztę sali oświetlają same odbicia. Przechodzi się po kamieniach.' },
  glass: { name: 'Szklany Las', kind: 'room', up: 3.4, look: 5, text: 'Piorun trafia tu najczęściej. Najlepsze miejsce na zbieranie fulgurytu, a w burzę rozbłyska cały las naraz.' },
  hourglass: { name: 'Klepsydra', kind: 'room', up: 20, look: 9, text: 'Łączy pustynię z dołem. W dół zsuwasz się po piasku, w górę wracasz półką, która wije się po ścianie.' },
  funnels: { name: 'Pole Lejów', kind: 'room', up: 7, look: -2, text: 'Trzy mrówkolwy i przejście środkiem. Światło pada obok lejów, więc uważny gracz zawsze je zobaczy.' },
  caravan: { name: 'Zaginiona Karawana', kind: 'room', up: 4.6, look: 1, text: 'Jedyna ślepa odnoga, i zawsze z nagrodą: beczki i podejrzany piasek do odkopania pędzlem.' },
};
const WAY = { canyon: 'Kanion', oasis: 'Oaza', cistern: 'Lustrzana Cysterna', glass: 'Szklany Las', hourglass: 'Klepsydra', funnels: 'Pole Lejów' };
const PACE = 8;
const count = (n, one, few, many) => `${n} ${n === 1 ? one : n % 10 > 1 && n % 10 < 5 && (n % 100 < 12 || n % 100 > 14) ? few : many}`;
(async () => {
  const canvas = document.getElementById('c');
  const wait = document.querySelector('.wait');
  const stage = new Stage(canvas);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  const pause = () => new Promise((done) => setTimeout(done, 30));
  await pause();
  const [atlas, grouse, antlion, lacewing] = await Promise.all([paint(stage), ...[0, 2, 3].map((i) => new Mob(stage, DATA.mobs[i]).load())]);
  const fx = particles(stage, atlas);
  const { air, glow, speck } = fx;
  const { now, daytime } = sunlight(fixed?.mode, !!fixed);
  let light = daytime(0, 0);

  /* ---- one network ---- */
  let world, mesh, tags, rail;
  const free = (m) => m && (stage.gl.deleteBuffer(m.buffer), stage.gl.deleteVertexArray(m.vao));
  function load(seed) {
    world = new Network(seed);
    const parts = cast(world);
    Object.values(mesh ?? {}).forEach(free);
    mesh = Object.fromEntries(Object.entries(parts).map(([name, list]) => [name, stage.mesh(list)]));
    // The camera follows the path on a smooth line, at an even pace.
    const p = world.path;
    const at = (i) => p[Math.min(p.length - 1, Math.max(0, i))];
    const smooth = (i, f, k) => { const [a, b, c, d] = [-1, 0, 1, 2].map((n) => at(i + n)[k]); return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3); };
    rail = (far) => { far = Math.min(world.long - 0.01, Math.max(0, far)); let i = p.findIndex((q) => q.at > far) - 1; if (i < 0) i = p.length - 2; const f = (far - p[i].at) / (p[i + 1].at - p[i].at); return { p: ['x', 'y', 'z'].map((k) => smooth(i, f, k) * 16), room: at(f > 0.5 ? i + 1 : i).room }; };
    tags?.forEach(([e]) => e.remove());
    const label = (text, point) => { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: text, hidden: true }); canvas.parentElement.append(e); return [e, point.map((v) => v * 16)]; };
    const river = world.ways.find((w) => w.river).cells;
    const [mid, gate] = [river[Math.floor(river.length / 2)], world.canyon[Math.floor(world.canyon.length * 0.72)]];
    tags = [
      ...Object.values(world.rooms).map((r) => label(r.name, [r.x, r.key === 'hourglass' ? DEEP + HOURGLASS.roof + 3 : r.y + r.size[1] * 1.2 + 2, r.z])),
      label('Kanion', [gate.x, gate.y + 14, gate.z]),
      label('Stara studnia', [world.well.x, world.well.top + 4, world.well.z]),
      label('Podziemna rzeka', [mid.x, mid.y + 9, mid.z]),
    ];
    draft();
  }
  const litBy = ([s, l]) => BASE.map((v, i) => Math.min(1.3, v * 1.5 + s * light.sky[i] * 1.05 + l * light.lamp[i]));
  const lit = (p) => litBy(world.shine([p.map((v) => Math.floor(v / 16 + 0.01))]));
  const heading = (dx, dz) => Math.atan2(dx, dz) / RAD;
  const draw = (mob, clip, t, feet, yaw, size = 1, skin = 0) => mob.draw(mob.pose(clip, t, place(feet, yaw, size)), skin, lit([feet[0], feet[1] + 6, feet[2]]));

  /* ---- a small map, one pixel to a block ---- */
  const chart = Object.assign(document.createElement('canvas'), { className: 'chart', width: SIZE[0], height: SIZE[2] });
  chart.setAttribute('aria-hidden', 'true');
  const dot = Object.assign(document.createElement('i'), { className: 'dot' });
  const inset = Object.assign(document.createElement('div'), { className: 'inset', hidden: true });
  const where = Object.assign(document.createElement('b'), { className: 'where' });
  inset.append(chart, dot, where);
  canvas.parentElement.append(inset);
  function draft() {
    const pen = chart.getContext('2d');
    const { W, L, cells } = world;
    const out = pen.createImageData(W, L);
    for (let z = 0; z < L; z++) for (let x = 0; x < W; x++) {
      // The lowest floor of the column, as if the desert were lifted off.
      let y = 2;
      while (y < DEEP + 50 && cells[world.id(x, y, z)] > WATER) y++;
      if (y >= DEEP + 50) continue;
      const wet = cells[world.id(x, y, z)] === WATER;
      const s = 0.62 + 0.4 * Math.min(1, world.sky[world.id(x, y + 1, z)] / 14) + ((x ^ z) & 1) * 0.03;
      const c = wet ? [58, 140, 150] : y > DEEP + 4 ? [196, 110, 62] : [226, 204, 148];
      out.data.set([...c.map((v) => v * s), 255], (z * W + x) * 4);
    }
    pen.putImageData(out, 0, 0);
    pen.fillStyle = '#fff6d8';
    for (const [x, , z] of world.beams) pen.fillRect(Math.floor(x), Math.floor(z), 2, 2);
  }

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 40 };
  const walk = { far: 0, on: true, yaw: 0, pitch: 0 };
  let view = VIEWS[fixed?.view] ? fixed.view : 'net';
  /** From outside all of the network fits into the picture, with room for the names, on any screen. */
  function fit({ yaw, pitch }) {
    const [right, ahead] = [[Math.cos(yaw), 0, -Math.sin(yaw)], [-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)]];
    const up = [right[1] * ahead[2] - right[2] * ahead[1], right[2] * ahead[0] - right[0] * ahead[2], right[0] * ahead[1] - right[1] * ahead[0]];
    const dot3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    const points = [...world.canyon.map((c) => [c.x, TOP, c.z]), ...world.surface.map(([x, z]) => [x, TOP + 2, z])];
    for (const { x, y, z, size: [a, b, c] } of Object.values(world.rooms)) for (const i of [-1, 1]) for (const j of [-0.2, 1.1]) for (const k of [-1, 1]) points.push([x + i * a, y + j * b, z + k * c]);
    const fov = 36;
    const [w, h] = [canvas.clientWidth, canvas.clientHeight];
    const spread = Math.min(100, (2 * Math.atan((Math.tan((fov * RAD) / 2) * 1.7 * h) / Math.min(w, 1.7 * h))) / RAD);
    const tall = Math.tan((spread * RAD) / 2);
    const broad = (tall * w) / h;
    const flat = points.map((p) => [dot3(p, right), dot3(p, up), dot3(p, ahead)]);
    // The lowest distance at which every point is inside, found by halving.
    const box = (dist) => {
      const mid = dot3([MID, 40, MID], ahead) - dist;
      const [x, y] = [0, 1].map((i) => { const s = i ? tall * 0.86 : broad * 0.94; const lo = Math.max(...flat.map((p) => p[i] - (p[2] - mid) * s)); const hi = Math.min(...flat.map((p) => p[i] + (p[2] - mid) * s)); return [(lo + hi) / 2, lo <= hi]; });
      return { ok: x[1] && y[1] && Math.min(...flat.map((p) => p[2])) > mid + 10, x: x[0], y: y[0] };
    };
    let [near, far] = [60, 1200];
    for (let i = 0; i < 24; i++) { const d = (near + far) / 2; if (box(d).ok) far = d; else near = d; }
    const { x, y } = box(far);
    const deep = dot3([MID, 40, MID], ahead);
    Object.assign(cam, { yaw, pitch, fov, dist: far * 16, at: [0, 1, 2].map((i) => (right[i] * x + up[i] * y + ahead[i] * deep) * 16) });
  }
  function aim(key) {
    const v = VIEWS[key];
    if (v.kind === 'out') { fit(v); return; }
    if (v.kind === 'walk') { Object.assign(walk, { far: 0, on: true, yaw: 0, pitch: 0, ahead: null }); return; }
    const r = world.rooms[key];
    const goal = key === 'funnels' ? world.traps[0] : r;
    const at = [goal.x, r.y + v.look, goal.z];
    // Around the funnel, so that the one who lives in it can be seen.
    const eye = world.stand(goal === r ? r : { ...goal, y: r.y, size: [11, 0, 11] }, at, v.up);
    const d = eye.map((c, i) => c - at[i]);
    Object.assign(cam, { dist: Math.hypot(...d) * 16, yaw: Math.atan2(d[0], d[2]), pitch: Math.asin(d[1] / Math.hypot(...d)), at: at.map((c) => c * 16), fov: 68 });
  }

  /* ---- who is on the way ---- */
  function guide(time) {
    // A bird flies ahead with water in its feathers. After dark a lacewing takes its place.
    const lead = Math.min(world.long - 1, walk.far + 9 + Math.sin(time * 0.6) * 1.4);
    const [a, b] = [rail(lead).p, rail(lead + 0.6).p];
    const feet = [a[0], a[1] - 7 + Math.sin(time * 1.7) * 5, a[2]];
    const yaw = heading(b[0] - a[0], b[2] - a[2]);
    if (now.dark > 0.5) { draw(lacewing, 'fly', time, feet, yaw, 0.9); return; }
    draw(grouse, time % 3 < 2.2 ? 'fly' : 'glide', time, feet, yaw, 1);
    for (let i = 0; i < 14; i++) { const s = (time * 1.3 + i / 14) % 1; const q = rail(lead - s * 3).p; speck([q[0] + (rnd(i, 73) - 0.5) * 7, q[1] - 5 - s * s * 44, q[2] + (rnd(i, 74) - 0.5) * 7], 0.5, [0.55, 0.9, 1, 0.9]); }
  }
  const traps = (time) => world.traps.forEach(({ x, y, z }, i) => draw(antlion, (time + i * 2.3) % 7 > 5.6 ? 'toss' : 'lurk', (time + i * 2.3) % 7 > 5.6 ? ((time + i * 2.3) % 7) - 5.6 : time, [x * 16, (world.under(x, y + 3, z) - 0.6) * 16, z * 16], i * 130, 1.1));

  function frame(time, dt = 0) {
    light = daytime(time, dt);
    const v = VIEWS[view];
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    let { at, fov } = cam;
    let eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    const outside = v.kind === 'out';
    if (v.kind === 'walk') {
      if (walk.on) walk.far += dt * PACE;
      if (walk.far >= world.long) walk.far = 0;
      const here = rail(walk.far);
      const [near, next] = [rail(walk.far + 5).p, rail(walk.far + 9).p];
      eye = here.p;
      const d = near.map((c, i) => (c + next[i]) / 2 - eye[i]);
      // The head turns a little slower than the way does.
      if (dt && walk.on && walk.ahead) d.forEach((c, i) => (d[i] = walk.ahead[i] + (c - walk.ahead[i]) * Math.min(1, dt * 2.6)));
      walk.ahead = d;
      const yaw = Math.atan2(d[0], d[2]) + walk.yaw;
      const pitch = Math.max(-0.75, Math.atan2(d[1], Math.hypot(d[0], d[2])) * 0.8) + walk.pitch;
      at = [eye[0] + Math.sin(yaw) * Math.cos(pitch) * 100, eye[1] + Math.sin(pitch) * 100, eye[2] + Math.cos(yaw) * Math.cos(pitch) * 100];
      fov = 72;
      dot.style.transform = `translate(${(eye[0] / 16 / SIZE[0]) * 100}cqw,${(eye[2] / 16 / SIZE[2]) * 100}cqw) translate(-50%,-50%)`;
      const name = WAY[here.room] ?? 'Suche koryto';
      if (where.textContent !== name) where.textContent = name;
    }
    const wide = 1.7;
    fov = w / h > wide ? fov : Math.min(100, (2 * Math.atan((Math.tan((fov * RAD) / 2) * wide * h) / w)) / RAD);
    const range = outside ? [200, 12000] : [2, 5000];
    const back = outside ? mix([0.075, 0.058, 0.045], now.fog, 0.12) : now.fog.map((c, i) => c * 0.55 + now.flash * [0.12, 0.14, 0.18][i]);
    stage.begin({ eye, at, fov, time, fog: back, far: outside ? [1e5, 2e5] : [380, 1500], range });
    const pools = world.pools.map(([x, y, z, r]) => [x * 16, (y - 0.1) * 16, z * 16, r * 16]);
    const s = outside ? 1.35 : 1;
    stage.lights({ sky: light.sky.map((c) => c * s), lamp: light.lamp, core: light.core, pools });
    fx.face(eye, at);
    const lens = M.mul(M.lens(fov, w / h, ...range), M.look(eye, at));
    // Names that would lie on each other move up.
    const taken = [];
    for (const tag of tags) {
      const [e, point] = tag;
      if (e.hidden === outside) e.hidden = !outside;
      if (!outside) continue;
      tag[2] ??= e.offsetWidth + 10;
      const c = [0, 1, 3].map((r) => lens[r] * point[0] + lens[4 + r] * point[1] + lens[8 + r] * point[2] + lens[12 + r]);
      const half = tag[2] / 2;
      const left = Math.min(canvas.clientWidth - half, Math.max(half, ((c[0] / c[2] + 1) / 2) * canvas.clientWidth));
      let top = Math.max(22, ((1 - c[1] / c[2]) / 2) * canvas.clientHeight);
      for (let i = 0; i < taken.length; i++) if (Math.abs(taken[i][0] - left) < taken[i][2] + half && Math.abs(taken[i][1] - top) < 21) { top = taken[i][1] - 21.5; i = -1; }
      taken.push([left, top, half]);
      e.style.transform = `translate(${left}px,${top}px) translate(-50%,-100%)`;
    }
    stage.draw(mesh.solid, 1, atlas, { open: true });
    stage.draw(mesh.extra, 1, atlas);
    if (outside) stage.draw(mesh.veins, 1, atlas);
    const power = now.mode === 'day' ? 1 : now.mode === 'night' ? 0.55 : 0.2 + now.flash * 1.6;
    if (!outside) {
      if (v.kind === 'walk') guide(time);
      if (view === 'funnels' || view === 'walk') traps(time);
      if (view === 'oasis') for (let i = 0; i < 3; i++) { const a = time * 0.42 + i * 0.5; const { x, y, z } = world.rooms.oasis; if (now.dark < 0.5) draw(grouse, (time + i) % 5 < 3.2 ? 'fly' : 'glide', time + i * 0.13, [(x + Math.sin(a) * (13 - i)) * 16, (y + 13 + Math.sin(a * 2 + i) - i * 0.7) * 16, (z + Math.cos(a) * (10 - i)) * 16], heading(Math.cos(a) * 13, -Math.sin(a) * 10), 1, i % 2); }
    }
    stage.draw(mesh.water, 2, atlas);
    // Close to the camera only the shafts around it, and the one that the sun sends down the well.
    const near = outside ? world.beams : world.beams.filter(([x, , z]) => Math.hypot(x * 16 - eye[0], z * 16 - eye[2]) < 1100);
    sunbeams(near, fx, light, power * (outside ? 1.5 : 1), time, outside ? 0 : 260);
    const { x, z, low, top } = world.well;
    for (let k = 0; k < 4; k++) { const a = k * 45 * RAD; const [dx, dz] = [Math.cos(a) * 24, Math.sin(a) * 24]; glow.quad([[x * 16 - dx, top * 16, z * 16 - dz], [x * 16 + dx, top * 16, z * 16 + dz], [x * 16 + dx * 1.3, low * 16, z * 16 + dz * 1.3], [x * 16 - dx * 1.3, low * 16, z * 16 - dz * 1.3]], uvOf('beam'), [...light.core.map((c) => c / 1.6), 0.13 * power]); }
    sandfalls(world, outside ? [] : world.falls.filter((f) => Math.hypot(f.x * 16 - eye[0], f.z * 16 - eye[2]) < 900), fx, litBy, time);
    glow.draw({ add: true });
    air.draw();
  }

  /* ---- hands on ---- */
  const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
  const group = (className, label, ...kids) => { const e = make('div', { className }, ...kids); e.setAttribute('role', 'group'); e.setAttribute('aria-label', label); return e; };
  const button = (textContent, onclick) => make('button', { type: 'button', textContent, onclick });
  const press = (list, key) => Object.entries(list).forEach(([k, b]) => b.setAttribute('aria-pressed', k === key));
  const text = make('p', {});
  const facts = make('p', { className: 'facts' });
  const go = button('Stop', () => { walk.on = !walk.on; go.textContent = walk.on ? 'Stop' : 'Idź dalej'; });
  const other = button('Wylosuj inną sieć', async () => {
    other.disabled = true;
    wait.hidden = false;
    await pause();
    await pause();
    load(world.seed + 1);
    wait.hidden = true;
    other.disabled = false;
    show(view);
  });
  const acts = group('row acts', 'Sieć', other, go);
  const times = Object.fromEntries(Object.entries(TIMES).map(([key, label]) => [key, button(label, () => ((now.mode = key), press(times, key)))]));
  const tabs = Object.fromEntries(Object.entries(VIEWS).map(([key, v]) => [key, button(v.name, () => show(key))]));
  function show(key) {
    view = key;
    aim(key);
    press(tabs, key);
    text.textContent = VIEWS[key].text;
    const { long, lights, darkest } = world.measure();
    const walkTime = Math.round(long / 4.317);
    facts.textContent = `Sieć nr ${world.seed}: trasa ${count(long, 'blok', 'bloki', 'bloków')}, czyli ok. ${Math.floor(walkTime / 60)} min ${walkTime % 60} s marszu. ${count(lights, 'fulguryt', 'fulguryty', 'fulgurytów')}, najdłużej w półmroku ${count(darkest, 'blok', 'bloki', 'bloków')}.`;
    inset.hidden = VIEWS[key].kind !== 'walk';
    go.hidden = VIEWS[key].kind !== 'walk';
    go.textContent = 'Stop';
  }
  document.body.append(make('div', { className: 'panel' }, group('row', 'Widok', ...Object.values(tabs)), make('div', { className: 'about' }, make('div', { className: 'words' }, text, facts), acts, group('row time', 'Pora', ...Object.values(times)))));
  press(times, now.mode);
  load(fixed?.seed ?? 3);
  show(view);
  if (fixed) {
    if (fixed.far) walk.far = fixed.far;
    if (fixed.cam) Object.assign(cam, fixed.cam);
    frame(fixed.t ?? 3);
    wait.hidden = true;
    document.title = 'ready';
    return;
  }
  frame(0);
  wait.hidden = true;
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(VIEWS[view].kind === 'out' ? 9000 : 700, Math.max(VIEWS[view].kind === 'out' ? 500 : 40, cam.dist * by)));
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
    const [dx, dy] = [(e.clientX - was[0]) * 0.006, (e.clientY - was[1]) * 0.006];
    if (VIEWS[view].kind === 'walk') { walk.yaw += dx; walk.pitch = Math.min(1.2, Math.max(-1, walk.pitch + dy)); return; }
    cam.yaw -= dx;
    cam.pitch = Math.min(1.5, Math.max(-0.5, cam.pitch + dy));
  };
  canvas.addEventListener('wheel', (e) => (e.preventDefault(), zoom(Math.exp(e.deltaY * 0.001))), { passive: false });
  addEventListener('keydown', (e) => { if (e.key === ' ' && VIEWS[view].kind === 'walk' && e.target.tagName !== 'BUTTON') (e.preventDefault(), go.click()); });
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  let last = performance.now();
  let time = 0;
  const loop = (at) => {
    const dt = Math.min(0.1, Math.max(0, (at - last) / 1000)) * (calm.matches ? 0.35 : 1);
    last = at;
    time += dt;
    frame(time, dt);
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
  setTimeout(() => (document.body.dataset.ready = 'yes'), 1500);
})();
