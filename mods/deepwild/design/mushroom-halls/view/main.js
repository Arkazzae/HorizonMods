// The page: the hall, who lives in it, and two tables with everything on them. `#{"view":"hall","t":3}` stops it for a
// picture; `act` presses a button first.
const KINDS = ['red', 'brown', 'crimson', 'warped', 'chanterelle', 'inkcap', 'glowcap'];
const NAMED = { red: 'Czerwony', brown: 'Brązowy', crimson: 'Szkarłatny', warped: 'Spaczony', chanterelle: 'Kurka', inkcap: 'Czernidłak', glowcap: 'Latarnik' };
const VIEWS = {
  hall: { name: 'Hala', eye: [43, 16.5, 61], at: [38, 12, 34], fov: 64, text: 'Zasada całego biomu: gdzie świeci, tam jest bezpiecznie. Potworów tu nie ma, a pleśń rośnie tylko tam, gdzie nie sięga światło grzybów.' },
  ring: { name: 'Czarci krąg', eye: [44.5, 13, 47], at: [39.2, 9.8, 38], fov: 46, text: 'Kapeluszki chodzą gęsiego za Latarnikiem i co jakiś czas tańczą w kręgu. Przestraszone chowają się pod kapelusz i wyglądają jak zwykły grzyb.', acts: { dance: 'Taniec', hide: 'Przestrasz', walk: 'Pochód' } },
  wall: { name: 'Ściana', eye: [27.5, 14.5, 35], at: [16.5, 13.4, 41.5], fov: 58, text: 'Pomarańczowe huby są z gry i już w niej sprężynują, więc robią za schody na półkę. Nowe są białe soplówki i niebieskie boczniaki.' },
  mold: { name: 'Pleśń', eye: [50.5, 13.5, 44], at: [59.5, 6, 34.5], fov: 52, text: 'Nalot, meszek, a na końcu dojrzałe szpilki. Nadepnięte sypią zarodnikami. Kulanka zjada pleśń, a popchnięta zwija się i czyści całą ścieżkę.', acts: { step: 'Nadepnij na pleśń', roll: 'Popchnij Kulankę' } },
  mobs: { name: 'Moby', table: true, eye: [6.4, 2.8, 9.4], at: [6.4, 0.95, 0.4], fov: 40, text: 'Każdy grzyb z biomu ma swojego Kapeluszka: jedno ciało, siedem kapeluszy. Kulanka jest wielkości świni i też nikogo nie atakuje.', acts: { idle: 'Stoi', walk: 'Idzie', dance: 'Tańczy', hide: 'Chowa się', sneeze: 'Kicha' } },
  herbs: { name: 'Wszystkie grzyby', table: true, eye: [8.4, 5, 15.2], at: [8.4, 1.1, 1], fov: 40, text: 'Z przodu grzyby na ziemię i trzy stadia pleśni, z tyłu te na ścianę i strop.' },
};
(async () => {
  const canvas = document.getElementById('c');
  const spores = document.querySelector('.spores');
  const stage = new Stage(canvas);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;

  /* ---- pictures ---- */
  const sheet = Object.assign(document.createElement('canvas'), { width: NAMES.length * 32, height: 32 });
  const pen = sheet.getContext('2d');
  pen.imageSmoothingEnabled = false;
  await Promise.all(Object.entries(DATA.tiles).map(async ([name, url]) => {
    const img = new Image();
    img.src = url;
    await img.decode();
    pen.drawImage(img, 0, 0, img.width, img.width, TILE[name] * 32, 0, 32, 32);
  }));
  pen.fillStyle = '#fff';
  pen.fillRect(TILE.blank * 32, 0, 32, 32);
  for (let u = 0; u < 32; u++) for (let v = 0; v < 32; v++) {
    const far = Math.hypot((u >> 1) - 7.5, (v >> 1) - 7.5) / 8 + (rnd(u >> 2, v >> 2, 94) - 0.5) * 0.3;
    pen.fillStyle = `rgba(255,255,255,${Math.max(0, 1 - far) ** 0.8})`;
    pen.fillRect(TILE.puff * 32 + u, v, 1, 1);
    pen.fillStyle = `rgba(255,255,255,${Math.sin(((u + 0.5) / 32) * Math.PI) ** 1.5})`;
    pen.fillRect(TILE.beam * 32 + u, v, 1, 1);
  }
  const [atlas, cap, bug] = await Promise.all([stage.texture(sheet.toDataURL()), ...DATA.mobs.map((m) => new Mob(stage, m).load())]);

  /* ---- the hall ---- */
  const hall = new Hall();
  const solid = stage.mesh(build(hall));
  const rays = [];
  for (const [x, y, z, r, low] of hall.beams)
    for (let k = 0; k < 5; k++) {
      const a = k * 36 * RAD;
      const [dx, dz] = [Math.cos(a) * r * 14, Math.sin(a) * r * 14];
      const [cx, cz, top, end] = [x * 16, z * 16, y * 16 - 1, low * 16];
      push(rays, [[cx - dx, top, cz - dz], [cx + dx, top, cz + dz], [cx + dx * 1.5, end, cz + dz * 1.5], [cx - dx * 1.5, end, cz - dz * 1.5]], [0, 1, 0], uvOf('beam'), [[0.45, 1, 0.92, 0.075], [0.45, 1, 0.92, 0.075], [0.45, 1, 0.92, 0], [0.45, 1, 0.92, 0]]);
    }
  const beam = stage.mesh(rays);

  /* ---- mold, which comes and goes ---- */
  for (const m of hall.mold) {
    const [x, y, z] = m.at;
    const lay = (stageOf, plant) => {
      const out = [];
      film(out, hall, m, stageOf);
      if (plant) thing(out, plant, [x * 16, (y + 1) * 16, z * 16], hall.shine([[x, y + 1, z]]).map((v) => v * 1.12), Math.floor(rnd(x, 8, z) * 8) * 45);
      return new Float32Array(out);
    };
    m.whole = lay(m.stage, m.plant);
    m.popped = m.plant === 'mold_ripe' ? lay(m.stage, 'mold_fuzz') : m.whole;
    m.young = lay(1, null);
    m.look = 'whole';
  }
  const none = new Float32Array(0);
  let rotten = null;
  const grow = () => {
    const parts = hall.mold.map((m) => (m.look === 'gone' ? none : m[m.look]));
    const data = new Float32Array(parts.reduce((n, p) => n + p.length, 0));
    parts.reduce((at, p) => (data.set(p, at), at + p.length), 0);
    if (rotten) stage.gl.deleteBuffer(rotten.buffer);
    rotten = data.length ? stage.mesh(data) : null;
  };
  grow();
  const flat = hall.mold.filter((m) => !m.side);
  const near = (list, x, z, r) => list.filter((m) => Math.hypot(m.at[0] + 0.5 - x, m.at[2] + 0.5 - z) < r);

  /* ---- who lives here ---- */
  const top = (x, z) => (hall.ground(Math.floor(x), Math.floor(z), 16) + 1) * 16;
  /** A height without steps, for something that rolls. */
  const smooth = (x, z) => { let s = 0; for (const a of [-0.6, 0, 0.6]) for (const b of [-0.6, 0, 0.6]) s += top(x + a, z + b); return s / 9; };
  const lit = (p) => hall.shine([p.map((v) => Math.floor(v / 16 + 0.01))]).map((v) => Math.min(1.25, 0.12 + v));
  const drawCap = (kind, clip, t, feet, yaw, size = 1, light = lit(feet)) => {
    const i = KINDS.indexOf(kind);
    const { loop, length } = cap.model.clips[clip];
    cap.draw(cap.pose(clip, loop ? t : Math.min(t, length), place(feet, yaw, size), { hidden: DATA.hats.filter((_, j) => j !== i) }), i, kind === 'glowcap' ? light.map((v) => Math.max(v, 0.9)) : light);
  };
  const LINE = ['glowcap', 'red', 'chanterelle', 'brown', 'warped', 'inkcap', 'crimson'];
  const SIZES = [1.08, 1, 0.86, 1.02, 0.94, 0.9, 0.78];
  const party = { act: 'walk', since: 0, turn: 1.1 };
  // Some do their own thing.
  const LONERS = [['brown', 29.5, 25.5, 40, 'idle'], ['red', 24.5, 46.5, 60, 'idle'], ['chanterelle', 48.5, 50.5, -150, 'walk'], ['inkcap', 41.5, 18.5, 20, 'idle'], ['crimson', 53.6, 40.6, -25, 'idle'], ['warped', 44.5, 59.5, 200, 'idle']];
  const climb = (() => {
    const start = [20.5, 0, 48.5];
    const first = [start[0], top(start[0], start[2]) / 16, start[2]];
    const last = hall.steps.at(-1) ?? first;
    let [x, z] = [last[0] - 2.4, last[2] - 1.4];
    let y = 30;
    while (y > 5 && hall.open(Math.floor(x), y, Math.floor(z))) y--;
    const goal = [x, y + 1, z];
    return [first, ...hall.steps, goal];
  })();
  function climber(time) {
    const hop = 0.62;
    const n = climb.length - 1;
    const t = time % (n * hop * 2 + 5);
    const up = n * hop;
    let f = t < up ? t / hop : t < up + 2.5 ? n : t < up * 2 + 2.5 ? n - (t - up - 2.5) / hop : 0;
    f = Math.min(n, Math.max(0, f));
    const i = Math.min(n - 1, Math.floor(f));
    const s = f - i;
    const [a, b] = [climb[i], climb[i + 1]];
    const p = a.map((v, k) => (v + (b[k] - v) * s) * 16);
    p[1] += Math.sin(s * Math.PI) * 15;
    const back = t > up + 2.5 && t < up * 2 + 2.5 ? 180 : 0;
    const resting = f === 0 || f === n;
    const yaw = f === n ? 90 : (Math.atan2(b[0] - a[0], b[2] - a[2]) / RAD) + back;
    drawCap('chanterelle', resting ? 'idle' : 'dance', resting ? time : s * 0.38, p, yaw, 1);
  }

  /* ---- the pill bug and the mold ---- */
  const ROAD = [[52.5, 38.5], [55.5, 37.5], [58, 35.8], [60.5, 33.5], [63, 31.5], [66, 30.5], [68.5, 32]];
  const road = (f) => {
    const at = Math.min(ROAD.length - 1.001, Math.max(0, f * (ROAD.length - 1)));
    const i = Math.floor(at);
    const s = at - i;
    const [p, a, b, q] = [ROAD[i - 1] ?? ROAD[i], ROAD[i], ROAD[i + 1], ROAD[i + 2] ?? ROAD[i + 1]];
    return a.map((v, k) => 0.5 * (2 * v + (b[k] - p[k]) * s + (2 * p[k] - 5 * v + 4 * b[k] - q[k]) * s * s + (3 * v - p[k] - 3 * b[k] + q[k]) * s ** 3));
  };
  const LONG = Array.from({ length: 100 }, (_, i) => Math.hypot(...road((i + 1) / 100).map((v, k) => v - road(i / 100)[k]))).reduce((a, b) => a + b) * 16;
  const roller = { since: -100 };
  const step = { since: -100, at: [59.5, 34.5], from: [] };
  function pillbug(time) {
    const t = time - roller.since;
    let [f, clip, at, back] = [0, 'graze', time, false];
    if (t < 0.7) [clip, at] = ['curl', t];
    else if (t < 4.7) { f = ease((t - 0.7) / 4); [clip, at] = ['roll', ((f * LONG) / 37.7) * 0.8]; }
    else if (t < 6.1) [f, clip, at] = [1, 'uncurl', t - 4.7];
    else if (t < 17) { f = 1 - (t - 6.1) / 10.9; [clip, at, back] = ['walk', time, true]; }
    const [x, z] = road(f);
    const [a, b] = [road(Math.max(0, f - 0.02)), road(Math.min(1, f + 0.02))];
    const yaw = Math.atan2(b[0] - a[0], b[1] - a[1]) / RAD + (back ? 180 : 0);
    const p = [x * 16, smooth(x, z), z * 16];
    bug.draw(bug.pose(clip, at, place(p, yaw, 1.1)), 0, lit([p[0], p[1] + 8, p[2]]).map((v) => v * 1.1));
    return t < 17 && t > 0.7 ? [x, z] : null;
  }
  let checked = 0;
  function rot(time, eater) {
    if (time - checked < 0.08 && time >= checked) return;
    checked = time;
    let changed = false;
    const set = (m, look) => { if (m.look !== look) (m.look = look), (changed = true); };
    if (eater) for (const m of near(hall.mold, ...eater, 1.9)) if (m.at[1] < 12) (m.gone = time), set(m, 'gone');
    for (const m of hall.mold) {
      if (m.look === 'whole') continue;
      const since = time - m.gone;
      const late = 16 + rnd(...m.at) * 8;
      if (since > late + 5) set(m, 'whole');
      else if (since > late && m.look === 'gone') set(m, 'young');
    }
    if (changed) grow();
  }
  function trample(time) {
    step.since = time;
    step.from = near(flat, ...step.at, 4.2).filter((m) => m.look === 'whole' && m.plant === 'mold_ripe');
    for (const m of step.from) (m.look = 'popped'), (m.gone = time - 9);
    grow();
  }

  /* ---- things in the air ---- */
  const COUNT = 900;
  const buffer = new Float32Array(COUNT * 4 * STRIDE);
  const air = stage.mesh(new Float32Array(COUNT * 4 * STRIDE), true);
  function dust(time, eye, at) {
    const back = eye.map((v, i) => v - at[i]);
    const len = Math.hypot(back[0], back[2]) || 1;
    const right = [back[2] / len, 0, -back[0] / len];
    let n = 0;
    const board = (p, size, tile, tint) => {
      if (n >= COUNT) return;
      const uv = uvOf(tile);
      [[-1, 1], [1, 1], [1, -1], [-1, -1]].forEach(([a, b], k) => buffer.set([p[0] + right[0] * a * size, p[1] + b * size, p[2] + right[2] * a * size, 0, 1, 0, ...uv[k], ...tint, 0, 0, 0, 0], (n * 4 + k) * STRIDE));
      n++;
    };
    // Motes under the lamps: the friendly kind.
    for (let i = 0; i < 300; i++) {
      const [bx, by, bz, r, low] = hall.beams[i % hall.beams.length];
      const a = rnd(i, 1) * 6.28 + time * 0.05 * (rnd(i, 2) - 0.5);
      const far = Math.sqrt(rnd(i, 3)) * (r + 3);
      const f = (rnd(i, 4) + time * 0.012 * (0.5 + rnd(i, 5))) % 1;
      const p = [(bx + Math.cos(a) * far + Math.sin(time * 0.4 + i) * 0.3) * 16, (low + f * (by - low)) * 16, (bz + Math.sin(a) * far) * 16];
      const gold = i % 5 === 0;
      board(p, 0.34 + rnd(i, 6) * 0.34, 'blank', [...(gold ? [1, 0.82, 0.45] : [0.6, 1, 0.92]), Math.sin(f * Math.PI) * (0.35 + 0.35 * Math.sin(time * 1.5 + i))]);
    }
    // A stale haze over the mold.
    for (let i = 0; i < 40; i++) {
      const m = flat[Math.floor(rnd(i, 21) * flat.length)];
      if (m.look === 'gone') continue;
      const p = [m.at[0] * 16 + 8 + Math.sin(time * 0.2 + i) * 14, m.at[1] * 16 + 24 + rnd(i, 22) * 22, m.at[2] * 16 + 8 + Math.cos(time * 0.17 + i * 2) * 14];
      board(p, 16 + rnd(i, 23) * 14, 'puff', [0.5, 0.56, 0.3, 0.045]);
    }
    const t = time - step.since;
    if (t >= 0 && t < 8 && step.from.length)
      for (let i = 0; i < 420; i++) {
        const m = step.from[i % step.from.length];
        const s = t - rnd(i, 31) * 0.7;
        if (s < 0) continue;
        const a = rnd(i, 32) * 6.28;
        const out = (1 - Math.exp(-s * 1.4)) * (10 + rnd(i, 33) * 34);
        const p = [m.at[0] * 16 + 8 + Math.cos(a) * out, m.at[1] * 16 + 26 + (1 - Math.exp(-s * 1.8)) * (8 + rnd(i, 34) * 34) - s * 1.6, m.at[2] * 16 + 8 + Math.sin(a) * out];
        const fade = Math.min(1, s * 6) * Math.max(0, 1 - s / 7);
        if (i % 6) board(p, 0.55 + rnd(i, 35) * 0.6, 'blank', [0.88, 0.9, 0.36, fade * 0.95]);
        else board(p, 6 + s * 3, 'puff', [0.72, 0.76, 0.3, fade * 0.2]);
      }
    buffer.fill(0, n * 4 * STRIDE);
    stage.update(air, buffer);
  }

  /* ---- two tables ---- */
  const FAR = [0, 0, -6000];
  const soft = [1, 0.99, 0.97];
  const cube = (out, x, y, z, look) => SIX.forEach((n, side) => { const lo = [x * 16 + FAR[0], y * 16 + FAR[1], z * 16 + FAR[2]]; push(out, sideOf(lo, lo.map((v) => v + 16), side), n, uvOf(look[side === 0 ? 0 : side === 1 ? 2 : 1] ?? look[0]), [...soft.map((v) => v * SHADES[side] * 0.92), 1]); });
  const benches = { herbs: [], mobs: [] };
  const labels = { herbs: [], mobs: [] };
  for (let x = -1; x < 18; x++) {
    for (let z = 0; z < 6; z++) cube(benches.herbs, x, -1, z, LOOKS[MYCELIUM]);
    for (let y = 0; y < 4; y++) cube(benches.herbs, x, y, -1, LOOKS[(x * 5 + y * 3) % 7 < 2 ? COBBLE : SLATE]);
    for (let z = -3; z < 4; z++) cube(benches.mobs, x, -1, z, LOOKS[MYCELIUM]);
  }
  for (let x = 9; x < 13; x++) cube(benches.herbs, x, 3, 0, LOOKS[SLATE]);
  const stand = (name, text, x, y, z, yaw = 0, high = 0.95) => {
    thing(benches.herbs, name, [x * 16 + FAR[0], y * 16 + FAR[1], z * 16 + FAR[2]], soft, yaw);
    if (text) labels.herbs.push([text, [(x + 0.5) * 16, (y + high) * 16, (z + 0.5) * 16 + FAR[2]]]);
  };
  [['red_mushroom', 'Czerwony', 0.6], ['brown_mushroom', 'Brązowy', 0.5], ['crimson_fungus', 'Szkarłatny', 0.8], ['warped_fungus', 'Spaczony', 0.75], ['glowcaps_1', 'Świetlaki'], ['chanterelle', 'Kurka', 0.7], ['inkcap', 'Czernidłak', 1], ['coral_fungus', 'Koralówka', 0.8]].forEach(([name, text, high], i) => stand(name, text, i * 1.45, 0, 3.4, 20, high));
  stand('shelf_large', 'Huba (z gry)', 1, 1, 0, 180);
  stand('shelf_small', '', 2.2, 1.9, 0, 180);
  stand('lions_mane', 'Soplówka', 4.2, 1.2, 0, 180, 1.1);
  stand('oyster', 'Boczniak', 7, 1.2, 0, 180, 1.1);
  for (const x of [9, 10, 11, 12]) stand('hanging_hyphae', x === 10 ? 'Strzępki' : '', x, 2, 0, 0, -0.15);
  const fake = { shine: () => soft };
  [['Nalot', 1, null], ['Meszek', 2, 'mold_fuzz'], ['Dojrzała pleśń', 3, 'mold_ripe']].forEach(([text, s, plant], i) => {
    const x = 12 + i * 1.9;
    const out = [];
    for (const [a, b] of i ? [[0, 3], [1, 3], [0, 4], [1, 4]] : [[0, 3], [0, 4]]) {
      film(out, fake, { at: [Math.floor(x) + a, -1, b], side: 0 }, s);
      if (plant) thing(out, plant, [(Math.floor(x) + a) * 16, 0, b * 16], soft, (a + b) * 45);
    }
    for (let k = 0; k < out.length; k += STRIDE) out[k + 2] += FAR[2];
    for (const v of out) benches.herbs.push(v);
    labels.herbs.push([text, [(Math.floor(x) + (i ? 1 : 0.5)) * 16, [5, 14, 17][i], 4 * 16 + FAR[2]]]);
  });
  const tables = { herbs: stage.mesh(benches.herbs), mobs: stage.mesh(benches.mobs) };
  KINDS.forEach((kind, i) => labels.mobs.push([NAMED[kind], [(0.5 + i * 1.3) * 16, 20, FAR[2] + 8]]));
  labels.mobs.push(['Kulanka', [10.2 * 16, 18, FAR[2] + 8]], ['zwinięta', [12.3 * 16, 19, FAR[2] + 8]]);
  const parade = { clip: 'idle', since: 0 };
  function mobTable(time) {
    KINDS.forEach((kind, i) => {
      const { loop, length } = cap.model.clips[parade.clip];
      const t = time - parade.since;
      drawCap(kind, parade.clip, loop ? t + i * 0.17 : t % (length + 1.4), [(0.5 + i * 1.3) * 16, 0, FAR[2] + 8], 0, 1, soft);
    });
    bug.draw(bug.pose(parade.clip === 'walk' ? 'walk' : 'idle', time, place([10.2 * 16, 0, FAR[2] + 8], -32)), 0, soft);
    bug.draw(bug.pose('curl', 0.7, place([12.3 * 16, 0, FAR[2] + 8], -40)), 0, soft);
  }

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 50 };
  let view = VIEWS[fixed?.view] ? fixed.view : 'hall';
  const aim = ({ eye, at, fov, table }) => {
    const d = eye.map((v, i) => v - at[i]);
    cam.dist = Math.hypot(...d) * 16;
    cam.yaw = Math.atan2(d[0], d[2]);
    cam.pitch = Math.asin(d[1] / Math.hypot(...d));
    cam.at = at.map((v, i) => v * 16 + (table ? FAR[i] : 0));
    cam.fov = fov;
  };
  aim(VIEWS[view]);
  const tags = Object.fromEntries(Object.entries(labels).map(([key, list]) => [key, list.map(([text]) => { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: text, hidden: true }); canvas.parentElement.append(e); return e; })]));

  function frame(time) {
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    // The same width fits on every screen.
    const wide = 1.7;
    const fov = w / h > wide ? cam.fov : Math.min(100, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * wide * h) / w)) / RAD);
    const table = VIEWS[view].table;
    stage.begin({ eye, at: cam.at, fov, time, fog: table ? [0.2, 0.19, 0.24] : [0.055, 0.075, 0.11], far: table ? [1e5, 2e5] : [330, 1500] });
    for (const [key, list] of Object.entries(tags)) {
      const lens = M.mul(M.lens(fov, w / h, 2, 4000), M.look(eye, cam.at));
      list.forEach((e, i) => {
        e.hidden = key !== view;
        if (e.hidden) return;
        const p = [...labels[key][i][1], 1];
        const c = [0, 1, 3].map((r) => lens[r] * p[0] + lens[4 + r] * p[1] + lens[8 + r] * p[2] + lens[12 + r]);
        e.style.transform = `translate(${((c[0] / c[2] + 1) / 2) * canvas.clientWidth}px,${((1 - c[1] / c[2]) / 2) * canvas.clientHeight}px) translate(-50%,-100%)`;
      });
    }
    if (table) {
      spores.style.opacity = 0;
      stage.draw(tables[view], 1, atlas);
      if (view === 'mobs') mobTable(time);
      return;
    }
    stage.draw(solid, 1, atlas);
    // The procession walks around the ring; when it dances, everyone looks at the middle.
    if (party.act === 'walk') party.turn += (time - (party.last ?? time)) * 0.3;
    party.last = time;
    LINE.forEach((kind, i) => {
      const dance = party.act === 'dance';
      const a = party.turn - i * (dance ? 0.898 : 0.42);
      const p = [(RING.x + 0.5 + Math.cos(a) * 4) * 16, (RING.y + 1) * 16, (RING.z + 0.5 + Math.sin(a) * 4) * 16];
      const t = time - party.since;
      const yaw = Math.atan2(dance ? -Math.cos(a) : -Math.sin(a), dance ? -Math.sin(a) : Math.cos(a)) / RAD;
      drawCap(kind, party.act, party.act === 'hide' ? t - i * 0.06 : time + i * (dance ? 0 : 0.13), p, yaw, SIZES[i]);
    });
    const scared = time - step.since;
    for (const [kind, x, z, yaw, clip] of LONERS) {
      const p = [x * 16, top(x, z), z * 16];
      if (kind === 'crimson' && scared >= 0 && scared < 8) drawCap(kind, scared < 1.9 ? 'sneeze' : 'hide', scared < 1.9 ? scared : scared - 1.9, p, yaw);
      else drawCap(kind, clip === 'walk' ? 'idle' : clip, time + x, p, yaw);
    }
    climber(time);
    const eater = pillbug(time);
    rot(time, eater);
    if (rotten) stage.draw(rotten, 1, atlas);
    dust(time, eye, cam.at);
    stage.draw(beam, 3, atlas, { add: true });
    stage.draw(air, 3, atlas);
    spores.style.opacity = view === 'mold' && scared >= 0 ? ease(scared / 1.6) * (1 - ease((scared - 5) / 3)) : 0;
  }
  const act = (key, time) => {
    if (view === 'ring') [party.act, party.since] = [key, time];
    else if (view === 'mobs') [parade.clip, parade.since] = [key, time];
    else if (key === 'roll') roller.since = time;
    else trample(time);
  };
  if (fixed) {
    if (fixed.act) act(fixed.act, 0);
    if (fixed.cam) aim({ ...VIEWS[view], ...fixed.cam });
    // Everything between the start and the picture happens too.
    for (let t = 0; t < (fixed.t ?? 3); t += 0.1) if (view === 'mold') frame(t);
    party.last = undefined;
    party.turn += (fixed.turn ?? 0);
    frame(fixed.t ?? 3);
    if (!fixed.bare) panel(0);
    frame(fixed.t ?? 3);
    document.title = 'ready';
    return;
  }

  /* ---- hands on ---- */
  let time = 0;
  function panel() {
    const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
    const text = make('p', {});
    const acts = make('div', { className: 'row acts' });
    const show = (key) => {
      view = key;
      const v = VIEWS[key];
      aim(v);
      tabs.forEach((b) => b.setAttribute('aria-pressed', b.dataset.key === key));
      text.textContent = v.text;
      acts.replaceChildren(...Object.entries(v.acts ?? {}).map(([k, label]) => make('button', { type: 'button', textContent: label, onclick: () => act(k, time) })));
    };
    const tabs = Object.entries(VIEWS).map(([key, v]) => { const b = make('button', { type: 'button', textContent: v.name, onclick: () => show(key) }); b.dataset.key = key; return b; });
    const row = make('div', { className: 'row' }, ...tabs);
    row.setAttribute('role', 'group');
    row.setAttribute('aria-label', 'Miejsce');
    document.body.append(make('div', { className: 'panel' }, row, make('div', { className: 'about' }, text, acts)));
    const was = { ...cam };
    show(view);
    if (fixed) Object.assign(cam, was);
  }
  panel();
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(900, Math.max(40, cam.dist * by)));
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
  let last = performance.now();
  const loop = (now) => {
    const dt = Math.min(0.1, Math.max(0, (now - last) / 1000));
    last = now;
    time += calm.matches ? dt * 0.35 : dt;
    frame(time);
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
  setTimeout(() => (document.body.dataset.ready = 'yes'), 1500);
})();
